//! The single-core runtime shape against the deterministic mock backend.
//!
//! Everything here is memory-only, so the same cases run under Miri while the
//! operating-system backends stay unreachable.

#![cfg(feature = "mock")]

use hio::{
  MockRuntime, MockRuntimeBuilder,
  rt::tuning::CORE_RUNNING,
  topo::{Placement, Topology},
  r#trait::RemoteWake,
};
use hio_mock::MockTopo;

#[test]
fn mock_runtime_drives_task_and_wake() {
  let rt = MockRuntime::new().expect("mock runtime");
  assert_eq!(rt.block_on(async { 40u32 + 2 }), 42);

  let spawned = rt.block_on(async {
    let jh = rt.spawn(async { 6u8 * 7 });
    jh.await.expect("spawn join")
  });
  assert_eq!(spawned, 42);

  let blocking = rt.spawn_blocking(|| 21u64 * 2);
  assert_eq!(rt.block_on(blocking).expect("blocking join"), 42);
  rt.local_wake().wake().expect("mock wake");
}

#[test]
fn mock_builder_pins_and_prefers_local_numa_node() {
  let topo = MockTopo::probe().expect("mock topology");
  assert!(topo.allowed_cpu_li().len() > 6, "mock layout has two nodes");

  let rt = MockRuntimeBuilder::new()
    .pin_cpu(4)
    .build()
    .expect("pin cpu");
  assert_eq!(rt.pinned_cpu(), Some(4));
  assert!(MockTopo::pin_verify(4));

  // The mock layout has two nodes: CPU 6 is on node 1, CPU 1 on node 0.
  let remote = MockRuntimeBuilder::new()
    .pin_li(vec![6, 1])
    .build()
    .expect("pin list");
  assert_eq!(remote.pinned_cpu(), Some(6));

  let local = MockRuntimeBuilder::new()
    .pin_li(vec![6, 1])
    .numa_local(true)
    .build()
    .expect("pin list local");
  assert_eq!(local.pinned_cpu(), Some(1), "numa_local prefers node 0");
  assert!(MockTopo::pin_verify(1));
}

#[test]
fn mock_run_each_is_symmetric() {
  let out = hio::run_each_mock(3, Placement::Auto, |ctx| async move {
    assert!(MockTopo::pin_verify(ctx.cpu.id));
    assert!(
      ctx.core_state().is_shared(),
      "the worker context must share its executor's gate"
    );
    ctx.local_wake().wake().expect("wake the mock loop");
    (ctx.core_idx, ctx.cpu.id, ctx.core_state().load())
  })
  .expect("run_each_mock");
  assert_eq!(out.len(), 3);
  assert!(
    out
      .iter()
      .enumerate()
      .all(|(idx, (core, _, state))| *core == idx && *state == CORE_RUNNING)
  );
}

/// The facade `idle` feature must reach the mock backend, otherwise
/// `MockDriver` loses its idle watch implementation in a `mock,idle` slice.
#[cfg(feature = "idle")]
#[test]
fn mock_driver_implements_idle_poll() {
  fn assert_driver<D: hio_trait::IdlePollDriver>() {}
  assert_driver::<hio_mock::MockDriver>();
}

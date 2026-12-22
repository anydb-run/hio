//! Symmetric multi-core orchestration shared by the host and mock runtimes.

#![expect(
  clippy::disallowed_methods,
  reason = "the runtime orchestrator owns the pinned core threads, so it is the one place allowed to create them"
)]

use std::{
  future::Future,
  io,
  rc::Rc,
  thread::{Builder, scope},
};

use hio_exec::{CoreState, set_current_core_id};
#[cfg(feature = "mock")]
use hio_mock::{MockDriver, MockPlatform};
use hio_trait::{Cap, Clock, CoreId, CpuInfo, IoDriver, Placement, Platform, Topology};

#[cfg(feature = "mock")]
use super::builder::MockRuntimeBuilder;
#[cfg(feature = "mock")]
use super::runtime::MockRuntime;
use super::{
  PlatDriver, PlatPlatform, PlatTopo,
  builder::RuntimeBuilder,
  driver::no_numa_local_env,
  runtime::{CoreRuntime, Runtime},
};

/// Context passed to each worker closure inside [`run_each`].
pub struct CoreCtx<D: IoDriver = PlatDriver> {
  /// Dense zero-based worker index in `0..core_cnt`.
  pub core_idx: usize,
  /// Hardware topology descriptor of the pinned logical CPU.
  pub cpu: CpuInfo,
  pub(super) driver: Rc<D>,
  pub(super) core_state: CoreState,
}

impl<D: IoDriver> CoreCtx<D> {
  /// Driver owned by this core's runtime.
  #[inline]
  pub fn driver(&self) -> &Rc<D> {
    &self.driver
  }

  /// Three-state sleep-edge gate of this core's executor.
  ///
  /// Clone it into a mesh wake matrix so a producer on another core can claim a
  /// wakeup without a redundant syscall.
  #[inline]
  pub fn core_state(&self) -> &CoreState {
    &self.core_state
  }

  /// Fresh wake handle of this core's event loop.
  #[inline]
  pub fn local_wake(&self) -> D::Wake {
    self.driver.local_wake()
  }

  /// Effective capabilities of this core's driver, as [`IoDriver::cap`] reports
  /// them.
  ///
  /// A real platform driver answers with the value its runtime probe settled on
  /// after construction, while the mock and any driver whose capability was
  /// injected answer with that injected value; neither is the compile-time
  /// [`IoDriver::CAP`] promise of the type.
  #[inline]
  pub fn cap(&self) -> Cap {
    self.driver.cap()
  }
}

/// A single-core runtime that can drive one future and expose its driver.
///
/// Every flavour stores one [`CoreRuntime`], so the accessors are shared and a
/// runtime only overrides [`Self::run`] when it has to install a thread-local
/// context first.
pub(super) trait CoreRun<D: IoDriver, C: Clock + 'static> {
  /// Executor and pinning result this runtime wraps.
  fn core_runtime(&self) -> &CoreRuntime<D, C>;

  /// Driver owned by this runtime.
  #[inline]
  fn core_driver(&self) -> &Rc<D> {
    self.core_runtime().driver()
  }

  /// Three-state sleep-edge gate owned by this runtime's executor.
  #[inline]
  fn core_state(&self) -> &CoreState {
    self.core_runtime().core_state()
  }

  /// Drives `fut` to completion on the runtime thread.
  #[inline]
  fn run<F: Future>(&self, fut: F) -> F::Output {
    self.core_runtime().run(fut)
  }
}

/// Message of the shared "placement matched no CPU" failure.
const TXT_NO_CPU: &str = "no eligible CPUs for the requested core placement";

/// Builds the failure a topology probe returns when the placement cannot name
/// a single CPU. Shared by `run_each` and `Sharded::start` so both report the
/// same kind and message.
pub(crate) fn no_cpu_err() -> io::Error {
  io::Error::new(io::ErrorKind::InvalidInput, TXT_NO_CPU)
}

/// Shared symmetric orchestration over one platform's topology.
///
/// The caller probes the topology once; the same snapshot selects the cores and
/// shapes every worker's driver, so a build never re-probes hardware.
fn run_each_in<P, R, C, B, F, Fut, T>(
  topo: &P::Topo,
  core_cnt: usize,
  place: Placement,
  build: B,
  f: F,
) -> io::Result<Vec<T>>
where
  P: Platform,
  P::Topo: Sync,
  R: CoreRun<P::Driver, C>,
  C: Clock + 'static,
  B: Fn(&P::Topo, usize, &CpuInfo) -> io::Result<R> + Sync,
  F: Fn(CoreCtx<P::Driver>) -> Fut + Sync,
  Fut: Future<Output = T>,
  T: Send,
{
  let cpu_li = topo.select_core_li(core_cnt, place);
  if cpu_li.is_empty() {
    return Err(no_cpu_err());
  }

  let f_ref = &f;
  let build_ref = &build;
  let result_li: Vec<io::Result<T>> = scope(|s| {
    let mut handle_li = Vec::with_capacity(cpu_li.len());
    for (core_idx, cpu) in cpu_li.into_iter().enumerate() {
      let handle = Builder::new()
        .name(format!("hio-core-{core_idx}"))
        .stack_size(hio_exec::worker_stack_byte())
        .spawn_scoped(s, move || -> io::Result<T> {
          struct CoreIdGuard;
          impl Drop for CoreIdGuard {
            fn drop(&mut self) {
              set_current_core_id(None);
            }
          }
          set_current_core_id(Some(CoreId(u16::try_from(core_idx).unwrap_or(u16::MAX))));
          let _core_id_guard = CoreIdGuard;
          let rt = build_ref(topo, core_idx, &cpu)?;
          let ctx = CoreCtx {
            core_idx,
            cpu,
            driver: Rc::clone(rt.core_driver()),
            core_state: rt.core_state().clone(),
          };
          Ok(rt.run(f_ref(ctx)))
        });
      handle_li.push(handle);
    }
    let mut out = Vec::with_capacity(handle_li.len());
    for handle in handle_li {
      match handle {
        Ok(jh) => match jh.join() {
          Ok(res) => out.push(res),
          Err(_) => out.push(Err(io::Error::other("hio worker thread panicked"))),
        },
        Err(err) => out.push(Err(err)),
      }
    }
    out
  });

  let mut out = Vec::with_capacity(result_li.len());
  for res in result_li {
    out.push(res?);
  }
  Ok(out)
}

/// Spawns `core_cnt` pinned worker threads, running `f` symmetrically on each core's runtime.
pub fn run_each<F, Fut, T>(core_cnt: usize, place: Placement, f: F) -> io::Result<Vec<T>>
where
  F: Fn(CoreCtx) -> Fut + Sync,
  Fut: Future<Output = T>,
  T: Send,
{
  let topo = PlatPlatform::probe_topo()?;
  run_each_with_topo(&topo, core_cnt, place, f)
}

/// Spawns `core_cnt` pinned worker threads, letting `configure` tune each core's
/// [`RuntimeBuilder`] from its zero-based `core_idx` and [`CpuInfo`] before running `f`.
pub fn run_each_with<C, F, Fut, T>(
  core_cnt: usize,
  place: Placement,
  configure: C,
  f: F,
) -> io::Result<Vec<T>>
where
  C: Fn(usize, &CpuInfo, RuntimeBuilder) -> RuntimeBuilder + Sync,
  F: Fn(CoreCtx) -> Fut + Sync,
  Fut: Future<Output = T>,
  T: Send,
{
  let topo = PlatPlatform::probe_topo()?;
  let numa_local = !no_numa_local_env();
  run_each_in::<PlatPlatform, Runtime, _, _, _, _, _>(
    &topo,
    core_cnt,
    place,
    |topo, core_idx, cpu| {
      let builder = RuntimeBuilder::new().pin_cpu(cpu.id).numa_local(numa_local);
      configure(core_idx, cpu, builder).build_with_topo(topo)
    },
    f,
  )
}

/// Runs [`run_each`] over an already probed topology.
pub(crate) fn run_each_with_topo<F, Fut, T>(
  topo: &PlatTopo,
  core_cnt: usize,
  place: Placement,
  f: F,
) -> io::Result<Vec<T>>
where
  F: Fn(CoreCtx) -> Fut + Sync,
  Fut: Future<Output = T>,
  T: Send,
{
  let numa_local = !no_numa_local_env();
  run_each_in::<PlatPlatform, Runtime, _, _, _, _, _>(
    topo,
    core_cnt,
    place,
    |topo, _core_idx, cpu| {
      RuntimeBuilder::new()
        .pin_cpu(cpu.id)
        .numa_local(numa_local)
        .build_with_topo(topo)
    },
    f,
  )
}

#[cfg(feature = "mock")]
/// Symmetric multi-core orchestration over the deterministic mock topology.
///
/// Mirrors [`run_each`] without touching the operating-system scheduler, so the
/// same symmetric shape runs under Miri.
pub fn run_each_mock<F, Fut, T>(core_cnt: usize, place: Placement, f: F) -> io::Result<Vec<T>>
where
  F: Fn(CoreCtx<MockDriver>) -> Fut + Sync,
  Fut: Future<Output = T>,
  T: Send,
{
  let topo = MockPlatform::probe_topo()?;
  run_each_in::<MockPlatform, MockRuntime, _, _, _, _, _>(
    &topo,
    core_cnt,
    place,
    |topo, _core_idx, cpu| {
      MockRuntimeBuilder::new()
        .pin_cpu(cpu.id)
        .build_with_topo(topo)
    },
    f,
  )
}

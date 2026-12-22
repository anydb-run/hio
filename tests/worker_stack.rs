//! Every `hio-core-*` worker must start with a stack large enough for a debug
//! build's deep async frames.
//!
//! A spawned thread gets the platform default, which is only 2 MiB on Darwin, so
//! the symmetric workers ask for their own floor. This gate reads the size the
//! operating system actually gave the thread, on every hosted platform, and
//! compares it with that floor.

#![cfg(not(miri))]

use hio::topo::Placement;
use hio_test_support::current_stack_byte;

/// Stack the runtime must reserve for every worker thread: the floor
/// `hio_exec::worker_stack_byte` never drops below.
const STACK_MIN_BYTE: usize = 8 * 1024 * 1024;

#[test]
fn run_each_workers_start_with_a_deep_stack() {
  let out = hio::run_each(
    2,
    Placement::Auto,
    |_ctx| async move { current_stack_byte() },
  )
  .expect("run_each");
  assert!(!out.is_empty(), "the host exposed no eligible CPU");
  for stack in out {
    assert!(
      stack >= STACK_MIN_BYTE,
      "worker stack is {stack} bytes, below the {STACK_MIN_BYTE}-byte floor"
    );
  }
}

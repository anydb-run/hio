//! End-to-end execution tests for `#[hio::main]` and `#[hio::test]` attributes.

#![cfg(feature = "macro")]

use std::{io, rc::Rc};

use hio::CoreCtx;
use hio_mock::MockDriver;

#[hio::test]
async fn test_default_master_unit() {
  let jh = hio::spawn_local(async { 21usize * 2 });
  assert_eq!(jh.await.expect("join"), 42);
}

#[hio::test]
async fn test_master_result_ok() -> io::Result<()> {
  let jh = hio::spawn_local(async { Ok::<_, io::Error>(7u32) });
  assert_eq!(jh.await.expect("join")?, 7);
  Ok(())
}

#[hio::test(mock = true)]
async fn test_mock_driver_default() {
  let jh = hio::spawn_local(async { 99u8 });
  assert_eq!(jh.await.expect("join"), 99);
}

#[hio::test(mock = true)]
async fn test_mock_driver_receives_rc(driver: Rc<MockDriver>) {
  assert_eq!(driver.chaos_stat().submit_cnt, 0);
}

#[hio::test(core_cnt = 2, mode = "each")]
async fn test_each_two_cores(ctx: CoreCtx) {
  assert!(ctx.core_idx < 2);
  let _ = ctx.driver();
}

#[hio::test]
#[should_panic(expected = "expected macro panic")]
async fn test_preserves_should_panic() {
  panic!("expected macro panic");
}

#[hio::main(core_cnt = "p_core")]
async fn sample_main_fn(ctx: CoreCtx) -> Result<usize, &'static str> {
  if ctx.core_idx == 0 {
    Ok(123)
  } else {
    Err("unexpected non-zero master core_idx")
  }
}

#[test]
fn main_macro_propagates_return_value() {
  assert_eq!(sample_main_fn().expect("main result"), 123);
}

//! Directory, mount-table, child-process exit and raw-descriptor watches.
//!
//! The platform contract is re-exported unchanged and bound to this build's
//! driver, so a caller names `DirWatch` once and every helper below uses the
//! same handle. Nothing here depends on the `fs` feature: a program that only
//! watches a directory or a child process compiles without a filesystem layer.
//! When both `fs` and `watch` are enabled, `FileWatch` narrows a directory
//! stream to one file name.

#[cfg(not(target_os = "none"))]
use std::path::Path;

#[cfg(not(target_os = "none"))]
use hio_trait::IntoPathView;
#[cfg(not(target_os = "none"))]
use hio_trait::IoResult;
pub use hio_trait::{
  DirEvent, DirEventKind, MountEvent, MountEventKind, MountWatchDriver, ProcExitStatus,
  RawPollKind, RawPollReady, WatchDriver, WatchFilter,
};

use crate::rt::PlatDriver;
#[cfg(not(target_os = "none"))]
use crate::rt::current_driver;

/// Directory watch handle owned by this build's platform driver.
pub type DirWatch = <PlatDriver as WatchDriver>::DirWatch;

/// Starts a directory watch on the active runtime's driver.
///
/// A caller outside [`crate::Runtime::block_on`] or a spawned task should use
/// [`WatchDriver::dir_watch_open`] with an explicit driver instead.
#[cfg(not(target_os = "none"))]
pub fn dir_watch_open(path: impl AsRef<Path>, filter: WatchFilter) -> IoResult<DirWatch> {
  current_driver().dir_watch_open(path.as_ref().into_path_view(), filter)
}

/// Waits for pending directory events and appends them to `out_li`.
///
/// A caller outside [`crate::Runtime::block_on`] or a spawned task should use
/// [`WatchDriver::dir_watch_next`] with an explicit driver instead.
#[cfg(not(target_os = "none"))]
pub async fn dir_watch_next(watch: &DirWatch, out_li: &mut Vec<DirEvent>) -> IoResult<usize> {
  current_driver().dir_watch_next(watch, out_li).await
}

/// Closes a directory watch idempotently.
#[cfg(not(target_os = "none"))]
pub fn dir_watch_close(watch: DirWatch) -> IoResult<()> {
  current_driver().dir_watch_close(watch)
}

/// Waits for child process `pid` to terminate on the active runtime's driver.
///
/// A caller outside [`crate::Runtime::block_on`] or a spawned task should use
/// [`WatchDriver::proc_wait_exit`] with an explicit driver instead.
#[cfg(not(target_os = "none"))]
pub async fn wait_proc_exit(pid: u32) -> IoResult<ProcExitStatus> {
  current_driver().proc_wait_exit(pid).await
}

/// Waits for `kind` readiness on a raw non-socket descriptor or handle.
///
/// A caller outside [`crate::Runtime::block_on`] or a spawned task should use
/// [`WatchDriver::raw_fd_wait`] with an explicit driver instead.
#[cfg(not(target_os = "none"))]
pub async fn wait_raw_fd(
  handle: <PlatDriver as WatchDriver>::WatchRawHandle,
  kind: RawPollKind,
) -> IoResult<RawPollReady> {
  current_driver().raw_fd_wait(handle, kind).await
}

#[cfg(all(feature = "fs", not(target_os = "none")))]
use hio_fs::watch::FileWatch as HioFileWatch;

/// Directory watch narrowed to one file name and driven by this build's driver.
#[cfg(all(feature = "fs", not(target_os = "none")))]
pub type FileWatch = HioFileWatch<PlatDriver>;

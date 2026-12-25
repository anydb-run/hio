//! Single-core runtime, explicit core pinning and symmetric multi-core orchestration.
//!
//! The application-facing types are re-exported at the crate root, the primary
//! facade spelling; this module is the explicit `hio::rt::` path. Scheduling
//! tuning knobs live in the hidden [`tuning`] submodule.

mod builder;
mod driver;
mod expand;
mod io_ctx;
mod orch;
mod runtime;

use std::{cell::RefCell, rc::Rc};

#[cfg(feature = "mock")]
pub use builder::MockRuntimeBuilder;
pub use builder::RuntimeBuilder;
pub use driver::Backend;
#[cfg(feature = "mesh")]
pub(crate) use driver::no_numa_local_env;
#[doc(hidden)]
pub use expand::{
  __MacroCoreSpec, __macro_core_all, __macro_core_cnt, __macro_core_perf, __macro_mock_block_on,
  __macro_mock_cfg, __macro_run_each, __macro_run_master,
};
#[cfg(target_os = "linux")]
use hio_linux::{LinuxDriver, LinuxPlatform, LinuxWake};
#[cfg(target_os = "macos")]
use hio_mac::{MacDriver, MacPlatform, MacTopo, MacWake};
#[cfg(target_os = "windows")]
use hio_win::{WinDriver, WinPlatform, WinTopo, WinWake};
pub use io_ctx::{CoreIoCtx, CoreIoCtxCfg};
#[cfg(feature = "mesh")]
pub(crate) use orch::no_cpu_err;
pub use orch::{CoreCtx, run_each, run_each_resolved, run_each_unpinned_with, run_each_with};
#[cfg(feature = "mock")]
pub use orch::{run_each_mock, run_each_mock_with_topo};
#[cfg(feature = "mock")]
pub use runtime::MockRuntime;
pub use runtime::{CoreRuntime, Runtime};

/// Scheduling weights, preemption and core-state tuning.
///
/// These knobs describe the executor's weighted-fair queue rather than the
/// runtime surface an application needs. The cooperative yield pair
/// (`need_preempt` and `maybe_yield`) is re-exported at the crate root for
/// application loops; the remaining state, weight and slice settings are
/// reachable here for diagnostics and tests.
#[doc(hidden)]
pub mod tuning {
  pub use crate::rt_tuning::*;
}

#[cfg(feature = "dns")]
use crate::dns::Resolver;
#[cfg(feature = "net")]
use crate::net::{NetBufPoolCfg, NetCore};

#[cfg(target_os = "linux")]
/// Static platform selection on Linux.
pub type PlatPlatform = LinuxPlatform;
#[cfg(target_os = "linux")]
/// Static driver type on Linux.
pub type PlatDriver = LinuxDriver;
#[cfg(target_os = "linux")]
/// Static topology probe on Linux.
pub type PlatTopo = <LinuxPlatform as hio_trait::Platform>::Topo;
#[cfg(target_os = "linux")]
/// Static remote wake handle on Linux.
pub type PlatWake = LinuxWake;

#[cfg(target_os = "macos")]
/// Static platform selection on macOS.
pub type PlatPlatform = MacPlatform;
#[cfg(target_os = "macos")]
/// Static driver type on macOS.
pub type PlatDriver = MacDriver;
#[cfg(target_os = "macos")]
/// Static topology probe on macOS.
pub type PlatTopo = MacTopo;
#[cfg(target_os = "macos")]
/// Static remote wake handle on macOS.
pub type PlatWake = MacWake;

#[cfg(target_os = "windows")]
/// Static platform selection on Windows.
pub type PlatPlatform = WinPlatform;
#[cfg(target_os = "windows")]
/// Static driver type on Windows.
pub type PlatDriver = WinDriver;
#[cfg(target_os = "windows")]
/// Static topology probe on Windows.
pub type PlatTopo = WinTopo;
#[cfg(target_os = "windows")]
/// Static remote wake handle on Windows.
pub type PlatWake = WinWake;

thread_local! {
  /// Active driver handle installed for free I/O calls on this core thread.
  static CURRENT_DRIVER: RefCell<Option<Rc<PlatDriver>>> = const { RefCell::new(None) };
  /// Active unified per-core I/O resource context on this core thread.
  static CURRENT_IO_CTX: RefCell<Option<CoreIoCtx>> = const { RefCell::new(None) };
}

/// Installs `io_ctx` for the duration of a [`Runtime::block_on`] call.
pub(crate) struct IoCtxGuard {
  prev: Option<CoreIoCtx>,
}

impl IoCtxGuard {
  #[inline]
  pub(crate) fn enter(ctx: CoreIoCtx) -> Self {
    let prev = CURRENT_IO_CTX.with(|slot| slot.borrow_mut().replace(ctx));
    Self { prev }
  }
}

impl Drop for IoCtxGuard {
  #[inline]
  fn drop(&mut self) {
    let prev = self.prev.take();
    CURRENT_IO_CTX.with(|slot| {
      *slot.borrow_mut() = prev;
    });
  }
}

#[cfg(feature = "net")]
thread_local! {
  /// Caches belonging to the driver active on this thread.
  static DRIVER_CACHE: RefCell<DriverCache> = const { RefCell::new(DriverCache::new()) };
}

/// Caches belonging to the driver active on this thread.
///
/// The resolver wraps the same net core, so both slots always share one owner.
#[cfg(feature = "net")]
struct DriverCache {
  net: Option<NetCore>,
  #[cfg(feature = "dns")]
  resolver: Option<Resolver>,
  pool_cfg: Option<NetBufPoolCfg>,
}

#[cfg(feature = "net")]
impl DriverCache {
  const fn new() -> Self {
    Self {
      net: None,
      #[cfg(feature = "dns")]
      resolver: None,
      pool_cfg: None,
    }
  }

  /// Whether the cache was built for `driver`; the resolver wraps the same net
  /// core, so one comparison covers both slots.
  fn owned_by(&self, driver: &Rc<PlatDriver>) -> bool {
    self
      .net
      .as_ref()
      .is_none_or(|core| Rc::ptr_eq(core.driver_rc(), driver))
  }

  /// Clears the cache when it was built for `driver`.
  fn release(&mut self, driver: &Rc<PlatDriver>) {
    if self.owned_by(driver) {
      *self = Self::new();
    }
  }
}

#[cfg(feature = "net")]
impl Default for DriverCache {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

/// Installs the active driver and keeps the driver cache consistent with it
/// while `Runtime::block_on` runs.
///
/// Invariant: after `enter`, `DRIVER_CACHE` is either empty or owned by the
/// active driver. `enter` evicts or swaps out the cache of a different driver
/// and `drop` restores a swapped-out one, so the accessors never validate
/// ownership themselves.
pub(crate) struct DriverGuard {
  prev: Option<Rc<PlatDriver>>,
  #[cfg(feature = "net")]
  swap: Option<DriverCache>,
  /// Driver whose cache this guard owns and must release on drop.
  ///
  /// Only the scoped constructor sets it, and only a shard thread calls that
  /// constructor, so the field is gated on both features to keep other slice
  /// builds free of dead state.
  #[cfg(all(feature = "net", feature = "mesh"))]
  release: Option<Rc<PlatDriver>>,
}

impl DriverGuard {
  pub(crate) fn enter(
    driver: Rc<PlatDriver>,
    #[cfg(feature = "net")] pool_cfg: Option<NetBufPoolCfg>,
  ) -> Self {
    let prev = CURRENT_DRIVER.with(|slot| slot.borrow_mut().replace(driver.clone()));
    // A top-level run keeps a cache that already belongs to this driver, so a
    // sequence of `block_on` calls on one runtime never rebuilds its pools or
    // answer cache. A cache left by another runtime is evicted here; a nested
    // run entering a different driver swaps the cache out and restores it on
    // drop.
    #[cfg(feature = "net")]
    let swap = match &prev {
      Some(prev) if !Rc::ptr_eq(prev, &driver) => {
        let old = DRIVER_CACHE.with(|slot| {
          let mut fresh = DriverCache::new();
          fresh.pool_cfg = pool_cfg;
          slot.replace(fresh)
        });
        Some(old)
      }
      Some(_) => None,
      None => {
        DRIVER_CACHE.with(|slot| {
          let mut slot = slot.borrow_mut();
          if !slot.owned_by(&driver) {
            *slot = DriverCache::new();
          }
          if slot.net.is_none() {
            slot.pool_cfg = pool_cfg;
          }
        });
        None
      }
    };
    Self {
      prev,
      #[cfg(feature = "net")]
      swap,
      #[cfg(all(feature = "net", feature = "mesh"))]
      release: None,
    }
  }

  /// Installs `driver` and releases its thread-local cache when the guard drops.
  ///
  /// A top-level shard has no owning `Runtime` to release the cache later, so
  /// it must not survive the guard into a TLS destructor. `enter` deliberately
  /// keeps the cache for `Runtime::block_on` reuse; this scoped form trades that
  /// reuse for an eager release.
  #[cfg(feature = "mesh")]
  pub(crate) fn enter_scoped(driver: Rc<PlatDriver>) -> Self {
    #[cfg(feature = "net")]
    let mut guard = Self::enter(Rc::clone(&driver), None);
    #[cfg(feature = "net")]
    {
      guard.release = Some(driver);
      guard
    }
    #[cfg(not(feature = "net"))]
    Self::enter(driver)
  }
}

impl Drop for DriverGuard {
  fn drop(&mut self) {
    let prev = self.prev.take();
    CURRENT_DRIVER.with(|slot| {
      *slot.borrow_mut() = prev;
    });
    #[cfg(feature = "net")]
    if let Some(cache) = self.swap.take() {
      DRIVER_CACHE.with(|slot| {
        *slot.borrow_mut() = cache;
      });
    }
    #[cfg(all(feature = "net", feature = "mesh"))]
    if let Some(driver) = self.release.take() {
      release_driver_cache(&driver);
    }
  }
}

/// Drops the thread-local network context cached for `driver`.
///
/// The context outlives a `block_on` call so sequential runs reuse it, but it
/// must not outlive its driver: the last driver reference would then be dropped
/// from a thread-local destructor, after the executor is gone. A cache built
/// from another driver is left untouched.
#[cfg(feature = "net")]
pub(super) fn release_driver_cache(driver: &Rc<PlatDriver>) {
  DRIVER_CACHE.with(|slot| slot.borrow_mut().release(driver));
  CURRENT_IO_CTX.with(|slot| {
    let mut guard = slot.borrow_mut();
    if guard
      .as_ref()
      .is_some_and(|ctx| Rc::ptr_eq(ctx.driver(), driver))
    {
      *guard = None;
    }
  });
}

/// Returns the active driver handle if called inside a [`Runtime`] on this thread.
#[inline]
pub fn try_current_driver() -> Option<Rc<PlatDriver>> {
  CURRENT_DRIVER.with(|slot| slot.borrow().as_ref().map(Rc::clone))
}

/// Returns the active driver handle of the current thread's [`Runtime`].
///
/// Panics if called outside [`Runtime::block_on`] or a spawned task on the runtime thread.
#[inline]
pub fn current_driver() -> Rc<PlatDriver> {
  try_current_driver().expect("hio::current_driver called outside a hio::Runtime")
}

/// Returns the unified [`CoreIoCtx`] of the active runtime on this thread.
///
/// When running under a scoped driver without an owning [`Runtime`], builds and
/// caches a single context bound to that driver.
#[inline]
pub fn try_current_io_ctx() -> Option<CoreIoCtx> {
  let driver = try_current_driver()?;
  CURRENT_IO_CTX.with(|slot| {
    let mut guard = slot.borrow_mut();
    if let Some(ctx) = guard.as_ref()
      && Rc::ptr_eq(ctx.driver(), &driver)
    {
      return Some(ctx.clone());
    }
    let fresh = CoreIoCtx::new(driver, &CoreIoCtxCfg::default());
    *guard = Some(fresh.clone());
    Some(fresh)
  })
}

/// Returns the unified [`CoreIoCtx`] of the active runtime on this thread.
///
/// Panics if called outside [`Runtime::block_on`] or a spawned task on the runtime thread.
#[inline]
pub fn current_io_ctx() -> CoreIoCtx {
  try_current_io_ctx().expect("hio::current_io_ctx called outside a hio::Runtime")
}

/// Returns the network context of the active runtime on this thread.
///
/// The context is built lazily on the first call for a driver and reused by
/// later runs of the same runtime, so every socket opened through it reuses the
/// same buffer pool. `None` means no runtime is active on this thread.
#[cfg(feature = "net")]
#[inline]
pub fn try_current_net_core() -> Option<NetCore> {
  let driver = try_current_driver()?;
  Some(DRIVER_CACHE.with(|slot| {
    let mut cache = slot.borrow_mut();
    let pool_cfg = cache.pool_cfg;
    cache
      .net
      .get_or_insert_with(|| match pool_cfg {
        Some(cfg) => NetCore::with_pool_cfg(driver, cfg),
        None => NetCore::new(driver),
      })
      .clone()
  }))
}

/// Returns the network context of the active runtime on this thread.
///
/// Panics if called outside [`Runtime::block_on`] or a spawned task on the runtime thread.
#[cfg(feature = "net")]
#[inline]
pub fn current_net_core() -> NetCore {
  try_current_net_core().expect("hio::net::current_net_core called outside a hio::Runtime")
}

/// Returns the DNS resolver of the active runtime on this thread.
///
/// The resolver is built lazily on the first call for a driver, with the host's
/// system configuration loaded once, and reused by later runs of the same
/// runtime. `None` means no runtime is active on this thread.
#[cfg(feature = "dns")]
#[inline]
pub fn try_current_resolver() -> Option<Resolver> {
  let net = try_current_net_core()?;
  Some(DRIVER_CACHE.with(|slot| {
    slot
      .borrow_mut()
      .resolver
      .get_or_insert_with(|| {
        // System configuration is read once per driver, when the resolver is
        // actually built; cache hits stay syscall-free.
        let mut cfg = hio_dns::DnsCfg::new();
        hio_dns::load_system_cfg(&mut cfg);
        hio_dns::Resolver::new(net, cfg)
      })
      .clone()
  }))
}

/// Returns the DNS resolver of the active runtime on this thread.
///
/// Panics if called outside [`Runtime::block_on`] or a spawned task on the
/// runtime thread.
#[cfg(feature = "dns")]
#[inline]
pub fn current_resolver() -> Resolver {
  try_current_resolver().expect("hio::dns::current_resolver called outside a hio::Runtime")
}

#[cfg(all(test, feature = "net", not(miri)))]
#[path = "../../tests/unit/driver_guard.rs"]
mod tests;

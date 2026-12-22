//! Thread-local driver cache ownership across `DriverGuard` lifetimes.

use hio_trait::{DriverCfg, Platform};

use super::*;

#[cfg(feature = "mesh")]
#[test]
fn scoped_guard_releases_driver_cache_on_drop() {
  let (driver, _wake) = PlatPlatform::new_driver(&DriverCfg::new()).expect("driver");
  let weak = Rc::downgrade(&driver);
  let guard = DriverGuard::enter_scoped(Rc::clone(&driver));
  // Build the lazy cache so it owns a driver reference of its own.
  drop(current_net_core());
  drop(driver);
  assert_eq!(
    weak.strong_count(),
    3,
    "the guard, the active slot and the cache each hold one reference"
  );
  drop(guard);
  assert_eq!(
    weak.strong_count(),
    0,
    "a scoped guard must drop its cache synchronously, not in TLS teardown"
  );
}

#[test]
fn top_level_guard_keeps_driver_cache_for_reuse() {
  let (driver, _wake) = PlatPlatform::new_driver(&DriverCfg::new()).expect("driver");
  let weak = Rc::downgrade(&driver);
  let guard = DriverGuard::enter(Rc::clone(&driver), None);
  drop(current_net_core());
  drop(driver);
  drop(guard);
  assert_eq!(
    weak.strong_count(),
    1,
    "a top-level guard keeps the cache so block_on can reuse it"
  );
  let driver = weak.upgrade().expect("driver kept alive by the cache");
  release_driver_cache(&driver);
  assert_eq!(
    weak.strong_count(),
    1,
    "the explicit release handle is still alive inside this call"
  );
  drop(driver);
  assert_eq!(
    weak.strong_count(),
    0,
    "an explicit release drops the cached driver"
  );
}

//! Shared socket base bound to the active platform driver.

pub use hio_net::{
  DEFAULT_DRIVER_BUF_CAP, DEFAULT_DRIVER_BUF_LEN, NetBufPoolCfg, NetCore as DriverNetCore,
  NetError, Result, SingleAddrIter, ToSockAddr, retry_accept,
};
pub use hio_trait::{
  AsDriverSock, AsyncReadable, Domain, NetDriver, NetExtDriver, Shutdown, SockCfg, SockKeepAlive,
  SockType,
};

use crate::rt::PlatDriver;

/// Platform-specialized socket core owning the driver and the lazy buffer pools.
pub type NetCore = hio_net::NetCore<PlatDriver>;

/// Platform-specialized unbound linear socket.
pub type Unbound = hio_net::Unbound<PlatDriver>;

/// Platform-specialized buffer pool for socket payloads.
pub type NetBufPool = hio_net::NetBufPool<PlatDriver>;

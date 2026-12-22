//! Thread-free DNS resolver bound to the active platform driver.

pub use hio_dns::{
  AddrList, AddrQType, CONNECT_DELAY, DEFAULT_CACHE_ENTRY, DEFAULT_TIMEOUT, DnsCache, DnsCfg,
  DnsError, DnsReply, EDNS_OPT_LEN, HostName, MAX_PKT_LEN, QueryKey, RCODE_NXDOMAIN, Result,
  TxtReply, decode_reply, decode_txt_li, encode_query, encode_txt_query, load_system_cfg,
  race_connect,
};
#[cfg(feature = "tcp")]
pub use hio_dns::{connect_happy, connect_happy_with};

use crate::rt::PlatDriver;

/// Platform-specialized resolver sharing the per-core network buffers and cache.
pub type Resolver = hio_dns::Resolver<PlatDriver>;

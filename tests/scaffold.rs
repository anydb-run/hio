//! Scaffold invariants for the workspace and the assembly facade.
//!
//! Every manifest is embedded with `include_str!`, so this binary is
//! self-contained: it needs neither the source tree nor a Cargo installation
//! on the machine that runs it. The feature graph cannot be observed through
//! `cfg!` under the default feature set, so it is asserted from the manifests.

#[path = "scaffold/facade_paths.rs"]
mod facade_paths;

// Check the HTTP/3 facade without constructing an endpoint or requiring client features.
#[cfg(feature = "srv-h3")]
const _: () = {
  use std::net::SocketAddr;

  use hio::srv::{ALPN_H3, EndpointCfg, H3Cfg, H3ConnCfg, ServerCfg};

  assert!(matches!(ALPN_H3, [b'h', b'3']));
  let _: fn() -> EndpointCfg = EndpointCfg::default;
  let _: fn() -> H3ConnCfg = H3ConnCfg::default;
  let _: fn(SocketAddr, ServerCfg) -> H3Cfg = H3Cfg::new;
};

/// Workspace member directories fixed by the scaffold, in layer order.
// The six runtime layers are separate repositories now, so this workspace owns
// only the facade package (the repository root) and the two bench crates.
const MEMBER_LI: [&str; 2] = ["bench/mem", "bench/suite"];

/// Root manifest declaring the workspace member list.
const MANIFEST_ROOT: &str = include_str!("../Cargo.toml");
/// Assembly facade manifest exposing the feature graph.
const MANIFEST_HIO: &str = include_str!("../Cargo.toml");
/// Linux backend manifest that must keep kernel TLS network-free.
const MANIFEST_LINUX: &str = include_str!("../driver/linux/Cargo.toml");
/// Linux completion backend manifest that must keep kernel TLS network-free.
const MANIFEST_URING: &str = include_str!("../driver/uring/Cargo.toml");
/// Linux readiness backend manifest that must keep kernel TLS network-free.
const MANIFEST_EPOLL: &str = include_str!("../driver/epoll/Cargo.toml");
/// Linux-only OS primitive manifest that must keep kernel TLS feature-free.
const MANIFEST_LINUX_SYS: &str = include_str!("../driver/linux_sys/Cargo.toml");
/// TLS manifest that must keep kernel TLS network-free.
const MANIFEST_TLS: &str = include_str!("../tls/tls/Cargo.toml");

/// Feature naming the userspace TLS stack.
const FEATURE_TLS: &str = "tls";
/// Feature naming the kernel TLS offload.
const FEATURE_KTLS: &str = "ktls";
/// Feature naming the optional idle-connection batch watch.
const FEATURE_IDLE: &str = "idle";
/// Per-algorithm compression slices of the assembly facade.
const COMPRESS_ALGO_LI: [(&str, &str); 3] = [
  ("compress-zstd", "zstd"),
  ("compress-br", "br"),
  ("compress-gzip", "gzip"),
];

/// Items the userspace `tls` feature must forward without activating their package.
const TLS_FORWARD_LI: [&str; 2] = ["dep:hio_tls", "hio_req?/tls"];
/// Items the userspace `tls` feature must not activate.
///
/// Kernel offload is a separate, opt-in choice with a semantic cost, so the
/// userspace feature must not pull either kTLS gate into the build graph.
const TLS_FORBID_LI: [&str; 6] = [
  "dep:hio_req",
  "dep:hio_tcp",
  "dep:hio_net",
  "hio_linux/tcp",
  "hio_tls/ktls",
  "hio_linux/ktls",
];
/// Items the opt-in `ktls` feature must forward.
const KTLS_FORWARD_LI: [&str; 3] = ["tls", "hio_tls/ktls", "hio_linux/ktls"];
/// Member names yielded lazily from the workspace `members` array.
fn member_li(manifest: &str) -> impl Iterator<Item = &str> {
  manifest
    .lines()
    .skip_while(|line| !line.trim_start().starts_with("members"))
    .skip(1)
    .take_while(|line| line.trim() != "]")
    .filter(|line| !line.trim_start().starts_with('#'))
    .flat_map(|line| line.split(','))
    .map(str::trim)
    .filter(|item| !item.is_empty())
    .map(|item| item.trim_matches('"'))
}

/// Items of one feature collected from a single-line or multi-line `[features]` array.
fn feature_li<'a>(manifest: &'a str, feat: &str) -> Vec<&'a str> {
  let mut line_it = manifest
    .lines()
    .skip_while(|line| line.trim() != "[features]")
    .skip(1)
    .take_while(|line| !line.trim_start().starts_with('['));

  let Some(rest) = line_it.find_map(|line| {
    let raw = line.split('#').next().unwrap_or(line);
    let (key, value) = raw.split_once('=')?;
    (key.trim() == feat).then(|| value.trim())
  }) else {
    panic!("feature {feat} is missing");
  };

  let Some(head) = rest.strip_prefix('[') else {
    panic!("feature {feat} must start with '['");
  };

  let mut item_li = Vec::new();
  let mut closed = false;
  let mut cur = Some(head);

  while let Some(chunk) = cur {
    let chunk = chunk.split('#').next().unwrap_or(chunk).trim();
    let (slice, done) = match chunk.split_once(']') {
      Some((before, _)) => (before, true),
      None => (chunk, false),
    };
    for item in slice
      .split(',')
      .map(|entry| entry.trim().trim_matches('"'))
      .filter(|entry| !entry.is_empty())
    {
      item_li.push(item);
    }
    if done {
      closed = true;
      break;
    }
    cur = line_it.next();
  }

  assert!(closed, "feature {feat} array is unterminated");
  item_li
}

/// Whether one feature array contains `item` as a whole entry.
fn feature_has(manifest: &str, feat: &str, item: &str) -> bool {
  feature_li(manifest, feat)
    .into_iter()
    .any(|entry| entry == item)
}

/// Whether one feature array declares no entry.
fn feature_is_empty(manifest: &str, feat: &str) -> bool {
  feature_li(manifest, feat).is_empty()
}

#[test]
fn workspace_registers_every_package() {
  if let Some(member) = MEMBER_LI
    .iter()
    .find(|member| !member_li(MANIFEST_ROOT).any(|name| name == **member))
  {
    panic!("unregistered member: {member}");
  }
}

/// Enabling `tls` must forward to the optional layers without activating them,
/// and must stay on the userspace rustls machine.
#[test]
fn tls_forwards_weak_feature() {
  if let Some(feat) = TLS_FORWARD_LI
    .into_iter()
    .find(|feat| !feature_has(MANIFEST_HIO, FEATURE_TLS, feat))
  {
    panic!("tls is missing {feat}");
  }
  if let Some(feat) = TLS_FORBID_LI
    .into_iter()
    .find(|feat| feature_has(MANIFEST_HIO, FEATURE_TLS, feat))
  {
    panic!("tls must not activate {feat}");
  }
}

/// Kernel offload is opt-in: `ktls` builds on `tls` and adds both kTLS gates,
/// while the aggregate `full` slice keeps the userspace default.
#[test]
fn ktls_is_an_opt_in_layer() {
  if let Some(feat) = KTLS_FORWARD_LI
    .into_iter()
    .find(|feat| !feature_has(MANIFEST_HIO, FEATURE_KTLS, feat))
  {
    panic!("ktls is missing {feat}");
  }
  assert!(
    !feature_has(MANIFEST_HIO, "full", FEATURE_KTLS),
    "full must not force kernel TLS offload"
  );
  assert!(
    feature_has(MANIFEST_HIO, "full", FEATURE_TLS),
    "full must keep userspace TLS"
  );
}

/// Kernel TLS stays independent of the TCP slice so `tls` alone pulls neither
/// `hio_tcp` nor `hio_net` into the build graph. The transport contract owns
/// the offload itself, so the TLS crate declares no platform dependency. The
/// selector must forward the gate to both socket backends, otherwise their
/// `AsKtlsFd` impls stay disabled while `Cap` still advertises the offload.
#[test]
fn ktls_stays_orthogonal_to_tcp() {
  assert!(
    feature_is_empty(MANIFEST_LINUX_SYS, FEATURE_KTLS),
    "hio_linux_sys/ktls must stay empty"
  );
  assert!(
    feature_is_empty(MANIFEST_TLS, FEATURE_KTLS),
    "hio_tls/ktls must stay a pure capability gate"
  );
  assert_eq!(
    feature_li(MANIFEST_LINUX, FEATURE_KTLS),
    vec!["hio_linux_sys/ktls", "hio_uring?/ktls", "hio_epoll?/ktls"],
    "hio_linux/ktls must reach both backend kTLS gates"
  );
  assert_eq!(
    feature_li(MANIFEST_URING, FEATURE_KTLS),
    vec!["hio_linux_sys/ktls"],
    "hio_uring/ktls must only forward to hio_linux_sys"
  );
  assert_eq!(
    feature_li(MANIFEST_EPOLL, FEATURE_KTLS),
    vec!["hio_linux_sys/ktls"],
    "hio_epoll/ktls must only forward to hio_linux_sys"
  );
}

/// Enabling `idle` pulls the generic watch plus the platform implementations,
/// and never changes which kernel backends the facade compiles. Backend choice
/// stays in the separate `epoll`/`uring` features so an idle build can select
/// one Linux loop.
#[test]
fn idle_stays_backend_neutral() {
  assert!(
    feature_has(MANIFEST_HIO, FEATURE_IDLE, "hio_tcp/idle"),
    "idle must enable the hio_tcp idle module"
  );
  assert!(
    feature_has(MANIFEST_HIO, FEATURE_IDLE, "tcp"),
    "idle must enable tcp"
  );
  assert!(
    !feature_li(MANIFEST_HIO, FEATURE_IDLE)
      .into_iter()
      .any(|entry| entry == "uring" || entry == "epoll" || entry == "hio_linux/uring"),
    "idle must not pick a Linux kernel backend"
  );
  assert!(
    feature_has(MANIFEST_HIO, FEATURE_IDLE, "hio_linux/idle")
      && feature_has(MANIFEST_HIO, FEATURE_IDLE, "hio_mac/idle")
      && feature_has(MANIFEST_HIO, FEATURE_IDLE, "hio_win/idle")
      && feature_has(MANIFEST_HIO, FEATURE_IDLE, "hio_mock?/idle"),
    "idle must enable every platform implementation"
  );
  assert!(
    !feature_has(MANIFEST_HIO, "tcp", FEATURE_IDLE),
    "hio/tcp must not enable idle"
  );
  assert!(
    feature_has(MANIFEST_HIO, "full", FEATURE_IDLE),
    "hio/full must include idle"
  );
  assert!(
    feature_li(MANIFEST_HIO, "epoll") == vec!["hio_linux/poll"],
    "hio/epoll must select only the epoll loop"
  );
  assert!(
    feature_li(MANIFEST_HIO, "uring") == vec!["hio_linux/uring"],
    "hio/uring must select only the io_uring loop"
  );
}

/// The bare-metal backend implements the same shm, proc and tty drivers as the
/// host backends, so the facade must forward those features to it without
/// activating the optional dependency on a hosted build.
#[test]
fn bare_forwards_driver_features() {
  for (feat, item) in [
    ("shm", "hio_bare?/shm"),
    ("proc", "hio_bare?/proc"),
    ("tty", "hio_bare?/tty"),
  ] {
    assert!(
      feature_has(MANIFEST_HIO, feat, item),
      "{feat} is missing {item}"
    );
  }
}

/// Both protocol facades default to the full codec set, so enabling `srv` or
/// `req` alone keeps the algorithms the server and client packages enable by
/// default instead of silently dropping compression through the facade.
#[test]
fn protocol_facades_default_to_every_compress_algorithm() {
  for outer in ["srv", "req"] {
    for (feat, _) in COMPRESS_ALGO_LI {
      assert!(
        feature_has(MANIFEST_HIO, outer, feat),
        "{outer} must include {feat}"
      );
    }
  }
}

/// Each algorithm slice forwards to the shared codec crate plus both protocol
/// packages, using weak dependency syntax so a slice never activates a facade
/// package the application did not ask for.
#[test]
fn compress_slices_forward_to_codec_and_protocols() {
  assert_eq!(
    feature_li(MANIFEST_HIO, "compress"),
    vec!["dep:hio_compress"],
    "compress must only activate the optional codec crate"
  );
  for (feat, algo) in COMPRESS_ALGO_LI {
    let item = ["hio_compress/", algo].concat();
    assert!(
      feature_has(MANIFEST_HIO, feat, "compress"),
      "{feat} must include compress"
    );
    assert!(
      feature_has(MANIFEST_HIO, feat, &item),
      "{feat} must forward to {item}"
    );
    assert!(
      feature_has(MANIFEST_HIO, feat, "hio_srv?/compress"),
      "{feat} must weakly enable hio_srv compression"
    );
    assert!(
      feature_has(MANIFEST_HIO, feat, "hio_req?/compress"),
      "{feat} must weakly enable hio_req compression"
    );
    assert!(
      feature_has(MANIFEST_HIO, "full", feat),
      "full must include {feat}"
    );
  }
}

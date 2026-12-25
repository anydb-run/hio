//! Full-stack end-to-end tests over the assembled `hio` facade.
//!
//! Every test drives the real platform kernel through the statically bound
//! driver: symmetric multi-core reuse listeners, cross-core mesh spawn, 64
//! datagram batches with coalesced segments, local stream frames, Direct I/O
//! plus zero-copy file transfer over plain and TLS transports, an HTTPS request
//! client with connection reuse, and the fifty-thousand-operation burst that
//! proves idle memory returns to the allocator.

#![cfg(all(
  feature = "fs",
  feature = "mesh",
  feature = "net",
  feature = "req",
  feature = "tcp",
  feature = "tls",
  feature = "udp",
  feature = "uds",
  not(miri)
))]
#![expect(
  clippy::disallowed_macros,
  reason = "the test binary reports skipped platform cases on stderr"
)]
#[cfg(unix)]
use std::process::Command;
#[expect(
  clippy::disallowed_types,
  reason = "rustls requires Arc for shared TLS configuration"
)]
use std::sync::Arc;
use std::{
  cell::{Cell, RefCell},
  env, fs as std_fs,
  io::{self, ErrorKind},
  net::{Ipv4Addr, SocketAddr},
  path::{Path, PathBuf},
  process,
  rc::Rc,
  sync::{Barrier, OnceLock},
  time::Duration,
};

#[cfg(feature = "mock")]
use hio::MockRuntime;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
use hio::rt::run_each_unpinned_with;
use hio::{
  Backend, Cap, CoreCtx, PlatDriver, PlatPlatform, Runtime,
  buf::{
    AlignedBuf, AsyncReadRent, AsyncWriteRent, IoBuf, IoBufMut, LocalBufMut, PooledBuf,
    ReadRentExt, SizeClass, WriteRentExt,
  },
  fs::{self, open_opt, send_file, send_file_fallback},
  mesh::Sharded,
  net::{Domain, NetCore, NetDriver, SockCfg, SockType, Unbound},
  req::{AlpnPolicy, Client as ReqClient},
  tcp::{TcpListener, TcpStream},
  time::{sleep, timeout},
  tls::{SecretExtract, TlsAcceptor, TlsConnector},
  topo::{Placement, Platform, allowed_cpu_li},
  r#trait::{DriverCfg, ReactorKind, ReclaimHook},
  udp::{BATCH_CAP, SegSize, UdpRecvBatch, UdpSendBatch, UdpSock},
  uds::{UnixListener, UnixStream},
};
use hio_slab::{PagedSlab, SLOT_PER_PAGE};
use hio_trait::{IoDriver, IoError};

/// Bytes moved by one symmetric duplex frame.
const DUPLEX_FRAME_LEN: usize = 4096;

/// Deadline of one network wait in the symmetric duplex test.
const DUPLEX_TIMEOUT: Duration = Duration::from_secs(5);

/// Bytes moved by one short local stream frame.
const UDS_SHORT_LEN: usize = 16;

/// Bytes moved by one long local stream frame, above one page.
const UDS_LONG_LEN: usize = 8 * 1024;

/// Payload of one batched datagram.
const UDP_PKT_LEN: usize = 96;

/// Segment size of one coalesced datagram burst.
const UDP_SEG_LEN: u16 = 256;

/// Segments carried by one coalesced send.
const UDP_SEG_CNT: usize = 4;

/// Bytes of the Direct I/O file and of both loopback transfers.
const BULK_LEN: usize = 256 * 1024;

/// Round trips of the elastic memory burst.
const BURST_OP_CNT: usize = 50_000;

/// Connections carrying the burst concurrently.
const BURST_CONN_CNT: usize = 512;

/// Bytes of one burst frame.
const BURST_FRAME_LEN: usize = 8;

/// Pooled blocks held across the burst to pin the arena high-water mark.
const HOLD_BLOCK_CNT: usize = 50_000;

/// Micro-page slots allocated and freed by the slab burst.
const SLAB_SLOT_CNT: usize = 50_000;

/// Idle time that spans three full 1 Hz reclaim ticks.
const RECLAIM_WAIT: Duration = Duration::from_millis(3400);

/// Upper bound of one client or accept phase of the burst.
const BURST_TIMEOUT: Duration = Duration::from_secs(10);

/// Backlog of the burst listener, above the burst connection count.
const BURST_BACKLOG: i32 = 2048;

/// Connections one connect wave releases before pacing the next.
const CONNECT_WAVE_LEN: usize = 64;

/// Polls one wave may wait for the listener to accept it.
const WAVE_WAIT_LIMIT: usize = 2_000;

/// Consecutive idle poll slices tolerated before assuming the accept loop stalled.
const WAVE_STALL_LIMIT: usize = 100;

/// One short sleep yielding control to let the server drain a connect wave.
const WAVE_POLL_SLICE: Duration = Duration::from_millis(1);

/// Modulus that spreads payload bytes across the byte range.
const PATTERN_MOD: usize = 251;

/// Largest accepted HTTP request head.
const HTTP_HEAD_MAX: usize = 16 * 1024;

/// Bytes one HTTP head read offers.
const HTTP_READ_CHUNK: usize = 256;

/// Bound of one datagram batch receive.
const DATAGRAM_TIMEOUT: Duration = Duration::from_secs(5);

/// Resident growth that makes the RSS comparison meaningful.
const RSS_PEAK_MIN_KB: u64 = 16 * 1024;

/// Resident drop the reclaim ticks must deliver.
const RSS_DROP_MIN_KB: u64 = 4 * 1024;

/// One HTTP response the loopback TLS server repeats on a kept-alive stream.
const HTTP_RESPONSE: &[u8] =
  b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok";

/// Temporary directory removed when the test ends, whatever the outcome.
struct TempDir {
  /// Directory owned by the guard.
  path: PathBuf,
}

impl TempDir {
  /// Creates a fresh directory named for `tag`.
  fn new(tag: &str) -> Self {
    let path = env::temp_dir().join(format!("hio-e2e-{tag}-{}", process::id()));
    let _ = std_fs::remove_dir_all(&path);
    std_fs::create_dir_all(&path).expect("create the temporary directory");
    Self { path }
  }
}

impl Drop for TempDir {
  fn drop(&mut self) {
    let _ = std_fs::remove_dir_all(&self.path);
  }
}

/// Local socket path kept below the macOS `SUN_LEN` bound.
fn sock_path(dir: &Path) -> PathBuf {
  let path = dir.join("agent.sock");
  if path.as_os_str().len() < 96 {
    return path;
  }
  #[cfg(unix)]
  let fallback = Path::new("/tmp").join(format!("hio-e2e-{}.sock", process::id()));
  #[cfg(not(unix))]
  let fallback = env::temp_dir().join(format!("hio-e2e-{}.sock", process::id()));
  assert!(fallback.as_os_str().len() < 96, "socket path is too long");
  fallback
}

/// Resident set size of this process in KiB, when the platform exposes it.
#[cfg(unix)]
#[expect(clippy::disallowed_methods, reason = "ps probes process RSS on Unix")]
fn rss_kb() -> Option<u64> {
  let pid = process::id().to_string();
  let out = Command::new("ps")
    .args(["-o", "rss=", "-p", &pid])
    .output()
    .ok()?;
  if !out.status.success() {
    return None;
  }
  String::from_utf8(out.stdout).ok()?.trim().parse().ok()
}

/// Resident set size of this process in KiB, when the platform exposes it.
#[cfg(not(unix))]
fn rss_kb() -> Option<u64> {
  None
}

/// The facade runtime exposes the probed capability of the driver it built.
#[test]
fn runtime_cap_matches_reactor_and_feature() -> io::Result<()> {
  let rt = Runtime::new()?;
  let cap: Cap = rt.cap();
  assert_eq!(cap, rt.driver().cap(), "the facade forwards the probed cap");
  assert_eq!(
    Runtime::CAP,
    <hio::PlatDriver as IoDriver>::CAP,
    "the const promise is the primary driver's"
  );

  // The reported reactor names the loop this runtime actually built.
  #[cfg(target_os = "linux")]
  {
    let want = match rt.backend() {
      Backend::IoUring => ReactorKind::IoUring,
      Backend::Epoll => ReactorKind::Epoll,
      other => panic!("a built runtime reports a resolved loop, not {other:?}"),
    };
    assert_eq!(cap.reactor, want, "reactor follows the built loop");
    assert_eq!(
      Runtime::CAP.reactor,
      ReactorKind::IoUring,
      "the primary Linux loop is io_uring"
    );
  }
  #[cfg(target_os = "macos")]
  {
    assert_eq!(rt.backend(), Backend::Kqueue);
    assert_eq!(cap.reactor, ReactorKind::Kqueue, "macOS reports kqueue");
    assert_eq!(Runtime::CAP.reactor, ReactorKind::Kqueue);
  }
  #[cfg(target_os = "windows")]
  {
    assert_eq!(rt.backend(), Backend::Iocp);
    assert_eq!(cap.reactor, ReactorKind::Iocp, "Windows reports IOCP");
    assert_eq!(Runtime::CAP.reactor, ReactorKind::Iocp);
  }

  // These flags follow exactly the feature that compiles the layer behind them
  // on every loop: a readiness backend reports its compile-time promise
  // unchanged, and the file and signal layers answer with constants, so
  // nothing can degrade them.
  assert_eq!(cap.direct_io, cfg!(feature = "fs"), "direct_io");
  assert_eq!(cap.uds_pass, cfg!(feature = "uds"), "uds_pass");
  assert_eq!(cap.shm, cfg!(feature = "shm"), "shm");
  assert_eq!(cap.watch, cfg!(feature = "watch"), "watch");
  assert_eq!(cap.mount_watch, cfg!(feature = "watch"), "mount_watch");
  assert_eq!(cap.proc_spawn, cfg!(feature = "proc"), "proc_spawn");
  assert_eq!(cap.tty, cfg!(feature = "tty"), "tty");
  assert_eq!(
    cap.signal.is_empty(),
    !cfg!(feature = "signal"),
    "signal follows the signal layer"
  );

  // `send_file` is the one flag a loop may withdraw after building: the Linux
  // `io_uring` driver probes `IORING_OP_SPLICE`, so a kernel without it reports
  // `false` even though the compiled layers promise the transfer. Every other
  // loop answers with the compile-time value.
  #[cfg(target_os = "linux")]
  let probed = rt.backend() == Backend::IoUring;
  #[cfg(not(target_os = "linux"))]
  let probed = false;
  if probed {
    assert!(
      !cap.send_file || Runtime::CAP.send_file,
      "the runtime probe never exceeds the compile-time promise"
    );
    if !cfg!(all(feature = "tcp", feature = "fs")) {
      assert!(!cap.send_file, "send_file needs the tcp and fs layers");
    }
  } else {
    assert_eq!(
      cap.send_file,
      cfg!(all(feature = "tcp", feature = "fs")),
      "send_file follows the compiled tcp and fs layers"
    );
  }

  // The mock loop mirrors every capability for in-memory tests.
  #[cfg(feature = "mock")]
  {
    use hio_mock::MockDriver;

    let mock = MockRuntime::new()?;
    assert_eq!(mock.cap(), mock.driver().cap());
    assert_eq!(MockRuntime::CAP, <MockDriver as IoDriver>::CAP);
    assert_eq!(mock.cap().reactor, ReactorKind::Mock);
  }
  Ok(())
}

/// Writes one big-endian length-prefixed frame.
async fn write_frame<S: AsyncWriteRent>(sink: &mut S, payload: &[u8]) -> io::Result<()> {
  let len = u32::try_from(payload.len()).expect("frame length fits u32");
  let mut framed = Vec::with_capacity(4 + payload.len());
  framed.extend_from_slice(&len.to_be_bytes());
  framed.extend_from_slice(payload);
  let (res, _buf) = sink.write_all(framed).await;
  res?;
  Ok(())
}

/// Reads one big-endian length-prefixed frame.
async fn read_frame<S: AsyncReadRent>(src: &mut S) -> io::Result<Vec<u8>> {
  let (res, head) = src.read_exact(vec![0u8; 4]).await;
  res?;
  let len = usize::try_from(u32::from_be_bytes([head[0], head[1], head[2], head[3]]))
    .expect("frame length fits usize");
  let (res, body) = src.read_exact(vec![0u8; len]).await;
  res?;
  Ok(body)
}

/// Reads one HTTP request head, reporting `false` on a closed stream.
async fn read_http_head<S: AsyncReadRent>(src: &mut S) -> io::Result<bool> {
  let mut acc = Vec::with_capacity(HTTP_READ_CHUNK);
  loop {
    let (res, chunk) = src.read(LocalBufMut::with_cap(HTTP_READ_CHUNK)).await;
    let cnt = res?;
    if cnt == 0 {
      return Ok(false);
    }
    acc.extend_from_slice(&chunk.as_slice()[..cnt]);
    // The client writes one request and waits for its response, so the
    // terminator can only land at the end of the accumulated bytes.
    if acc.ends_with(b"\r\n\r\n") {
      return Ok(true);
    }
    if acc.len() > HTTP_HEAD_MAX {
      return Err(io::Error::new(
        ErrorKind::InvalidData,
        "request head too large",
      ));
    }
  }
}

/// Builds one trusting client configuration and one server configuration.
#[expect(
  clippy::disallowed_types,
  reason = "rustls requires Arc for shared server configuration"
)]
fn tls_pair() -> (rustls::ClientConfig, Arc<rustls::ServerConfig>) {
  use rustls::{
    ClientConfig, RootCertStore, ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
  };
  use rustls_graviola_quic::default_provider;

  // The fixture carries the loopback IP SAN, so the URL needs no host table.
  let cert_der = CertificateDer::from(hio_fixture::LOCALHOST_CERT_DER);
  let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(hio_fixture::KEY_DER));
  let mut root_li = RootCertStore::empty();
  root_li.add(cert_der.clone()).expect("trust anchor");
  let mut client = ClientConfig::builder_with_provider(Arc::new(default_provider()))
    .with_safe_default_protocol_versions()
    .expect("safe protocol versions")
    .with_root_certificates(root_li)
    .with_no_client_auth();
  client.enable_secret_extraction();
  let mut server = ServerConfig::builder_with_provider(Arc::new(default_provider()))
    .with_safe_default_protocol_versions()
    .expect("safe protocol versions")
    .with_no_client_auth()
    .with_single_cert(vec![cert_der], key)
    .expect("server configuration");
  server.enable_secret_extraction();
  server.send_tls13_tickets = 0;
  server.alpn_protocols = vec![b"http/1.1".to_vec()];
  (client, Arc::new(server))
}

/// Lends one pooled 2 KB block holding `payload`.
fn pooled_block(core: &NetCore, payload: &[u8]) -> PooledBuf {
  let mut buf = core.pool().alloc_class(SizeClass::K2);
  // SAFETY: the loop initializes exactly the first `payload.len()` bytes, which
  // `set_len` publishes.
  for (slot, byte) in unsafe { buf.as_uninit() }.iter_mut().zip(payload) {
    slot.write(*byte);
  }
  // SAFETY: the loop above initialized exactly `payload.len()` bytes, never more
  // than the 2 KB capacity, and `set_len` clamps to the capacity.
  unsafe { buf.set_len(payload.len()) };
  buf
}

/// Drains coalesced datagrams until `want` payload bytes arrived.
async fn drain_datagram(core: &NetCore, sock: &UdpSock, want: usize) -> Vec<u8> {
  let mut out = Vec::with_capacity(want);
  let mut batch = UdpRecvBatch::from_net_pool(core.pool(), BATCH_CAP, SizeClass::K2);
  while out.len() < want {
    batch.reset();
    let (res, back) = timeout(DATAGRAM_TIMEOUT, sock.recv_batch(batch))
      .await
      .expect("datagram receive timed out");
    let cnt = res.expect("batched receive");
    assert!(cnt > 0, "batched receive made no progress");
    for idx in 0..cnt {
      out.extend_from_slice(back.pkt(idx).expect("published datagram").0);
    }
    batch = back;
  }
  out
}

/// Symmetric multi-core reuse listeners exchange a duplex frame over split halves.
#[test]
fn sym_core_reuse_listener_duplex_split() -> io::Result<()> {
  const CORE_CNT: usize = 2;
  assert!(
    allowed_cpu_li()?.len() >= CORE_CNT,
    "the symmetry test needs {CORE_CNT} allowed CPUs"
  );
  // Core 0 publishes its bound ephemeral port here, so no probe socket can
  // race another process for the port between a probe bind and the real bind.
  let addr_slot = OnceLock::<SocketAddr>::new();
  // The first barrier proves core 0 published the address; the second proves
  // both reuse listeners are bound at the same time; the third proves the extra
  // reuse listener is closed before the clients dial.
  let barrier_bind = Barrier::new(CORE_CNT);
  let barrier_bound = Barrier::new(CORE_CNT);
  let barrier_ready = Barrier::new(CORE_CNT);

  let run_body = |ctx: CoreCtx<PlatDriver>| {
    let barrier_bind = &barrier_bind;
    let barrier_bound = &barrier_bound;
    let barrier_ready = &barrier_ready;
    let addr_slot = &addr_slot;
    async move {
      let core = NetCore::new(Rc::clone(ctx.driver()));
      let first = ctx.core_idx == 0;
      // Core 0 binds port 0 first and publishes the resulting address before
      // any peer reads it, which removes the probe-bind TOCTOU race.
      let bound = if first {
        let res =
          TcpListener::bind_reused(core.clone(), (Ipv4Addr::LOCALHOST, 0)).and_then(|listener| {
            let addr = listener.local_addr()?;
            addr_slot
              .set(addr)
              .expect("the first core publishes one address");
            Ok((listener, addr))
          });
        barrier_bind.wait();
        res
      } else {
        barrier_bind.wait();
        match addr_slot.get().copied() {
          Some(addr) => {
            TcpListener::bind_reused(core.clone(), addr).map(|listener| (listener, addr))
          }
          None => Err(IoError::from(ErrorKind::AddrNotAvailable)),
        }
      };
      // Both cores hold the shared port before the extra listener closes, so a
      // client never dials a port that is momentarily unbound.
      barrier_bound.wait();
      let (listener, addr, closed) = match bound {
        Ok((listener, addr)) if first => (Some(listener), addr, Ok(())),
        Ok((listener, addr)) => {
          let closed = match timeout(DUPLEX_TIMEOUT, listener.close()).await {
            Ok(res) => res,
            Err(_) => Err(IoError::from(ErrorKind::TimedOut)),
          };
          (None, addr, closed)
        }
        // A failed bind still passes every barrier, so no peer can hang.
        Err(err) => (None, SocketAddr::from((Ipv4Addr::LOCALHOST, 0)), Err(err)),
      };
      barrier_ready.wait();
      closed?;

      let client_core = core.clone();
      let payload = vec![ctx.core_idx as u8 + 1; DUPLEX_FRAME_LEN];
      let client = hio::spawn_local(async move {
        let mut stream = timeout(DUPLEX_TIMEOUT, TcpStream::connect(client_core, addr))
          .await
          .map_err(|_| io::Error::new(ErrorKind::TimedOut, "client connect timed out"))??;
        let (res, _buf) = timeout(DUPLEX_TIMEOUT, stream.write_all(payload))
          .await
          .map_err(|_| io::Error::new(ErrorKind::TimedOut, "client write timed out"))?;
        res?;
        let (res, got) = timeout(
          DUPLEX_TIMEOUT,
          stream.read_exact(vec![0u8; DUPLEX_FRAME_LEN]),
        )
        .await
        .map_err(|_| io::Error::new(ErrorKind::TimedOut, "client read timed out"))?;
        res?;
        Ok::<_, io::Error>(got)
      });

      let handled = match listener {
        Some(listener) => {
          for _ in 0..CORE_CNT {
            let (server, _peer) = timeout(DUPLEX_TIMEOUT, listener.accept())
              .await
              .map_err(|_| io::Error::new(ErrorKind::TimedOut, "server accept timed out"))??;
            let (mut rd, mut wr) = server.into_split();
            let (res, got) = timeout(DUPLEX_TIMEOUT, rd.read_exact(vec![0u8; DUPLEX_FRAME_LEN]))
              .await
              .map_err(|_| io::Error::new(ErrorKind::TimedOut, "server read timed out"))?;
            res?;
            let (res, _buf) = timeout(DUPLEX_TIMEOUT, wr.write_all(got))
              .await
              .map_err(|_| io::Error::new(ErrorKind::TimedOut, "server write timed out"))?;
            res?;
          }
          timeout(DUPLEX_TIMEOUT, listener.close())
            .await
            .map_err(|_| io::Error::new(ErrorKind::TimedOut, "server close timed out"))??;
          CORE_CNT
        }
        None => 0,
      };
      let echoed = client.await.expect("client task")?;
      Ok::<_, IoError>((ctx.core_idx, handled, echoed))
    }
  };
  #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
  let out = run_each_unpinned_with(CORE_CNT, |_, _, b| b, run_body)?;
  #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
  let out = hio::run_each(CORE_CNT, Placement::Auto, run_body)?;

  assert_eq!(out.len(), CORE_CNT);
  let mut handled_cnt = 0usize;
  for res in out {
    let (core_idx, handled, echoed) = res?;
    let want = vec![core_idx as u8 + 1; DUPLEX_FRAME_LEN];
    assert_eq!(echoed, want, "core {core_idx} client echo");
    handled_cnt += handled;
  }
  assert_eq!(handled_cnt, CORE_CNT, "every connection is accepted once");
  Ok(())
}

/// One shard owns a `!Send` counter, and the linear unbound socket crosses cores.
struct Shard {
  /// Driver created on the shard thread.
  driver: Rc<hio::PlatDriver>,
}

#[test]
fn mesh_spawn_on_returns_unbound_handle() -> io::Result<()> {
  let cpu_cnt = allowed_cpu_li()?.len();
  assert!(cpu_cnt >= 2, "mesh test needs two allowed CPUs");

  let cfg = DriverCfg::new();
  let sharded = Sharded::start_with_cfg(2, Placement::Auto, Some(cfg), move |_core_idx| {
    let (driver, _wake) = PlatPlatform::new_driver(&cfg)?;
    Ok::<_, io::Error>(Shard { driver })
  })?;

  let rt = Runtime::new()?;
  rt.block_on(async {
    // `invoke_on` is the facade entry over mesh `spawn_on`: the `Rc<Cell>`
    // never leaves the target core, and the socket handle it opens crosses
    // back as a plain linear value.
    let unbound = sharded
      .invoke_on(1, async |shard| {
        let counter = Rc::new(Cell::new(0usize));
        for _ in 0..1024 {
          counter.set(counter.get() + 1);
        }
        assert_eq!(counter.get(), 1024);
        Unbound::open(&shard.driver, Domain::V4, SockType::Stream, &SockCfg::new())
      })
      .await
      .expect("cross-core invoke")
      .expect("open unbound socket");

    let sock = unbound
      .adopt(&**rt.driver())
      .expect("adopt the cross-core handle here");
    rt.driver()
      .sock_close(sock)
      .await
      .expect("close the handle");
    sharded.stop().await.expect("stop shards");
  });
  Ok(())
}

/// A full 64 datagram batch and one coalesced segment burst reach the peer.
#[test]
fn udp_batch_and_coalesced_segment() -> io::Result<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let any = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let sender = UdpSock::bind(core.clone(), any)?;
    let receiver = UdpSock::bind(core.clone(), any)?;
    let peer = receiver.local_addr()?;

    let mut batch = UdpSendBatch::<PooledBuf>::new();
    for idx in 0..BATCH_CAP {
      let payload = [idx as u8; UDP_PKT_LEN];
      batch.push(pooled_block(&core, &payload), peer)?;
    }
    let (res, _batch) = sender.send_batch(batch).await;
    assert_eq!(res?, BATCH_CAP, "the whole batch leaves in one call");

    let mut want = Vec::with_capacity(BATCH_CAP * UDP_PKT_LEN);
    for idx in 0..BATCH_CAP {
      want.extend_from_slice(&[idx as u8; UDP_PKT_LEN]);
    }
    let got = drain_datagram(&core, &receiver, want.len()).await;
    assert_eq!(got, want, "every datagram reaches the peer in order");

    // Coalesced segments exercise GSO on Linux and `sendmsg_x` on macOS.
    receiver.set_gro(true)?;
    assert!(receiver.gso_max_seg() >= 1);
    sender.set_tos_ecn(0b10)?;
    let seg_len = usize::from(UDP_SEG_LEN);
    let coalesced: Vec<u8> = (0..seg_len * UDP_SEG_CNT).map(|idx| idx as u8).collect();
    let (res, back) = sender
      .send_gso(
        coalesced,
        peer,
        SegSize::new(UDP_SEG_LEN).expect("non-zero seg"),
      )
      .await;
    assert_eq!(res?, back.buf_len());
    let sent = back.len();
    let got = drain_datagram(&core, &receiver, sent).await;
    assert_eq!(got, back);

    sender.close().await?;
    receiver.close().await?;
    Ok::<_, io::Error>(())
  })
}

/// Short and long frames travel over an echo server on a local socket path.
#[test]
fn uds_short_and_long_frame() -> io::Result<()> {
  let dir = TempDir::new("uds");
  let path = sock_path(&dir.path);
  let rt = Runtime::new()?;
  let got = rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let listener = UnixListener::bind(core.clone(), &path)?;
    let server = hio::spawn_local(async move {
      let mut stream = listener.accept().await?;
      // Echo one frame at a time so a small socket buffer cannot deadlock a
      // client that wrote both frames before reading.
      let short = read_frame(&mut stream).await?;
      write_frame(&mut stream, &short).await?;
      let long = read_frame(&mut stream).await?;
      write_frame(&mut stream, &long).await?;
      Ok::<_, io::Error>((short, long))
    });

    let mut client = UnixStream::connect(core, &path).await?;
    let short = vec![0x11u8; UDS_SHORT_LEN];
    let long = vec![0xa5u8; UDS_LONG_LEN];
    write_frame(&mut client, &short).await?;
    let short_echo = read_frame(&mut client).await?;
    write_frame(&mut client, &long).await?;
    let long_echo = read_frame(&mut client).await?;
    let _peer = server.await.expect("server task")?;
    Ok::<_, io::Error>((short_echo, long_echo))
  })?;
  let _ = std_fs::remove_file(&path);
  let short = vec![0x11u8; UDS_SHORT_LEN];
  let long = vec![0xa5u8; UDS_LONG_LEN];
  assert_eq!(got.0, short);
  assert_eq!(got.1, long);
  Ok(())
}

/// Direct I/O writes a file, then zero-copy and TLS transfers move it to peers.
#[test]
#[expect(
  clippy::disallowed_types,
  reason = "rustls requires an Arc for the shared server configuration"
)]
fn direct_io_send_file_and_tls_bulk() -> io::Result<()> {
  let dir = TempDir::new("bulk");
  let payload: Vec<u8> = (0..BULK_LEN)
    .map(|idx| (idx as u8).wrapping_mul(7))
    .collect();
  let rt = Runtime::new()?;

  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let path = dir.path.join("bulk.bin");

    if rt.driver().cap().direct_io
      && let Ok(file) = open_opt()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .direct(true)
        .open(&path)
        .await
    {
      // `with_zeroed` already exposes the whole zero-initialized capacity, and
      // `BULK_LEN` is a whole number of 4 KB sectors.
      let mut abuf = AlignedBuf::with_zeroed(BULK_LEN);
      abuf.as_mut_slice().copy_from_slice(&payload);
      let (res, _buf) = file.write_all_at(abuf, 0).await;
      res.expect("aligned Direct I/O write");
      file.sync_data().await.expect("flush the aligned write");
      file.close().await.expect("close the Direct I/O file");
    } else {
      fs::write(&path, &payload).await.expect("buffered write");
    }

    let file = fs::open(&path).await.expect("open the bulk file");

    // Zero-copy transfer against a plain loopback stream.
    let listener = TcpListener::bind(core.clone(), (Ipv4Addr::LOCALHOST, 0))?;
    let addr = listener.local_addr()?;
    let receiver = hio::spawn_local(async move {
      let (mut stream, _peer) = listener.accept().await?;
      let (res, got) = stream.read_exact(vec![0u8; BULK_LEN]).await;
      res?;
      listener.close().await?;
      Ok::<_, io::Error>(got)
    });
    let stream = TcpStream::connect(core.clone(), addr).await?;
    let sent = send_file(&file, &stream, 0, BULK_LEN as u64).await?;
    assert_eq!(sent, BULK_LEN as u64);
    let got = receiver.await.expect("receiver task")?;
    assert_eq!(got, payload, "zero-copy bytes reach the plain peer");
    drop(stream);

    // Complete TLS handshake and a bulk transfer through the record layer.
    let (client_cfg, server_cfg) = tls_pair();
    let listener = TcpListener::bind(core.clone(), (Ipv4Addr::LOCALHOST, 0))?;
    let addr = listener.local_addr()?;
    let acceptor = TlsAcceptor::new(server_cfg, core.shared_pool());
    let receiver = hio::spawn_local(async move {
      let (tcp, _peer) = listener.accept().await?;
      let mut tls = acceptor.accept(tcp).await?;
      let (res, got) = tls.read_exact(vec![0u8; BULK_LEN]).await;
      res?;
      listener.close().await?;
      Ok::<_, io::Error>(got)
    });
    let tcp = TcpStream::connect(core.clone(), addr).await?;
    let connector = TlsConnector::new(Arc::new(client_cfg), core.shared_pool());
    let mut tls = connector
      .connect(&Ipv4Addr::LOCALHOST.to_string(), tcp)
      .await?;
    let sent = if tls.is_ktls_offloaded() {
      // The kernel protects the records, so the zero-copy call carries plaintext.
      eprintln!("e2e: TLS record protection is in the kernel");
      send_file(&file, &tls, 0, BULK_LEN as u64).await?
    } else {
      eprintln!("e2e: kernel TLS unavailable, using the userspace record layer");
      send_file_fallback::<hio::PlatDriver, _, _>(
        &file,
        &mut tls,
        0,
        BULK_LEN as u64,
        core.pool().local_pool(),
      )
      .await?
    };
    assert_eq!(sent, BULK_LEN as u64);
    let got = receiver.await.expect("TLS receiver task")?;
    assert_eq!(got, payload, "bulk bytes reach the TLS peer");
    file.close().await?;
    Ok::<_, io::Error>(())
  })
}

/// An HTTPS request client reuses one kept-alive pooled TLS connection.
#[test]
fn https_req_pool_reuse() -> io::Result<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let (client_cfg, server_cfg) = tls_pair();
    let listener = TcpListener::bind(core.clone(), (Ipv4Addr::LOCALHOST, 0))?;
    let addr = listener.local_addr()?;
    let acceptor = TlsAcceptor::new(server_cfg, core.shared_pool());

    // One accepted TLS connection serves every kept-alive request, so a second
    // request proves the pool reused the first connection.
    let server = hio::spawn_local(async move {
      let (tcp, _peer) = listener.accept().await?;
      let mut tls = acceptor.accept(tcp).await?;
      // A pooled client closes the transport without a TLS close notification,
      // so a read failure after the last response is the expected end.
      loop {
        match read_http_head(&mut tls).await {
          Ok(true) => {
            if tls.write_all(HTTP_RESPONSE.to_vec()).await.0.is_err() {
              break;
            }
          }
          Ok(false) | Err(_) => break,
        }
      }
      Ok::<_, io::Error>(())
    });

    let client = ReqClient::builder(Rc::clone(rt.driver()))
      .with_tls_cfg(client_cfg)
      .with_alpn(AlpnPolicy::Http1Only)
      .with_timeout(Duration::from_secs(5))
      .build()
      .expect("HTTPS client");
    let base = format!("https://{addr}/");

    for _ in 0..2 {
      let body = client
        .get(format!("{base}probe"))
        .send()
        .await
        .expect("HTTPS request")
        .into_buf()
        .await
        .expect("response body");
      assert_eq!(body.as_slice(), b"ok");
      assert_eq!(
        client.idle_conn_cnt(),
        1,
        "the connection returns to the pool"
      );
    }

    #[cfg(target_os = "linux")]
    if client.ktls_conn_cnt() > 0 {
      eprintln!("e2e: the pooled HTTPS connection is kernel-offloaded");
    }

    drop(client);
    timeout(Duration::from_secs(2), server)
      .await
      .expect("server exits after the last connection")
      .expect("server task")?;
    Ok::<_, io::Error>(())
  })
}

/// One reclaim hook around a paged slab, so the 1 Hz tick drives its trimming.
struct SlabHook {
  /// Slab trimmed by the executor tick.
  slab: RefCell<PagedSlab>,
}

impl ReclaimHook for SlabHook {
  fn on_reclaim(&self, now_ns: u64) {
    self.slab.borrow_mut().reclaim_idle(now_ns);
  }
}

/// Snapshot of the pool and slab water marks around the idle wait.
struct ShrinkStat {
  /// Arenas mapped at the burst baseline.
  arena_base: usize,
  /// Arenas mapped after the reclaim ticks.
  arena_final: usize,
  /// Bytes mapped at the burst baseline.
  mapped_base: usize,
  /// Bytes mapped after the reclaim ticks.
  mapped_final: usize,
  /// Micro pages allocated at the peak.
  page_peak: usize,
  /// Micro pages allocated after the reclaim ticks.
  page_final: usize,
}

/// A fifty-thousand-operation burst raises every water mark and idle reclaim
/// returns unowned arenas and micro pages to the allocator.
#[test]
fn elastic_rss_shrink_after_burst() -> io::Result<()> {
  // Every client stream and every accepted peer owns a descriptor, so the
  // burst is capped near half the soft limit: an `EMFILE` drops the listener
  // and turns the pending connections into resets.
  #[cfg(target_os = "linux")]
  let conn_cnt = {
    let mut lim = libc::rlimit {
      rlim_cur: 0,
      rlim_max: 0,
    };
    // SAFETY: `RLIMIT_NOFILE` is a valid selector and `lim` is a writable,
    // fully initialized `rlimit` for the duration of the call.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut lim) } == 0 {
      let avail = usize::try_from(lim.rlim_cur).unwrap_or(usize::MAX);
      ((avail.saturating_sub(64)) / 2).clamp(32, BURST_CONN_CNT)
    } else {
      BURST_CONN_CNT
    }
  };
  #[cfg(not(target_os = "linux"))]
  let conn_cnt = BURST_CONN_CNT;
  let rt = Runtime::new()?;
  let base_rss = rss_kb();
  let mut peak_rss = None;
  let mut final_rss = None;
  let mut stat = None;

  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    assert!(
      !core.pool().is_local_init(),
      "the pool starts uninitialised"
    );

    let slab = Rc::new(SlabHook {
      slab: RefCell::new(PagedSlab::with_min_keep_page(0)),
    });
    assert_eq!(slab.slab.borrow().live_page_cnt(), 0, "slab baseline");
    assert_eq!(
      core.pool().local_pool().total_arena_cnt(),
      0,
      "arena baseline"
    );
    let hook: Rc<dyn ReclaimHook> = slab.clone();
    let hook_id = hio::try_register_reclaim(hook).expect("register the slab hook");

    // Push the micro-page water mark, then free every slot.
    {
      let mut slab = slab.slab.borrow_mut();
      let key_li: Vec<_> = (0..SLAB_SLOT_CNT)
        .map(|idx| slab.alloc((idx % PATTERN_MOD) as u8, 0))
        .collect();
      for key in key_li {
        assert!(slab.free(key), "every slot returns");
      }
      assert_eq!(slab.live_slot_cnt(), 0);
    }
    let page_peak = slab.slab.borrow().live_page_cnt();
    assert!(
      page_peak >= SLAB_SLOT_CNT.div_ceil(SLOT_PER_PAGE),
      "the slab burst opens every micro page"
    );

    // Hold fifty thousand borrowed blocks so the arena high-water mark stays
    // resident while the connection burst runs.
    let mut hold_li = Vec::with_capacity(HOLD_BLOCK_CNT);
    for _ in 0..HOLD_BLOCK_CNT {
      let mut block = core.pool().alloc_class(SizeClass::K1);
      // SAFETY: only the first byte is written and then published.
      unsafe { block.as_uninit()[0].write(0x5a) };
      // SAFETY: exactly the first byte was just initialized.
      unsafe { block.set_len(1) };
      hold_li.push(block);
    }
    let local = core.pool().local_pool();
    let arena_base = local.total_arena_cnt();
    let mapped_base = local.mapped_byte_cnt();
    assert!(arena_base > 0, "the held blocks map arenas");

    // Fifty thousand round trips spread over the concurrent connection window.
    let listener = TcpListener::bind_with_opt(
      core.clone(),
      (Ipv4Addr::LOCALHOST, 0),
      &SockCfg::new().with_reuse_addr(true),
      BURST_BACKLOG,
    )?;
    let addr = listener.local_addr()?;
    let accepted = Rc::new(Cell::new(0usize));
    let accept_cnt = Rc::clone(&accepted);
    let server = hio::spawn_local(async move {
      for _ in 0..conn_cnt {
        let (mut stream, _peer) = listener.accept().await?;
        accept_cnt.set(accept_cnt.get() + 1);
        drop(hio::spawn_local(async move {
          let mut got = vec![0u8; BURST_FRAME_LEN];
          loop {
            let (res, back) = stream.read_exact(got).await;
            got = back;
            if res.is_err() {
              return;
            }
            let (res, back) = stream.write_all(got).await;
            got = back;
            if res.is_err() {
              return;
            }
          }
        }));
      }
      Ok::<_, io::Error>(())
    });

    let done = Rc::new(Cell::new(0usize));
    let mut join_li = Vec::with_capacity(conn_cnt);
    for worker_idx in 0..conn_cnt {
      let client_core = core.clone();
      let done = Rc::clone(&done);
      let frame = vec![(worker_idx % PATTERN_MOD) as u8; BURST_FRAME_LEN];
      join_li.push(hio::spawn_local(async move {
        let mut stream = TcpStream::connect(client_core.clone(), addr).await?;
        let mut got = vec![0u8; BURST_FRAME_LEN];
        loop {
          let finished = done.get();
          if finished >= BURST_OP_CNT {
            break;
          }
          // The runtime is single-core, so the read and the write below cannot
          // interleave with another worker between the check and the update.
          done.set(finished + 1);

          let mut block = client_core.pool().alloc_class(SizeClass::K2);
          // SAFETY: the loop initializes exactly the first `frame.len()` bytes,
          // which `set_len` publishes.
          for (slot, byte) in unsafe { block.as_uninit() }.iter_mut().zip(&frame) {
            slot.write(*byte);
          }
          // SAFETY: exactly `frame.len()` bytes were initialized above.
          unsafe { block.set_len(frame.len()) };
          let (res, _block) = stream.write_all(block).await;
          res?;
          let (res, back) = stream.read_exact(got).await;
          got = back;
          res?;
          if got != frame {
            return Err(io::Error::new(ErrorKind::InvalidData, "echo mismatch"));
          }
        }
        Ok::<_, io::Error>(())
      }));
      if (worker_idx + 1) % CONNECT_WAVE_LEN == 0 {
        // Pace the connect storm below the listener queue depth: yield until
        // the server drains the wave, but stop once the acceptor stays idle for
        // consecutive slices so a dead acceptor cannot stall the whole wave.
        let mut last = accepted.get();
        let mut stall_cnt = 0usize;
        for _ in 0..WAVE_WAIT_LIMIT {
          if (worker_idx + 1).saturating_sub(accepted.get()) < CONNECT_WAVE_LEN {
            break;
          }
          sleep(WAVE_POLL_SLICE).await;
          let now = accepted.get();
          if now == last {
            stall_cnt += 1;
            if stall_cnt >= WAVE_STALL_LIMIT {
              break;
            }
          } else {
            stall_cnt = 0;
            last = now;
          }
        }
      }
    }
    for join in join_li {
      timeout(BURST_TIMEOUT, join)
        .await
        .expect("client task timed out")
        .expect("client task")?;
    }
    timeout(BURST_TIMEOUT, server)
      .await
      .expect("accept task timed out")
      .expect("accept task")?;
    assert_eq!(done.get(), BURST_OP_CNT, "every operation ran once");

    peak_rss = rss_kb();
    drop(hold_li);

    // Three full 1 Hz reclaim ticks run while the runtime stays idle.
    sleep(RECLAIM_WAIT).await;

    let local = core.pool().local_pool();
    let arena_final = local.total_arena_cnt();
    let mapped_final = local.mapped_byte_cnt();
    let page_final = slab.slab.borrow().live_page_cnt();
    assert_eq!(
      local.live_block_cnt(SizeClass::K1),
      0,
      "no block is still borrowed"
    );
    assert_eq!(
      slab.slab.borrow().live_slot_cnt(),
      0,
      "no slot is still live"
    );
    assert!(hio::unregister_reclaim(hook_id), "the hook unregisters");

    final_rss = rss_kb();
    stat = Some(ShrinkStat {
      arena_base,
      arena_final,
      mapped_base,
      mapped_final,
      page_peak,
      page_final,
    });
    Ok::<_, io::Error>(())
  })?;

  let stat = stat.expect("the burst records its water marks");
  assert!(
    stat.arena_final < stat.arena_base,
    "idle arenas return to the allocator: {} -> {}",
    stat.arena_base,
    stat.arena_final
  );
  assert!(
    stat.mapped_final <= stat.mapped_base / 2,
    "mapped bytes at least halve: {} -> {}",
    stat.mapped_base,
    stat.mapped_final
  );
  assert!(
    stat.page_final <= stat.page_peak / 2,
    "idle micro pages at least halve: {} -> {}",
    stat.page_peak,
    stat.page_final
  );

  if let (Some(base), Some(peak), Some(last)) = (base_rss, peak_rss, final_rss)
    && peak >= base + RSS_PEAK_MIN_KB
  {
    assert!(
      last + RSS_DROP_MIN_KB <= peak,
      "resident memory returns: {peak} KiB -> {last} KiB (baseline {base} KiB)"
    );
  }
  Ok(())
}

/// Managed pooled receive drains a burst and re-arms across rounds (issue 198).
///
/// The send side queues `HIO_BURST` datagrams (default meets the entry's
/// ready-queue bound exactly), then each round receives them back through
/// `recv_managed`, whose `io_uring` form is the socket's multishot `recvmsg`
/// entry. A second round proves the entry re-arms after a fully drained queue.
#[test]
fn udp_managed_burst_rounds() -> io::Result<()> {
  // The default stays below the driver pool depth: at that depth the kernel
  // ends its multishot request with `-ENOBUFS` and drops the datagram that
  // found no block, which no receive can wait for.
  let cnt: usize = env::var("HIO_BURST")
    .ok()
    .and_then(|raw| raw.parse().ok())
    .unwrap_or(32);
  let rounds: usize = env::var("HIO_ROUNDS")
    .ok()
    .and_then(|raw| raw.parse().ok())
    .unwrap_or(3);
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let any = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let sender = UdpSock::bind(core.clone(), any)?;
    let receiver = UdpSock::bind(core.clone(), any)?;
    let peer = receiver.local_addr()?;
    for round in 0..rounds {
      for idx in 0..cnt {
        let mut payload = [0_u8; UDP_PKT_LEN];
        payload[0] = idx as u8;
        payload[1] = (idx >> 8) as u8;
        let (res, _buf) = sender.send_to(payload.to_vec(), peer).await;
        res.map_err(|err| io::Error::other(format!("send of round {round}: {err:?}")))?;
      }
      for idx in 0..cnt {
        let (meta, block) = receiver.recv_managed().await.map_err(|err| {
          io::Error::new(
            io::ErrorKind::TimedOut,
            format!("managed receive of round {round} datagram {idx}: {err:?}"),
          )
        })?;
        assert_eq!(meta.len, UDP_PKT_LEN, "round {round} datagram {idx} length");
        assert_eq!(
          &block[..2],
          &[idx as u8, (idx >> 8) as u8],
          "order in round {round}"
        );
        drop(block);
      }
    }
    Ok::<(), io::Error>(())
  })
}

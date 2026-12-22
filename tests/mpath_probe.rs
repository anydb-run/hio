//! `mpath` compatibility probe: UDP multipath batching with non-blocking
//! drain, TCP simultaneous-open duplex framing, and the SSH-agent plus `msync`
//! file pipeline over local sockets and positional I/O.
//!
//! The three scenarios mirror the real call shapes of `mpath-hio`,
//! `mpath-link-tcp`, `mpath-link-udp`, `mpath-ssh` and `msync`: port pools,
//! coalesced datagrams, reuse-bound hole punching, split duplex halves, a local
//! agent wire protocol, atomic small-file waves and reused-stage bulk copying.

#![cfg(all(
  feature = "fs",
  feature = "sync",
  feature = "tcp",
  feature = "udp",
  feature = "uds",
  not(miri)
))]
#![expect(
  clippy::disallowed_macros,
  reason = "the test binary reports skipped platform cases on stderr"
)]
#[cfg(unix)]
use std::{
  env, fs as sys_fs,
  path::{Path, PathBuf},
  process,
  thread::{self, ThreadId},
};
use std::{
  io::{self, ErrorKind},
  net::{Ipv4Addr, SocketAddr, UdpSocket as StdUdpSocket},
  num::NonZeroUsize,
  rc::Rc,
  time::Duration,
};

use hio::{
  IoError, IoResult, Runtime,
  buf::{
    AsyncReadRent, AsyncWriteRentVec, IoBuf, IoBufMut, LocalBufMut, PooledBuf, ReadRentExt,
    SizeClass, WriteRentExt,
  },
  current_net_core,
  net::{Domain, NetCore, Shutdown, SockCfg},
  sync::{Mutex, Notify},
  tcp::{BoundTcpSock, DEFAULT_BACKLOG, TcpSock, TcpStream},
  time::{sleep, timeout},
  try_current_net_core,
  udp::{BATCH_CAP, SegSize, UdpError, UdpPktMeta, UdpRecvBatch, UdpSendBatch, UdpSock},
};
#[cfg(unix)]
use hio::{
  buf::AlignedBuf,
  fs::{self, open_opt},
  r#trait::RemoteWake,
  uds::{UnixListener, UnixStream},
};

/// Sockets a bound datagram port pool spans.
const POOL_CNT: usize = 4;
/// Non-zero pool width the batch bind entry point requires.
const POOL_CNT_NZ: NonZeroUsize = match NonZeroUsize::new(POOL_CNT) {
  Some(cnt) => cnt,
  None => panic!("POOL_CNT must be non-zero"),
};

/// Payload bytes of one batched datagram.
const PKT_LEN: usize = 1024;

/// Datagrams sent in the batched burst, above one [`BATCH_CAP`] window.
const PKT_CNT: usize = 70;

/// Receive buffer of the batch socket, large enough for the whole burst.
const RCV_BUF: usize = 256 * 1024;

/// Send buffer of the batch socket.
const SND_BUF: usize = 64 * 1024;

/// Send buffer of the coalescing socket, small enough to expose backpressure.
const GSO_SND_BUF: usize = 4096;

/// Segment payload of one coalesced send.
const GSO_SEG: u16 = 512;

/// Non-blocking coalesced sends attempted before the drain stops.
const GSO_TRY_CNT: usize = 16;

/// Receive slots of the GRO socket, wide enough to hold one coalesced run.
const GSO_SLOT_CNT: usize = 16;

/// Type-of-service byte carrying the ECN capability bits.
const ECN_TOS: u8 = 0b10;

/// Delay that lets the receiver park before the sender wakes it.
const WARMUP_DELAY: Duration = Duration::from_millis(2);

/// Bound of one timed socket operation.
const IO_TIMEOUT: Duration = Duration::from_secs(5);

/// Bytes of one TCP duplex frame, matching one 2 KB pool block.
const FRAME_LEN: usize = 2048;

/// Frames each direction of the duplex stream carries.
const FRAME_CNT: usize = 128;

/// Byte filled by the first duplex peer.
const DIR_A: u8 = 0xa1;

/// Byte filled by the second duplex peer.
const DIR_B: u8 = 0x5c;

/// Requests one agent session serves.
#[cfg(unix)]
const AGENT_REQ_CNT: usize = 8;

/// Payload bytes of one agent request.
#[cfg(unix)]
const AGENT_REQ_LEN: usize = 64;

/// SSH agent sign-response message number.
#[cfg(unix)]
const SSH_AGENT_SIGN_RESPONSE: u8 = 14;

/// Small files written atomically in one concurrent wave.
#[cfg(unix)]
const WAVE_CNT: usize = 64;

/// Payload bytes of one small file.
#[cfg(unix)]
const SMALL_LEN: usize = 1024;

/// Bytes of the bulk file copied through one reused stage.
#[cfg(unix)]
const BIG_LEN: usize = 256 * 1024;

/// Bytes one staged bulk copy moves per iteration.
#[cfg(unix)]
const CHUNK_LEN: usize = 32 * 1024;

/// Temporary directory removed when the test ends, whatever the outcome.
#[cfg(unix)]
struct TempDir {
  /// Directory owned by the guard.
  path: PathBuf,
}

#[cfg(unix)]
impl TempDir {
  /// Creates a fresh directory named for `tag`.
  fn new(tag: &str) -> io::Result<Self> {
    let path = env::temp_dir().join(format!("hio-mpath-{tag}-{}", process::id()));
    let _ = sys_fs::remove_dir_all(&path);
    sys_fs::create_dir_all(&path)?;
    Ok(Self { path })
  }
}

#[cfg(unix)]
impl Drop for TempDir {
  fn drop(&mut self) {
    let _ = sys_fs::remove_dir_all(&self.path);
  }
}

/// Local socket path kept below the macOS `SUN_LEN` bound.
#[cfg(unix)]
fn sock_path(dir: &Path) -> PathBuf {
  let path = dir.join("agent.sock");
  if path.as_os_str().len() < 96 {
    return path;
  }
  Path::new("/tmp").join(format!("hio-mpath-{}.sock", process::id()))
}

/// Lends one 2 KB pooled block holding `payload`.
///
/// Every byte of the block is initialized, so a caller may hand the whole block
/// to a coalesced send or a frame writer.
fn pooled_block(core: &NetCore, payload: &[u8]) -> PooledBuf {
  assert!(
    payload.len() <= SizeClass::K2.block_size(),
    "payload exceeds the 2 KB pool class"
  );
  let mut buf = core.pool().alloc_class(SizeClass::K2);
  // SAFETY: the loop initializes exactly the first `payload.len()` bytes, which
  // `set_len` publishes.
  for (slot, byte) in unsafe { buf.as_uninit() }.iter_mut().zip(payload) {
    slot.write(*byte);
  }
  // SAFETY: the loop initialized exactly `payload.len()` bytes, never more than
  // the 2 KB capacity.
  unsafe { buf.set_len(payload.len()) };
  buf
}

/// Checks one datagram batch and appends the sequence number of every payload.
fn collect_pkt(batch: &UdpRecvBatch<PooledBuf>, order_li: &mut Vec<u32>) {
  for idx in 0..batch.recv_cnt() {
    let (pkt, meta) = batch.pkt(idx).expect("published datagram");
    assert_eq!(meta.len, pkt.len(), "metadata matches the published slot");
    assert_eq!(meta.addr.ip(), Ipv4Addr::LOCALHOST);
    assert_eq!(pkt.len(), PKT_LEN);
    order_li.push(u32::from_be_bytes([pkt[0], pkt[1], pkt[2], pkt[3]]));
  }
}

/// Drains one socket through the non-blocking batch path until it reports
/// `None`, appending the sequence number of every payload.
fn drain_order(
  sock: &UdpSock,
  batch: &mut UdpRecvBatch<PooledBuf>,
  order_li: &mut Vec<u32>,
) -> io::Result<()> {
  loop {
    batch.reset();
    match sock.try_recv_batch(batch) {
      None => return Ok(()),
      Some(Ok(0)) => return Ok(()),
      Some(Ok(_)) => collect_pkt(batch, order_li),
      Some(Err(err)) => return Err(err.into()),
    }
  }
}

/// Drains one socket through the non-blocking batch path until it reports
/// `None`, returning the payload bytes received.
fn drain_byte(sock: &UdpSock, batch: &mut UdpRecvBatch<PooledBuf>) -> io::Result<usize> {
  let mut byte_cnt = 0usize;
  loop {
    batch.reset();
    match sock.try_recv_batch(batch) {
      None => break,
      Some(Ok(0)) => break,
      Some(Ok(_)) => {
        for idx in 0..batch.recv_cnt() {
          let (pkt, meta) = batch.pkt(idx).expect("published datagram");
          assert_eq!(pkt.len(), meta.len, "metadata matches the slot");
          byte_cnt += pkt.len();
        }
      }
      Some(Err(err)) => return Err(err.into()),
    }
  }
  Ok(byte_cnt)
}

/// Binds a contiguous datagram port pool with `opt`, retrying when a neighbour
/// port is taken.
fn bind_udp_pool_with_cfg(
  core: &NetCore,
  cnt: NonZeroUsize,
  opt: &SockCfg,
) -> io::Result<Vec<UdpSock>> {
  for _ in 0..8 {
    let probe = StdUdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    let base = probe.local_addr()?.port();
    drop(probe);
    if usize::from(base) + cnt.get().saturating_sub(1) > usize::from(u16::MAX) {
      continue;
    }
    if let Ok(sock_li) =
      UdpSock::bind_pool_with_cfg(core.clone(), (Ipv4Addr::LOCALHOST, base), cnt, opt)
    {
      return Ok(sock_li);
    }
  }
  // Windows hands out ephemeral ports from a randomized block and may reserve
  // most of it, so a random anchor rarely has free neighbours. Scan a private
  // range instead, which no ephemeral allocator touches.
  for base in 20_000..40_000_u16 {
    if let Ok(sock_li) =
      UdpSock::bind_pool_with_cfg(core.clone(), (Ipv4Addr::LOCALHOST, base), cnt, opt)
    {
      return Ok(sock_li);
    }
  }
  Err(io::Error::other("no contiguous UDP port range available"))
}

/// Binds a contiguous datagram port pool with default options.
fn bind_udp_pool(core: &NetCore, cnt: NonZeroUsize) -> io::Result<Vec<UdpSock>> {
  bind_udp_pool_with_cfg(core, cnt, &SockCfg::new())
}

/// Metadata of a slot that holds no datagram.
fn empty_meta() -> UdpPktMeta {
  UdpPktMeta {
    addr: SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
    len: 0,
    gso_seg: 0,
    ecn: 0,
    truncated: false,
  }
}

/// Offers every receive slot to a non-blocking slice batch receive.
fn poll_recv_slice(
  sock: &UdpSock,
  slot_li: &mut [Vec<u8>],
  meta_li: &mut [UdpPktMeta],
) -> Option<IoResult<usize>> {
  let mut buf_li: Vec<&mut [u8]> = slot_li.iter_mut().map(Vec::as_mut_slice).collect();
  sock.try_recv_slice_batch(&mut buf_li, meta_li)
}

/// Drains `want` payload bytes through the non-blocking slice path.
async fn drain_slice(
  sock: &UdpSock,
  slot_li: &mut [Vec<u8>],
  meta_li: &mut [UdpPktMeta],
  want: usize,
) -> io::Result<usize> {
  let mut got = 0usize;
  while got < want {
    match poll_recv_slice(sock, slot_li, meta_li) {
      None | Some(Ok(0)) => sleep(WARMUP_DELAY).await,
      Some(Ok(cnt)) => {
        for meta in &meta_li[..cnt] {
          got += meta.len;
        }
      }
      Some(Err(err)) => return Err(err.into()),
    }
  }
  Ok(got)
}

/// Writes one `[u16_be len, payload]` frame from two pooled segments.
///
/// The two buffers travel as an array, so the iovec table stays on the stack and
/// the call allocates no `Vec` for the scatter list.
async fn write_frame<W: AsyncWriteRentVec>(
  sink: &mut W,
  core: &NetCore,
  payload: &[u8],
) -> io::Result<()> {
  let len = u16::try_from(payload.len())
    .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "frame is longer than u16"))?;
  let head = pooled_block(core, &len.to_be_bytes());
  let body = pooled_block(core, payload);
  let (res, _, _pair) = sink.write_vec_all([head, body]).await;
  res.map_err(Into::into)
}

/// Reads one `[u16_be len, payload]` frame.
async fn read_frame<R: AsyncReadRent>(src: &mut R) -> io::Result<Vec<u8>> {
  let (res, head) = src.read_exact(LocalBufMut::with_cap(2)).await;
  res.map_err(io::Error::from)?;
  let head = head.as_slice();
  let len = usize::from(u16::from_be_bytes([head[0], head[1]]));
  let (res, body) = src.read_exact(vec![0u8; len]).await;
  res.map_err(io::Error::from)?;
  Ok(body)
}

/// Binds one reuse-enabled TCP socket on an ephemeral local port.
fn bound_tcp(core: &NetCore) -> io::Result<BoundTcpSock> {
  TcpSock::with_opt(
    core.clone(),
    Domain::V4,
    SockCfg::new()
      .with_reuse_addr(true)
      .with_reuse_port(true)
      .with_nodelay(true),
  )
  .bind((Ipv4Addr::LOCALHOST, 0))
  .map_err(io::Error::from)
}

/// Builds one connected pair, preferring a true simultaneous open.
///
/// Both peers bind a reuse-enabled local port and dial at once. A zero-latency
/// loopback pair can complete the first dial before the second socket enters
/// `SYN_SENT`, which the kernel answers with a refusal; that case falls back to
/// the same reuse-bound sockets coordinated through one listener.
async fn tcp_pair(core: &NetCore) -> io::Result<((TcpStream, TcpStream), bool)> {
  let a = bound_tcp(core)?;
  let a_addr = a.local_addr()?;
  let b = bound_tcp(core)?;
  let b_addr = b.local_addr()?;
  let dial_a = hio::spawn_local(async move { a.connect(b_addr).await });
  let dial_b = hio::spawn_local(async move { b.connect(a_addr).await });
  let sim = async {
    let a = dial_a.await.expect("dial a task")?;
    let b = dial_b.await.expect("dial b task")?;
    Ok::<_, io::Error>((a, b))
  };
  match timeout(IO_TIMEOUT, sim).await {
    Ok(Ok(pair)) => Ok((pair, true)),
    Ok(Err(err)) if err.kind() == ErrorKind::ConnectionRefused => {
      let server = bound_tcp(core)?;
      let server_addr = server.local_addr()?;
      let listener = server.listen(DEFAULT_BACKLOG)?;
      let client = bound_tcp(core)?.connect(server_addr).await?;
      let (accepted, _peer) = listener.accept().await?;
      listener.close().await?;
      Ok(((accepted, client), false))
    }
    Ok(Err(err)) => Err(err),
    Err(_elapsed) => Err(io::Error::new(
      ErrorKind::TimedOut,
      "simultaneous open timed out",
    )),
  }
}

/// Waits until `flag` turns true, parking on `notify` between checks.
async fn wait_flag(flag: &Mutex<bool>, notify: &Notify) {
  loop {
    if *flag.lock().await {
      return;
    }
    notify.notified().await;
  }
}

/// 64-bit FNV-1a digest of `data`, computed on the external compute thread.
#[cfg(unix)]
fn fnv(data: &[u8]) -> u64 {
  const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
  const PRIME: u64 = 0x0000_0100_0000_01b3;
  data.iter().fold(OFFSET, |hash, &byte| {
    (hash ^ u64::from(byte)).wrapping_mul(PRIME)
  })
}

/// A bound port pool spans consecutive ports, an adopted standard socket reads,
/// and one RX wake drains through the non-blocking batch and GSO fast paths.
#[test]
fn udp_multipath_batch_and_gso_fast_path() -> io::Result<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let any = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));

    // A pool anchored on an explicit base binds `base..base + cnt`.
    let pool = bind_udp_pool(&core, POOL_CNT_NZ)?;
    assert_eq!(pool.len(), POOL_CNT);
    for pair in pool.windows(2) {
      let first = pair[0].local_addr()?;
      let next = pair[1].local_addr()?;
      assert_eq!(next.port(), first.port() + 1, "pool ports stay contiguous");
      assert_eq!(next.ip(), Ipv4Addr::LOCALHOST);
    }
    for sock in pool {
      sock.close().await?;
    }

    // Adopting a standard socket keeps the descriptor's bound port and state.
    const ADOPT_MSG: &[u8] = b"mpath-adopt";
    let std_sock = StdUdpSocket::bind(any)?;
    let adopted = UdpSock::from_std(core.clone(), std_sock)?;
    let adopted_addr = adopted.local_addr()?;
    let plain = UdpSock::bind(core.clone(), any)?;
    let (res, _blk) = plain
      .send_to(pooled_block(&core, ADOPT_MSG), adopted_addr)
      .await;
    res.map_err(io::Error::from)?;
    let (res, buf) = timeout(IO_TIMEOUT, adopted.recv_from(vec![0u8; ADOPT_MSG.len()]))
      .await
      .expect("adopted socket receive timed out");
    let (cnt, _from) = res.map_err(io::Error::from)?;
    assert_eq!(&buf[..cnt], ADOPT_MSG);
    adopted.close().await?;
    plain.close().await?;

    // One burst crosses one BATCH_CAP window, so the async wake is followed by a
    // non-blocking drain until the socket reports `None`.
    let rx = UdpSock::bind_with_cfg(
      core.clone(),
      any,
      &SockCfg::new().with_rcv_buf(Some(RCV_BUF)),
    )?;
    let tx = UdpSock::bind_with_cfg(
      core.clone(),
      any,
      &SockCfg::new().with_snd_buf(Some(SND_BUF)),
    )?;
    let peer = rx.local_addr()?;
    // The batch receiver keeps GRO off so one published slot stays one datagram.
    tx.set_tos_ecn(ECN_TOS)?;

    let tx_core = core.clone();
    let tx_task = hio::spawn_local(async move {
      // The receiver registers first, so the burst itself wakes it through RX.
      sleep(WARMUP_DELAY).await;
      let mut sent = 0usize;
      for base in (0..PKT_CNT).step_by(BATCH_CAP) {
        let end = (base + BATCH_CAP).min(PKT_CNT);
        let mut batch = UdpSendBatch::<PooledBuf>::new();
        for idx in base..end {
          let mut pkt = [0u8; PKT_LEN];
          pkt[..4].copy_from_slice(&(idx as u32).to_be_bytes());
          batch.push(pooled_block(&tx_core, &pkt), peer)?;
        }
        let (res, _batch) = tx.send_batch(batch).await;
        sent += res.map_err(io::Error::from)?;
      }
      Ok::<usize, io::Error>(sent)
    });

    let (res, mut batch) = rx
      .recv_batch(UdpRecvBatch::from_net_pool(
        core.pool(),
        BATCH_CAP,
        SizeClass::K2,
      ))
      .await;
    let first = res.map_err(io::Error::from)?;
    assert!(first > 0, "the parked receive wakes with datagrams");
    let mut order_li = Vec::with_capacity(PKT_CNT);
    collect_pkt(&batch, &mut order_li);
    // The sender finishes before the drain, so every datagram the kernel
    // accepted is either published or still queued for the fast path.
    assert_eq!(tx_task.await.expect("udp send task")?, PKT_CNT);
    drain_order(&rx, &mut batch, &mut order_li)?;
    // The tail of the burst may still be queued behind the send completion, so
    // wait for one RX wake and drain again instead of trusting the first empty
    // non-blocking poll.
    while order_li.len() < PKT_CNT {
      let (res, back) = timeout(IO_TIMEOUT, rx.recv_batch(batch))
        .await
        .expect("queued datagram flush timed out");
      batch = back;
      let cnt = res.map_err(io::Error::from)?;
      if cnt == 0 {
        break;
      }
      collect_pkt(&batch, &mut order_li);
      drain_order(&rx, &mut batch, &mut order_li)?;
    }
    assert_eq!(
      order_li.len(),
      PKT_CNT,
      "every datagram of the burst arrives"
    );
    for (idx, &order) in order_li.iter().enumerate() {
      assert_eq!(order, idx as u32, "loopback keeps the send order");
    }

    // A 2 KB pooled block splits into four coalesced segments per non-blocking
    // send; the loop only parks when the send path or the burst ends. A fresh
    // receiver enables GRO, so its slots are the 64 KB class: one coalesced run
    // may carry many segments and must not be truncated to a 2 KB slot.
    let gso_rx = UdpSock::bind_with_cfg(
      core.clone(),
      any,
      &SockCfg::new().with_rcv_buf(Some(RCV_BUF)),
    )?;
    let gso_peer = gso_rx.local_addr()?;
    gso_rx.set_gro(true)?;
    let mut gso_batch = UdpRecvBatch::with_buf_li(
      (0..GSO_SLOT_CNT)
        .map(|_| core.pool().alloc_class(SizeClass::K64))
        .collect(),
    );
    let gso_tx = UdpSock::bind_with_cfg(
      core.clone(),
      any,
      &SockCfg::new().with_snd_buf(Some(GSO_SND_BUF)),
    )?;
    let mut gso = core.pool().alloc_class(SizeClass::K2);
    // SAFETY: the loop initializes the whole block, which `set_len` publishes.
    for (idx, slot) in unsafe { gso.as_uninit() }.iter_mut().enumerate() {
      slot.write((idx as u8).wrapping_mul(7));
    }
    // SAFETY: the loop above initialized the whole 2 KB block.
    unsafe { gso.set_len(SizeClass::K2.block_size()) };
    let mut gso_byte_cnt = 0usize;
    let mut recv_byte_cnt = 0usize;
    let mut gso_blocked = false;
    for _ in 0..GSO_TRY_CNT {
      match gso_tx.try_send_gso(
        gso.as_init(),
        gso_peer,
        SegSize::new(GSO_SEG).expect("non-zero seg"),
      ) {
        None => {
          gso_blocked = true;
          break;
        }
        Some(Ok(0)) => break,
        Some(Ok(cnt)) => gso_byte_cnt += cnt,
        Some(Err(UdpError::Io(err))) if err.kind() == ErrorKind::WouldBlock => {
          gso_blocked = true;
          break;
        }
        Some(Err(err)) => return Err(err.into()),
      }
      // Drain between sends so the loopback queue never overflows.
      recv_byte_cnt += drain_byte(&gso_rx, &mut gso_batch)?;
    }
    recv_byte_cnt += drain_byte(&gso_rx, &mut gso_batch)?;
    // A coalesced run may flush after the last non-blocking poll, so wait for
    // one RX wake per outstanding run instead of dropping the tail.
    while recv_byte_cnt < gso_byte_cnt {
      let (res, back) = timeout(IO_TIMEOUT, gso_rx.recv_batch(gso_batch))
        .await
        .expect("coalesced run flush timed out");
      gso_batch = back;
      let cnt = res.map_err(io::Error::from)?;
      if cnt == 0 {
        break;
      }
      for idx in 0..gso_batch.recv_cnt() {
        let (pkt, meta) = gso_batch.pkt(idx).expect("published segment");
        assert_eq!(pkt.len(), meta.len, "metadata matches the slot");
        recv_byte_cnt += pkt.len();
      }
      recv_byte_cnt += drain_byte(&gso_rx, &mut gso_batch)?;
    }
    assert!(gso_byte_cnt > 0, "the non-blocking GSO path moves segments");
    assert_eq!(gso_byte_cnt % usize::from(GSO_SEG), 0);
    assert_eq!(
      recv_byte_cnt, gso_byte_cnt,
      "the RX fast path drains every coalesced byte"
    );
    if gso_blocked {
      eprintln!("mpath: the coalesced send path reported backpressure");
    }

    gso_tx.close().await?;
    gso_rx.close().await?;
    rx.close().await?;
    Ok::<_, io::Error>(())
  })
}

/// The network context belongs to its runtime driver: sequential and nested
/// runs of one runtime reuse it, while another runtime gets its own.
#[test]
fn net_core_follows_its_driver() -> io::Result<()> {
  assert!(
    try_current_net_core().is_none(),
    "the accessor needs an active runtime"
  );
  let rt = Runtime::new()?;
  let first = rt.block_on(async {
    let head = current_net_core();
    let tail = current_net_core();
    assert!(
      Rc::ptr_eq(head.driver_rc(), tail.driver_rc()),
      "one run shares one driver"
    );
    assert!(
      Rc::ptr_eq(head.pool_rc(), tail.pool_rc()),
      "one run shares one pool"
    );
    assert!(try_current_net_core().is_some(), "the context is active");
    head
  });
  assert!(
    try_current_net_core().is_none(),
    "the accessor does not expose a context outside block_on"
  );
  // A second run of the same runtime keeps the pool the first run built.
  let second = rt.block_on(async {
    let again = current_net_core();
    assert!(
      Rc::ptr_eq(first.pool_rc(), again.pool_rc()),
      "a sequential run reuses the pool of its driver"
    );
    again
  });
  assert!(
    Rc::ptr_eq(first.pool_rc(), second.pool_rc()),
    "both runs share one pool"
  );
  // Another runtime running on the same thread gets its own context.
  let other = Runtime::new()?;
  let third = other.block_on(async { current_net_core() });
  assert!(
    !Rc::ptr_eq(second.pool_rc(), third.pool_rc()),
    "each runtime keeps its own pool"
  );
  Ok(())
}

/// The facade re-exports the portable result pair and the datagram metadata.
#[test]
fn facade_reexports_io_pair_and_udp_meta() {
  fn take_result(res: IoResult<u8>) -> Option<u8> {
    res.ok()
  }
  fn make_error() -> IoError {
    UdpError::EmptyBatch.into()
  }
  assert_eq!(take_result(Ok(7)), Some(7));
  assert_eq!(make_error().kind(), ErrorKind::InvalidInput);
  let meta = empty_meta();
  assert_eq!(meta.len, 0);
  assert_eq!(meta.gso_seg, 0);
}

/// A contiguous pool binds with a per-socket option, and the non-blocking slice
/// and caller-segmented send entry points move datagrams on loopback.
#[test]
fn udp_pool_cfg_slice_batch_and_gso_vec() -> io::Result<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    let opt = SockCfg::new().with_dont_frag(true);
    let pool = bind_udp_pool_with_cfg(&core, POOL_CNT_NZ, &opt)?;
    assert_eq!(pool.len(), POOL_CNT);
    for pair in pool.windows(2) {
      let first = pair[0].local_addr()?;
      let next = pair[1].local_addr()?;
      assert_eq!(next.port(), first.port() + 1, "pool ports stay contiguous");
    }
    for sock in pool {
      sock.close().await?;
    }

    let any = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let rx = UdpSock::bind_with_cfg(
      core.clone(),
      any,
      &SockCfg::new().with_rcv_buf(Some(RCV_BUF)),
    )?;
    let tx = UdpSock::bind_with_cfg(
      core.clone(),
      any,
      &SockCfg::new().with_snd_buf(Some(SND_BUF)),
    )?;
    let peer = rx.local_addr()?;
    let mut slot_li: Vec<Vec<u8>> = (0..BATCH_CAP).map(|_| vec![0u8; PKT_LEN]).collect();
    let mut meta_li = vec![empty_meta(); BATCH_CAP];

    // One destination broadcasts every payload of the batch.
    let pay_li: [&[u8]; 4] = [b"alpha", b"beta", b"gamma", b"delta"];
    let want: usize = pay_li.iter().map(|pay| pay.len()).sum();
    let mut accepted = 0usize;
    let mut try_cnt = 0;
    while accepted == 0 {
      match tx.try_send_slice_batch(&pay_li, &[peer]) {
        Some(Ok(cnt)) => accepted = cnt,
        Some(Err(err)) => return Err(err.into()),
        None => {
          try_cnt += 1;
          assert!(try_cnt < GSO_TRY_CNT, "the batch send never became ready");
          sleep(WARMUP_DELAY).await;
        }
      }
    }
    assert_eq!(accepted, pay_li.len(), "the batch accepts every payload");
    let got = timeout(
      IO_TIMEOUT,
      drain_slice(&rx, &mut slot_li, &mut meta_li, want),
    )
    .await
    .expect("slice batch receive timed out")?;
    assert_eq!(got, want, "every batched payload arrives");

    // Coalesced segments supplied by the caller take the vector entry point.
    let seg_a = vec![0xa5u8; usize::from(GSO_SEG)];
    let seg_b = vec![0x5au8; usize::from(GSO_SEG)];
    let seg_li: [&[u8]; 2] = [&seg_a, &seg_b];
    let gso_want = seg_a.len() + seg_b.len();
    let mut gso_got = 0usize;
    let mut gso_try = 0;
    while gso_got == 0 {
      match tx.try_send_gso_vec(&seg_li, peer, SegSize::new(GSO_SEG).expect("non-zero seg")) {
        Some(Ok(cnt)) => gso_got = cnt,
        Some(Err(UdpError::Io(err))) if err.kind() == ErrorKind::WouldBlock => {
          gso_try += 1;
          assert!(
            gso_try < GSO_TRY_CNT,
            "the coalesced send never became ready"
          );
          sleep(WARMUP_DELAY).await;
        }
        Some(Err(err)) => return Err(err.into()),
        None => {
          gso_try += 1;
          assert!(
            gso_try < GSO_TRY_CNT,
            "the coalesced send never became ready"
          );
          sleep(WARMUP_DELAY).await;
        }
      }
    }
    assert_eq!(gso_got, gso_want, "the coalesced send moves every byte");
    let got = timeout(
      IO_TIMEOUT,
      drain_slice(&rx, &mut slot_li, &mut meta_li, gso_want),
    )
    .await
    .expect("coalesced receive timed out")?;
    assert_eq!(got, gso_want, "every coalesced byte arrives");

    tx.close().await?;
    rx.close().await?;
    Ok::<_, io::Error>(())
  })
}

/// Both peers bind reuse-enabled local ports and dial concurrently; the split
/// halves then exchange length-framed payloads in both directions.
#[test]
fn tcp_simultaneous_open_duplex_framing() -> io::Result<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));
    // Both dials are queued before either completion is awaited, which is the
    // simultaneous-open shape `mpath-link-tcp::connect_reuse` uses.
    let ((a, b), sim_open) = tcp_pair(&core).await?;
    #[cfg(target_os = "macos")]
    assert!(sim_open, "macOS loopback completes a simultaneous open");
    if !sim_open {
      eprintln!(
        "mpath: loopback refused the zero-latency simultaneous open; using the coordinated fallback"
      );
    }
    assert_eq!(a.local_addr()?.ip(), Ipv4Addr::LOCALHOST);
    assert_eq!(b.local_addr()?.ip(), Ipv4Addr::LOCALHOST);
    assert_ne!(a.local_addr()?.port(), b.local_addr()?.port());
    assert_eq!(a.peer_addr()?, b.local_addr()?);
    assert_eq!(b.peer_addr()?, a.local_addr()?);

    let (mut a_rd, mut a_wr) = a.into_split();
    let (mut b_rd, mut b_wr) = b.into_split();
    let a_done = Rc::new(Mutex::new(false));
    let b_done = Rc::new(Mutex::new(false));
    let a_notify = Rc::new(Notify::new());
    let b_notify = Rc::new(Notify::new());

    // Direction A -> B: one writer and one reader run as independent local
    // tasks on the same core, so both directions make progress at once.
    let (a_wr_core, a_rd_flag, a_rd_notify) =
      (core.clone(), Rc::clone(&a_done), Rc::clone(&a_notify));
    let send_a = hio::spawn_local(async move {
      for _ in 0..FRAME_CNT {
        write_frame(&mut a_wr, &a_wr_core, &[DIR_A; FRAME_LEN]).await?;
      }
      wait_flag(&a_rd_flag, &a_rd_notify).await;
      a_wr.shutdown(Shutdown::Write).await?;
      Ok::<_, io::Error>(())
    });
    let recv_a = hio::spawn_local(async move {
      let mut byte_cnt = 0usize;
      for _ in 0..FRAME_CNT {
        let frame = read_frame(&mut a_rd).await?;
        assert_eq!(frame.len(), FRAME_LEN, "frame header round-trips");
        assert!(
          frame.iter().all(|&byte| byte == DIR_B),
          "A reads only B's payload"
        );
        byte_cnt += frame.len();
      }
      *a_done.lock().await = true;
      a_notify.notify_one();
      Ok::<_, io::Error>(byte_cnt)
    });

    let (b_wr_core, b_rd_flag, b_rd_notify) =
      (core.clone(), Rc::clone(&b_done), Rc::clone(&b_notify));
    let send_b = hio::spawn_local(async move {
      for _ in 0..FRAME_CNT {
        write_frame(&mut b_wr, &b_wr_core, &[DIR_B; FRAME_LEN]).await?;
      }
      wait_flag(&b_rd_flag, &b_rd_notify).await;
      b_wr.shutdown(Shutdown::Write).await?;
      Ok::<_, io::Error>(())
    });
    let recv_b = hio::spawn_local(async move {
      let mut byte_cnt = 0usize;
      for _ in 0..FRAME_CNT {
        let frame = read_frame(&mut b_rd).await?;
        assert_eq!(frame.len(), FRAME_LEN);
        assert!(frame.iter().all(|&byte| byte == DIR_A));
        byte_cnt += frame.len();
      }
      *b_done.lock().await = true;
      b_notify.notify_one();
      Ok::<_, io::Error>(byte_cnt)
    });

    send_a.await.expect("send a task")?;
    send_b.await.expect("send b task")?;
    let got_a = recv_a.await.expect("recv a task")?;
    let got_b = recv_b.await.expect("recv b task")?;
    assert_eq!(got_a, FRAME_CNT * FRAME_LEN);
    assert_eq!(got_b, FRAME_CNT * FRAME_LEN);
    Ok::<_, io::Error>(())
  })
}

/// One UDS agent session serves length-prefixed request/response messages, then
/// the `msync` pipeline writes 64 small files atomically and copies a bulk file
/// through one reused stage while an external thread computes and wakes the core.
#[cfg(unix)]
#[test]
fn uds_agent_and_sync_pipeline() -> io::Result<()> {
  let dir = TempDir::new("pipeline")?;
  let rt = Runtime::new()?;
  rt.block_on(async {
    let core = NetCore::new(Rc::clone(rt.driver()));

    // Local agent wire protocol: `[u32_be len, request]` in, `[u32_be len,
    // kind, u32_be body_len, body]` out.
    let path = sock_path(&dir.path);
    let _ = sys_fs::remove_file(&path);
    let listener = UnixListener::bind(core.clone(), &path)?;
    let agent_core = core.clone();
    let agent = hio::spawn_local(async move {
      let mut stream = listener.accept().await?;
      let mut served = 0usize;
      loop {
        let (res, head) = stream.read_exact(LocalBufMut::with_cap(4)).await;
        if let Err(err) = res {
          if err.kind() == ErrorKind::UnexpectedEof {
            break;
          }
          return Err(io::Error::from(err));
        }
        let head = head.as_slice();
        let req_len = usize::try_from(u32::from_be_bytes([head[0], head[1], head[2], head[3]]))
          .expect("request length fits usize");
        if req_len == 0 {
          break;
        }
        let (res, body) = stream.read_exact(vec![0u8; req_len]).await;
        res.map_err(io::Error::from)?;
        let mut reply = Vec::with_capacity(5 + body.len());
        reply.push(SSH_AGENT_SIGN_RESPONSE);
        reply.extend_from_slice(
          &u32::try_from(body.len())
            .expect("reply length fits u32")
            .to_be_bytes(),
        );
        reply.extend_from_slice(&body);
        let reply_len = u32::try_from(reply.len()).expect("framed reply fits u32");
        let head_buf = pooled_block(&agent_core, &reply_len.to_be_bytes());
        let body_buf = pooled_block(&agent_core, &reply);
        // A local stream serves no scatter/gather write, so the two segments
        // leave one after the other on the same handle.
        let (res, _buf) = stream.write_all(head_buf).await;
        res.map_err(io::Error::from)?;
        let (res, _buf) = stream.write_all(body_buf).await;
        res.map_err(io::Error::from)?;
        served += 1;
      }
      listener.close().await?;
      Ok::<usize, io::Error>(served)
    });

    let mut client = UnixStream::connect(core.clone(), &path).await?;
    for idx in 0..AGENT_REQ_CNT {
      let req = vec![(idx as u8).wrapping_add(1); AGENT_REQ_LEN];
      let head = pooled_block(
        &core,
        &u32::try_from(req.len())
          .expect("request length fits u32")
          .to_be_bytes(),
      );
      let body = pooled_block(&core, &req);
      let (res, _buf) = client.write_all(head).await;
      res.map_err(io::Error::from)?;
      let (res, _buf) = client.write_all(body).await;
      res.map_err(io::Error::from)?;

      let (res, rhead) = client.read_exact(LocalBufMut::with_cap(4)).await;
      res.map_err(io::Error::from)?;
      let rhead = rhead.as_slice();
      let reply_len = usize::try_from(u32::from_be_bytes([rhead[0], rhead[1], rhead[2], rhead[3]]))
        .expect("reply length fits usize");
      let (res, reply) = client.read_exact(vec![0u8; reply_len]).await;
      res.map_err(io::Error::from)?;
      assert_eq!(reply[0], SSH_AGENT_SIGN_RESPONSE);
      assert_eq!(&reply[1..5], &(req.len() as u32).to_be_bytes());
      assert_eq!(&reply[5..], req.as_slice());
    }
    // A zero-length prefix ends the session.
    let end = pooled_block(&core, &0u32.to_be_bytes());
    let (res, _buf) = client.write_all(end).await;
    res.map_err(io::Error::from)?;
    assert_eq!(agent.await.expect("agent task")?, AGENT_REQ_CNT);
    client.close().await?;
    let _ = sys_fs::remove_file(&path);

    // One wave of 64 concurrent atomic writes: the owned buffer goes straight to
    // `write_all_at`, then `.part` is renamed over the target.
    let done = Rc::new(Mutex::new(Vec::with_capacity(WAVE_CNT)));
    let mut join_li = Vec::with_capacity(WAVE_CNT);
    for idx in 0..WAVE_CNT {
      let root = dir.path.clone();
      let done = Rc::clone(&done);
      join_li.push(hio::spawn_local(async move {
        let part = root.join(format!("{idx:04}.part"));
        let target = root.join(format!("{idx:04}.dat"));
        let data = vec![idx as u8; SMALL_LEN];
        let file = open_opt()
          .write(true)
          .create(true)
          .truncate(true)
          .open(&part)
          .await?;
        // The buffer comes back, so the write kept the original allocation
        // instead of copying the payload.
        let (res, _back) = file.write_all_at(data, 0).await;
        res.map_err(io::Error::from)?;
        file.close().await?;
        fs::rename(&part, &target).await?;
        done.lock().await.push(idx);
        Ok::<(), io::Error>(())
      }));
    }
    for join in join_li {
      join.await.expect("file wave task")?;
    }
    assert_eq!(done.lock().await.len(), WAVE_CNT);
    for idx in 0..WAVE_CNT {
      let got = fs::read(dir.path.join(format!("{idx:04}.dat"))).await?;
      assert_eq!(got.len(), SMALL_LEN);
      assert!(got.iter().all(|&byte| byte == idx as u8));
    }
    fs::sync_dir(&dir.path).await?;

    // The compute pool hands a digest to an ordinary worker thread; its
    // completion reaches the core through `RemoteWake`, and the same handle is
    // signalled by the worker itself before the bulk copy resumes.
    let src_data: Vec<u8> = (0..BIG_LEN)
      .map(|idx| (idx as u8).wrapping_mul(31))
      .collect();
    let want_hash = fnv(&src_data);
    let worker_data = src_data.clone();
    let wake = rt.local_wake();
    let main_id: ThreadId = thread::current().id();
    let compute = rt.spawn_blocking(move || {
      let hash = fnv(&worker_data);
      let woke = wake.wake().is_ok();
      (thread::current().id(), hash, woke)
    });
    let (worker_id, got_hash, woke) = compute.await?;
    assert_ne!(worker_id, main_id, "the compute job runs off the core");
    assert_eq!(got_hash, want_hash);
    assert!(woke, "the worker thread wakes the core through RemoteWake");

    // Bulk copy through one reused aligned stage: `read_exact_at` and
    // `write_all_at` hand the same buffer back on every span.
    let src_path = dir.path.join("bulk.src");
    let dst_path = dir.path.join("bulk.dst");
    fs::write(&src_path, &src_data).await?;
    let src = open_opt().read(true).open(&src_path).await?;
    let dst = open_opt()
      .write(true)
      .create(true)
      .truncate(true)
      .open(&dst_path)
      .await?;
    let mut stage = AlignedBuf::with_zeroed(CHUNK_LEN);
    let mut off = 0usize;
    while off < BIG_LEN {
      let (res, back) = src.read_exact_at(stage, off as u64).await;
      res.map_err(io::Error::from)?;
      stage = back;
      let (res, back) = dst.write_all_at(stage, off as u64).await;
      res.map_err(io::Error::from)?;
      stage = back;
      off += CHUNK_LEN;
    }
    src.close().await?;
    dst.close().await?;
    assert_eq!(
      fs::read(&dst_path).await?,
      src_data,
      "the bulk copy is exact"
    );
    Ok::<_, io::Error>(())
  })
}

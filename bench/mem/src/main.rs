//! Isolated-process memory benchmark.
//!
//! `--role all` (default) compares idle-connection memory across runtimes.
//! `--role chan-resident` measures channel resident memory, spawning one
//! `--role chan-resident-child --target hio|cf|flood` process per arm so an
//! allocator free list from one arm cannot shrink another.
//!
//! Run it with `cargo run -p hio_bench_mem --profile bench`. The orchestrator
//! reaps its `server`/`client` children from `Pair::drop`, so the binary needs
//! unwinding; `[profile.bench]` pins `panic = "unwind"` while matching release
//! on `opt-level`, `lto` and `codegen-units`, keeping the RSS readings on the
//! release footing. Any abort profile is rejected at compile time below.

#![expect(
  clippy::disallowed_macros,
  reason = "benchmark binary reports results on stdout and communicates over child pipes"
)]

// `Pair::drop` reaps both bench children, and `panic = "abort"` skips `Drop`
// entirely: a server blocked in `accept` would outlive the orchestrator.
// Build this benchmark with `--profile bench`, which pins `panic = "unwind"`.
#[cfg(panic = "abort")]
compile_error!("hio_bench_mem requires panic=unwind: run with --profile bench");

mod alloc;
mod rss;

use core::{
  cell::{Cell, RefCell},
  future::poll_fn,
  hint::black_box,
  mem::size_of_val,
  num::NonZeroU64,
  task::{Poll, Waker},
  time::Duration,
};
use std::{
  env,
  io::{
    BufRead, BufReader, ErrorKind as StdErrorKind, Result as StdIoResult, Write, stdin, stdout,
  },
  net::{Ipv4Addr, SocketAddr},
  path::Path,
  process::{Child, Command, Stdio},
  rc::Rc,
  thread::sleep,
};

use crossfire::mpmc::bounded_blocking;
use hio::{
  Runtime,
  chan::mpmc::{bounded_block, unbounded_block},
  idle::{IdleEvent, IdleKey, IdleTcpSet, idle_set_on},
  net::NetCore,
  spawn_local,
  tcp::{TcpListener as HioListener, TcpStream as HioStream},
  yield_now,
};
use hio_trait::{AsyncReadRent, AsyncWriteRent, ErrorKind as HioErrorKind, IoError, IoResult};
use tokio::{
  io::{AsyncReadExt, AsyncWriteExt},
  net::{TcpListener as TokioListener, TcpStream as TokioStream},
  runtime::Builder,
  task::{LocalSet, spawn_local as tokio_spawn, yield_now as tokio_yield},
};

const ECHO_LEN: usize = 64;
const TOKIO_BUF_LEN: usize = 4096;
const DEFAULT_CONN: usize = 2000;
const DEFAULT_PORT_CNT: usize = 8;
const CONNECT_BATCH: usize = 64;
const EVENT_CAP: usize = 64;
const WAKE_STEP: usize = 100;
const SETTLE_MS: u64 = 15;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;
/// Channels of the idle-resident scene.
const IDLE_CHAN: usize = 10_000;
/// Capacity of one idle channel.
const IDLE_CAP: usize = 32;
/// Messages of the unbounded flood.
const FLOOD: u64 = 1_000_000;

#[derive(Clone, Copy)]
struct Snap {
  heap_live: u64,
  heap_peak: u64,
  rss: u64,
}

impl Snap {
  fn take() -> Self {
    Self {
      heap_live: alloc::live_byte_cnt(),
      heap_peak: alloc::peak_byte_cnt(),
      rss: rss::rss_byte().expect("resident set unavailable"),
    }
  }
}

struct Gate {
  target: usize,
  done: Cell<usize>,
  waker: RefCell<Option<Waker>>,
}

impl Gate {
  fn new(target: usize) -> Rc<Self> {
    Rc::new(Self {
      target,
      done: Cell::new(0),
      waker: RefCell::new(None),
    })
  }

  fn bump(&self) {
    let next = self.done.get() + 1;
    self.done.set(next);
    if next >= self.target
      && let Some(waker) = self.waker.borrow_mut().take()
    {
      waker.wake();
    }
  }

  async fn wait(&self) {
    poll_fn(|cx| {
      if self.done.get() >= self.target {
        return Poll::Ready(());
      }
      *self.waker.borrow_mut() = Some(cx.waker().clone());
      Poll::Pending
    })
    .await;
  }
}

#[inline]
fn fnv1a64(bytes: &[u8]) -> u64 {
  let mut hash = FNV_OFFSET;
  for &byte in bytes {
    hash ^= u64::from(byte);
    hash = hash.wrapping_mul(FNV_PRIME);
  }
  hash
}

fn fill_payload(idx: usize, phase: u8) -> [u8; ECHO_LEN] {
  let mut buf = [phase; ECHO_LEN];
  let idx_bytes = (idx as u64).to_le_bytes();
  buf[..8].copy_from_slice(&idx_bytes);
  buf[8] = phase;
  buf
}

fn parse_ports(raw: &str) -> Result<Vec<SocketAddr>, String> {
  raw
    .split(',')
    .filter(|item| !item.is_empty())
    .map(|item| {
      let port: u16 = item
        .trim()
        .parse()
        .map_err(|_| format!("invalid port: {item}"))?;
      Ok(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
    })
    .collect()
}

fn format_ports(addr_li: &[SocketAddr]) -> String {
  let mut out = String::new();
  for (idx, addr) in addr_li.iter().enumerate() {
    if idx != 0 {
      out.push(',');
    }
    out.push_str(&addr.port().to_string());
  }
  out
}

fn read_line_trimmed<R: BufRead>(reader: &mut R, label: &str) -> String {
  let mut line = String::new();
  let n = reader
    .read_line(&mut line)
    .unwrap_or_else(|err| panic!("failed reading {label}: {err}"));
  if n == 0 {
    panic!("unexpected EOF waiting for {label}");
  }
  line.trim().to_owned()
}

#[inline]
fn record_parity(parity: &Cell<u64>, frame: &[u8; ECHO_LEN]) {
  parity.set(parity.get() ^ fnv1a64(frame));
}

async fn tokio_warm(listener_li: &[TokioListener]) {
  let addr = listener_li[0].local_addr().expect("listener addr");
  let cli_task = tokio_spawn(TokioStream::connect(addr));
  let (mut srv_stream, _) = listener_li[0].accept().await.expect("warm accept");
  let mut cli_stream = cli_task.await.expect("warm join").expect("warm connect");
  let payload = fill_payload(0, 0);
  cli_stream.write_all(&payload).await.expect("warm write");
  let mut buf = [0u8; ECHO_LEN];
  srv_stream
    .read_exact(&mut buf)
    .await
    .expect("warm srv read");
  srv_stream.write_all(&buf).await.expect("warm srv write");
  cli_stream
    .read_exact(&mut buf)
    .await
    .expect("warm cli read");
  drop(cli_stream);
  drop(srv_stream);
}

async fn hio_warm(core: &NetCore, listener_li: &[HioListener]) {
  let addr = listener_li[0].local_addr().expect("listener addr");
  let conn_fut = HioStream::connect(core.clone(), addr);
  let acc_fut = listener_li[0].accept();
  let (cli_res, acc_res) = hio::join(conn_fut, acc_fut).await;
  let mut cli_stream = cli_res.expect("warm connect");
  let (mut srv_stream, _) = acc_res.expect("warm accept");
  let payload = fill_payload(0, 0);
  let (wres, _) = cli_stream.write(payload.to_vec()).await;
  wres.expect("warm cli write");
  let (got, rbuf) = hio_read_exact(&mut srv_stream)
    .await
    .expect("warm srv read");
  assert_eq!(got, ECHO_LEN, "short warm srv read");
  let (swres, _) = srv_stream.write(rbuf.to_vec()).await;
  swres.expect("warm srv write");
  let (cgot, _) = hio_read_exact(&mut cli_stream)
    .await
    .expect("warm cli read");
  assert_eq!(cgot, ECHO_LEN, "short warm cli read");
  drop(cli_stream);
  drop(srv_stream);
}

async fn hio_read_exact(stream: &mut HioStream) -> IoResult<(usize, [u8; ECHO_LEN])> {
  let mut got = 0usize;
  let mut out = [0u8; ECHO_LEN];
  while got < ECHO_LEN {
    let (res, chunk) = stream.read(vec![0u8; ECHO_LEN - got]).await;
    let n = res?;
    if n == 0 {
      return Ok((got, out));
    }
    out[got..got + n].copy_from_slice(&chunk[..n]);
    got += n;
  }
  Ok((got, out))
}

async fn hio_write_all(stream: &mut HioStream, data: &[u8]) -> IoResult<()> {
  let mut sent = 0usize;
  while sent < data.len() {
    let (res, _) = stream.write(data[sent..].to_vec()).await;
    let n = res?;
    if n == 0 {
      return Err(IoError::new(HioErrorKind::BrokenPipe));
    }
    sent += n;
  }
  Ok(())
}

async fn tokio_try_write_all(stream: &TokioStream, mut data: &[u8]) -> StdIoResult<()> {
  while !data.is_empty() {
    match stream.try_write(data) {
      Ok(0) => return Err(StdErrorKind::WriteZero.into()),
      Ok(n) => data = &data[n..],
      // Yield to the tokio task queue instead of busy-spinning on a full buffer.
      Err(err) if err.kind() == StdErrorKind::WouldBlock => tokio_yield().await,
      Err(err) => return Err(err),
    }
  }
  Ok(())
}

struct ServerReport<'a> {
  rt_name: &'a str,
  conn_cnt: usize,
  t0: Snap,
  t1: Snap,
  t2: Snap,
  t4: Snap,
  reclaimed_cnt: usize,
  page_cnt_t2: usize,
  parity: u64,
}

fn emit_server_result(rep: ServerReport<'_>) {
  let idle_heap = rep.t2.heap_live.saturating_sub(rep.t0.heap_live);
  let peak_heap = rep
    .t1
    .heap_peak
    .max(rep.t2.heap_peak)
    .saturating_sub(rep.t0.heap_live);
  let idle_rss = rep.t2.rss.saturating_sub(rep.t0.rss);
  let after_heap = rep.t4.heap_live.saturating_sub(rep.t0.heap_live);
  let per_conn_heap = idle_heap / rep.conn_cnt as u64;
  let per_conn_rss = idle_rss / rep.conn_cnt as u64;
  let reclaim_pct = NonZeroU64::new(idle_heap).map_or(100, |heap| {
    idle_heap.saturating_sub(after_heap).saturating_mul(100) / heap
  });
  println!(
    "RESULT rt={} conn={} t0_heap={} t1_heap={} t2_heap={} t4_heap={} \
     peak_heap={} t0_rss={} t2_rss={} t4_rss={} per_conn_heap={per_conn_heap} \
     per_conn_rss={per_conn_rss} reclaim_pct={reclaim_pct} reclaimed_pages={} \
     t2_pages={} parity={:#018x}",
    rep.rt_name,
    rep.conn_cnt,
    rep.t0.heap_live,
    rep.t1.heap_live,
    rep.t2.heap_live,
    rep.t4.heap_live,
    peak_heap,
    rep.t0.rss,
    rep.t2.rss,
    rep.t4.rss,
    rep.reclaimed_cnt,
    rep.page_cnt_t2,
    rep.parity
  );
  let _ = stdout().flush();
}

fn run_tokio_server(rt_name: &str, buffered: bool, conn_cnt: usize, port_cnt: usize) {
  let rt = Builder::new_current_thread()
    .enable_io()
    .build()
    .expect("tokio current_thread runtime");
  let local = LocalSet::new();
  rt.block_on(local.run_until(async move {
    let mut listener_li = Vec::with_capacity(port_cnt);
    let mut addr_li = Vec::with_capacity(port_cnt);
    for _ in 0..port_cnt {
      let listener = TokioListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("tokio bind");
      addr_li.push(listener.local_addr().expect("tokio local_addr"));
      listener_li.push(listener);
    }
    tokio_warm(&listener_li).await;
    tokio_yield().await;
    alloc::reset_peak();
    let t0 = Snap::take();
    println!("READY {}", format_ports(&addr_li));
    let _ = stdout().flush();

    let done1_gate = Gate::new(conn_cnt);
    let closed_gate = Gate::new(conn_cnt);
    let parity = Rc::new(Cell::new(0u64));

    let base = conn_cnt / port_cnt;
    let rem = conn_cnt % port_cnt;
    for (idx, listener) in listener_li.into_iter().enumerate() {
      let share = base + usize::from(idx < rem);
      let done1 = Rc::clone(&done1_gate);
      let closed = Rc::clone(&closed_gate);
      let parity = Rc::clone(&parity);
      tokio_spawn(async move {
        for _ in 0..share {
          let (mut stream, _) = listener.accept().await.expect("tokio accept");
          let done1 = Rc::clone(&done1);
          let closed = Rc::clone(&closed);
          let parity = Rc::clone(&parity);
          tokio_spawn(async move {
            let mut first = true;
            if buffered {
              let mut buf = vec![0u8; TOKIO_BUF_LEN];
              loop {
                let mut got = 0usize;
                while got < ECHO_LEN {
                  let n = stream.read(&mut buf[got..ECHO_LEN]).await.expect("read");
                  if n == 0 {
                    if got == 0 {
                      closed.bump();
                      return;
                    }
                    panic!("unexpected truncated tokio-buf read");
                  }
                  got += n;
                }
                let frame: [u8; ECHO_LEN] = buf[..ECHO_LEN].try_into().expect("slice");
                record_parity(&parity, &frame);
                stream.write_all(&frame).await.expect("write_all");
                if first {
                  first = false;
                  done1.bump();
                }
              }
            } else {
              loop {
                stream.readable().await.expect("readable");
                let mut frame = [0u8; ECHO_LEN];
                let mut got = 0usize;
                let mut eof = false;
                while got < ECHO_LEN {
                  match stream.try_read(&mut frame[got..]) {
                    Ok(0) => {
                      if got == 0 {
                        eof = true;
                        break;
                      }
                      panic!("unexpected truncated tokio-readable read");
                    }
                    Ok(n) => got += n,
                    Err(err) if err.kind() == StdErrorKind::WouldBlock => {
                      if got == 0 {
                        break;
                      }
                      stream.readable().await.expect("readable wait");
                    }
                    Err(err) => panic!("try_read error: {err}"),
                  }
                }
                if eof {
                  closed.bump();
                  return;
                }
                if got == 0 {
                  continue;
                }
                record_parity(&parity, &frame);
                tokio_try_write_all(&stream, &frame)
                  .await
                  .expect("try_write_all");
                if first {
                  first = false;
                  done1.bump();
                }
              }
            }
          });
        }
      });
    }

    done1_gate.wait().await;
    tokio_yield().await;
    let t1 = Snap::take();
    sleep(Duration::from_millis(SETTLE_MS));
    let t2 = Snap::take();
    println!("DONE_T2");
    let _ = stdout().flush();

    closed_gate.wait().await;
    tokio_yield().await;
    let t4 = Snap::take();
    emit_server_result(ServerReport {
      rt_name,
      conn_cnt,
      t0,
      t1,
      t2,
      t4,
      reclaimed_cnt: 0,
      page_cnt_t2: 0,
      parity: parity.get(),
    });
  }));
}

fn run_hio_readable_server(conn_cnt: usize, port_cnt: usize) {
  let rt = Runtime::new().expect("hio runtime");
  let core = NetCore::new(Rc::clone(rt.driver()));
  rt.block_on(async move {
    let mut listener_li = Vec::with_capacity(port_cnt);
    let mut addr_li = Vec::with_capacity(port_cnt);
    for _ in 0..port_cnt {
      let listener = HioListener::bind(core.clone(), (Ipv4Addr::LOCALHOST, 0)).expect("hio bind");
      addr_li.push(listener.local_addr().expect("hio local_addr"));
      listener_li.push(listener);
    }
    hio_warm(&core, &listener_li).await;
    yield_now().await;
    alloc::reset_peak();
    let t0 = Snap::take();
    println!("READY {}", format_ports(&addr_li));
    let _ = stdout().flush();

    let done1_gate = Gate::new(conn_cnt);
    let closed_gate = Gate::new(conn_cnt);
    let parity = Rc::new(Cell::new(0u64));

    let base = conn_cnt / port_cnt;
    let rem = conn_cnt % port_cnt;
    for (idx, listener) in listener_li.into_iter().enumerate() {
      let share = base + usize::from(idx < rem);
      let done1 = Rc::clone(&done1_gate);
      let closed = Rc::clone(&closed_gate);
      let parity = Rc::clone(&parity);
      spawn_local(async move {
        for _ in 0..share {
          let (mut stream, _) = listener.accept().await.expect("hio accept");
          let done1 = Rc::clone(&done1);
          let closed = Rc::clone(&closed);
          let parity = Rc::clone(&parity);
          spawn_local(async move {
            let mut first = true;
            loop {
              stream.readable().await.expect("hio readable");
              let (got, frame) = hio_read_exact(&mut stream).await.expect("hio read_exact");
              if got == 0 {
                closed.bump();
                return;
              }
              if got < ECHO_LEN {
                panic!("unexpected short read in hio-readable: {got}");
              }
              record_parity(&parity, &frame);
              hio_write_all(&mut stream, &frame).await.expect("hio write");
              if first {
                first = false;
                done1.bump();
              }
            }
          });
        }
      });
    }

    done1_gate.wait().await;
    yield_now().await;
    yield_now().await;
    let t1 = Snap::take();
    sleep(Duration::from_millis(SETTLE_MS));
    let t2 = Snap::take();
    println!("DONE_T2");
    let _ = stdout().flush();

    closed_gate.wait().await;
    yield_now().await;
    let t4 = Snap::take();
    emit_server_result(ServerReport {
      rt_name: "hio-readable",
      conn_cnt,
      t0,
      t1,
      t2,
      t4,
      reclaimed_cnt: 0,
      page_cnt_t2: 0,
      parity: parity.get(),
    });
  });
}

async fn try_send_all_idle(
  idle: &mut IdleTcpSet<()>,
  key: IdleKey,
  mut data: &[u8],
) -> IoResult<()> {
  while !data.is_empty() {
    match idle.try_send(key, data) {
      Ok(0) => return Err(IoError::new(HioErrorKind::BrokenPipe)),
      Ok(n) => data = &data[n..],
      // Yield to the executor instead of spinning on a full send buffer, so the
      // same core keeps polling the accept, rearm and timer tasks.
      Err(err) if err.kind() == HioErrorKind::WouldBlock => yield_now().await,
      Err(err) => return Err(err),
    }
  }
  Ok(())
}

struct PartialFrame {
  key: u64,
  buf: [u8; ECHO_LEN],
  len: u8,
}

fn partial_remaining(partial_li: &[PartialFrame], key: IdleKey) -> usize {
  let raw = key.to_u64();
  partial_li
    .iter()
    .find(|entry| entry.key == raw)
    .map_or(ECHO_LEN, |entry| ECHO_LEN - usize::from(entry.len))
}

fn store_partial(partial_li: &mut Vec<PartialFrame>, key: IdleKey, data: &[u8]) {
  let raw = key.to_u64();
  if let Some(entry) = partial_li.iter_mut().find(|entry| entry.key == raw) {
    let cur = entry.len as usize;
    entry.buf[cur..cur + data.len()].copy_from_slice(data);
    entry.len = (cur + data.len()) as u8;
    return;
  }
  let mut buf = [0u8; ECHO_LEN];
  buf[..data.len()].copy_from_slice(data);
  partial_li.push(PartialFrame {
    key: raw,
    buf,
    len: data.len() as u8,
  });
}

fn take_ready_partial(partial_li: &mut Vec<PartialFrame>, key: IdleKey) -> Option<[u8; ECHO_LEN]> {
  let raw = key.to_u64();
  let pos = partial_li
    .iter()
    .position(|entry| entry.key == raw && usize::from(entry.len) == ECHO_LEN)?;
  Some(partial_li.swap_remove(pos).buf)
}

fn run_hio_idle_server(conn_cnt: usize, port_cnt: usize) {
  let rt = Runtime::new().expect("hio runtime");
  let core = NetCore::new(Rc::clone(rt.driver()));
  rt.block_on(async move {
    let mut listener_li = Vec::with_capacity(port_cnt);
    let mut addr_li = Vec::with_capacity(port_cnt);
    for _ in 0..port_cnt {
      let listener = HioListener::bind(core.clone(), (Ipv4Addr::LOCALHOST, 0)).expect("hio bind");
      addr_li.push(listener.local_addr().expect("hio local_addr"));
      listener_li.push(listener);
    }
    hio_warm(&core, &listener_li).await;
    yield_now().await;
    alloc::reset_peak();
    let t0 = Snap::take();
    println!("READY {}", format_ports(&addr_li));
    let _ = stdout().flush();

    let idle_rc = Rc::new(RefCell::new(
      idle_set_on::<()>(core.clone()).expect("idle_set_on"),
    ));
    let done1_gate = Gate::new(conn_cnt);
    let parity = Rc::new(Cell::new(0u64));

    let base = conn_cnt / port_cnt;
    let rem = conn_cnt % port_cnt;
    let mut accept_li = Vec::with_capacity(port_cnt);
    for (idx, listener) in listener_li.into_iter().enumerate() {
      let share = base + usize::from(idx < rem);
      let idle_rc = Rc::clone(&idle_rc);
      let done1 = Rc::clone(&done1_gate);
      let parity = Rc::clone(&parity);
      accept_li.push(spawn_local(async move {
        let mut t1_li = Vec::with_capacity(share);
        for _ in 0..share {
          let (mut stream, _) = listener.accept().await.expect("hio accept");
          let idle_rc = Rc::clone(&idle_rc);
          let done1 = Rc::clone(&done1);
          let parity = Rc::clone(&parity);
          t1_li.push(spawn_local(async move {
            let (got, frame) = hio_read_exact(&mut stream).await.expect("hio idle t1 read");
            assert_eq!(got, ECHO_LEN, "short t1 read");
            record_parity(&parity, &frame);
            hio_write_all(&mut stream, &frame)
              .await
              .expect("hio idle t1 write");
            let _ = idle_rc
              .borrow_mut()
              .park(stream)
              .map_err(|(_, err)| err)
              .expect("park stream");
            done1.bump();
          }));
        }
        for handle in t1_li {
          handle.await.expect("t1 task join");
        }
      }));
    }

    done1_gate.wait().await;
    for handle in accept_li {
      handle.await.expect("accept task join");
    }
    yield_now().await;
    yield_now().await;

    let mut idle = match Rc::try_unwrap(idle_rc) {
      Ok(cell) => cell.into_inner(),
      Err(_) => panic!("dangling idle_rc reference"),
    };
    let t1 = Snap::take();
    let _ = idle.reclaim_idle();
    sleep(Duration::from_millis(SETTLE_MS));
    let page_cnt_t2 = idle.page_cnt();
    let t2 = Snap::take();
    println!("DONE_T2");
    let _ = stdout().flush();

    let mut closed_cnt = 0usize;
    let mut ev_li = [IdleEvent {
      key: IdleKey::from_u64(0),
      hup: false,
    }; EVENT_CAP];
    let mut scratch = [0u8; ECHO_LEN];
    let mut partial_li: Vec<PartialFrame> = Vec::new();
    let mut p = parity.get();

    while closed_cnt < conn_cnt {
      let ev_cnt = idle.wait_ready(&mut ev_li).await.expect("idle wait_ready");
      for ev in &ev_li[..ev_cnt] {
        let mut saw_close = false;
        let mut need_rearm = true;
        loop {
          let want = partial_remaining(&partial_li, ev.key);
          match idle.try_recv(ev.key, &mut scratch[..want]) {
            Ok(0) => {
              let _ = idle.close(ev.key);
              closed_cnt += 1;
              saw_close = true;
              need_rearm = false;
              break;
            }
            Ok(n) if n == ECHO_LEN && want == ECHO_LEN => {
              let frame: [u8; ECHO_LEN] = scratch;
              p ^= fnv1a64(&frame);
              try_send_all_idle(&mut idle, ev.key, &frame)
                .await
                .expect("idle try_send");
            }
            Ok(n) => {
              store_partial(&mut partial_li, ev.key, &scratch[..n]);
              if let Some(frame) = take_ready_partial(&mut partial_li, ev.key) {
                p ^= fnv1a64(&frame);
                try_send_all_idle(&mut idle, ev.key, &frame)
                  .await
                  .expect("idle try_send partial");
              }
            }
            Err(err) if err.kind() == HioErrorKind::WouldBlock => break,
            Err(_) => {
              let _ = idle.close(ev.key);
              closed_cnt += 1;
              saw_close = true;
              need_rearm = false;
              break;
            }
          }
        }
        if !saw_close && need_rearm {
          if ev.hup {
            // Peer closed after data: try one last rearm unless already empty.
            if idle.rearm(ev.key).is_err() {
              let _ = idle.close(ev.key);
              closed_cnt += 1;
            }
          } else {
            idle.rearm(ev.key).expect("idle rearm");
          }
        }
      }
    }

    // The watermark reclaims one step at a time, so drain the pages until the
    // empty live set lets the estimate decay to zero. A page still mapped here
    // means a slot was never closed, which the benchmark must surface.
    // One observation shrinks the estimate to at most three quarters, so a
    // fully free set reaches a zero target within `usize::BITS * 3` steps (the
    // exact bound for 64 bits is 155). A live slot pins its page forever, so
    // the bound turns that leak into the assertion below.
    let mut reclaimed_cnt = 0usize;
    for _ in 0..usize::BITS * 3 {
      if idle.page_cnt() == 0 {
        break;
      }
      reclaimed_cnt += idle.reclaim_idle();
    }
    assert_eq!(
      idle.page_cnt(),
      0,
      "idle pages still mapped after reclaim: conn_cnt={conn_cnt}"
    );
    drop(idle);
    let t4 = Snap::take();
    emit_server_result(ServerReport {
      rt_name: "hio-idle",
      conn_cnt,
      t0,
      t1,
      t2,
      t4,
      reclaimed_cnt,
      page_cnt_t2,
      parity: p,
    });
  });
}

fn run_client(ports_raw: &str, conn_cnt: usize) {
  let addr_li = parse_ports(ports_raw).expect("valid server ports");
  let rt = Builder::new_current_thread()
    .enable_io()
    .build()
    .expect("client tokio runtime");
  let local = LocalSet::new();
  rt.block_on(local.run_until(async move {
    let mut stream_li = Vec::with_capacity(conn_cnt);
    let mut parity = 0u64;
    let mut next_idx = 0usize;
    while next_idx < conn_cnt {
      let end = (next_idx + CONNECT_BATCH).min(conn_cnt);
      let mut handle_li = Vec::with_capacity(end - next_idx);
      for idx in next_idx..end {
        let addr = addr_li[idx % addr_li.len()];
        handle_li.push(tokio_spawn(async move {
          let mut stream = TokioStream::connect(addr).await.expect("client connect");
          let payload = fill_payload(idx, 1);
          stream.write_all(&payload).await.expect("client write t1");
          let mut reply = [0u8; ECHO_LEN];
          stream.read_exact(&mut reply).await.expect("client read t1");
          assert_eq!(reply, payload, "t1 echo mismatch on conn {idx}");
          (stream, fnv1a64(&payload))
        }));
      }
      for handle in handle_li {
        let (stream, h) = handle.await.expect("client batch join");
        parity ^= h;
        stream_li.push(stream);
      }
      next_idx = end;
    }

    println!("DONE_T1");
    let _ = stdout().flush();

    let mut stdin_reader = BufReader::new(stdin().lock());
    let cmd = read_line_trimmed(&mut stdin_reader, "GO_T3");
    assert_eq!(cmd, "GO_T3");

    let mut wake_li = Vec::new();
    for (idx, stream) in stream_li.iter_mut().enumerate() {
      if idx % WAKE_STEP == 0 {
        wake_li.push((idx, stream));
      }
    }
    for (idx, stream) in wake_li {
      let payload = fill_payload(idx, 3);
      stream.write_all(&payload).await.expect("client write t3");
      let mut reply = [0u8; ECHO_LEN];
      stream.read_exact(&mut reply).await.expect("client read t3");
      assert_eq!(reply, payload, "t3 echo mismatch on conn {idx}");
      parity ^= fnv1a64(&payload);
    }

    drop(stream_li);
    println!("DONE_T4 parity={parity:#018x}");
    let _ = stdout().flush();
  }));
}

#[derive(Default)]
struct BenchRow {
  rt: String,
  conn: usize,
  idle_heap_kb: f64,
  peak_heap_kb: f64,
  idle_rss_kb: f64,
  per_conn_heap_b: u64,
  per_conn_rss_b: u64,
  reclaim_pct: u64,
  parity: String,
}

fn kv_u64(line: &str, key: &str) -> u64 {
  let prefix = format!("{key}=");
  line
    .split_whitespace()
    .find_map(|tok| tok.strip_prefix(&prefix))
    .and_then(|val| val.parse::<u64>().ok())
    .unwrap_or_else(|| panic!("missing {key} in {line}"))
}

fn kv_str(line: &str, key: &str) -> String {
  let prefix = format!("{key}=");
  line
    .split_whitespace()
    .find_map(|tok| tok.strip_prefix(&prefix))
    .unwrap_or_else(|| panic!("missing {key} in {line}"))
    .to_owned()
}

/// Owns both bench children so no exit path can leave one running.
struct Pair {
  srv: Child,
  cli: Option<Child>,
}

impl Pair {
  /// Terminates and reaps whichever children are still alive.
  fn reap(&mut self) {
    reap_child(&mut self.srv);
    if let Some(cli) = self.cli.as_mut() {
      reap_child(cli);
    }
  }

  /// Borrows the client, which exists only once it has been spawned.
  fn cli(&mut self) -> &mut Child {
    self.cli.as_mut().expect("client spawned")
  }
}

impl Drop for Pair {
  fn drop(&mut self) {
    self.reap();
  }
}

/// Kills and reaps a child that is still alive; an exited child only needs reaping.
fn reap_child(child: &mut Child) {
  match child.try_wait() {
    // `try_wait` already reaped the zombie and cached its status.
    Ok(Some(_)) => {}
    Ok(None) => {
      if let Err(err) = child.kill() {
        eprintln!("failed killing bench child: {err}");
      }
      if let Err(err) = child.wait() {
        eprintln!("failed reaping bench child: {err}");
      }
    }
    Err(err) => eprintln!("failed polling bench child: {err}"),
  }
}

#[expect(
  clippy::disallowed_methods,
  reason = "orchestrator spawns isolated server and client subprocesses"
)]
fn spawn_child(
  exe: &Path,
  arg_li: &[&str],
  env_li: &[(&str, &str)],
  stdin: Stdio,
  stdout: Stdio,
) -> Child {
  Command::new(exe)
    .args(arg_li)
    .envs(env_li.iter().copied())
    .stdin(stdin)
    .stdout(stdout)
    .spawn()
    .unwrap_or_else(|err| panic!("spawn {arg_li:?}: {err}"))
}

fn run_pair(exe: &Path, rt_name: &str, conn_cnt: usize, port_cnt: usize) -> BenchRow {
  let conn_raw = conn_cnt.to_string();
  let srv = spawn_child(
    exe,
    &[
      "--role",
      "server",
      "--rt",
      rt_name,
      "--conn",
      &conn_raw,
      "--port-cnt",
      &port_cnt.to_string(),
    ],
    &[],
    Stdio::inherit(),
    Stdio::piped(),
  );
  // Take ownership before the handshake so an early server exit is still reaped.
  let mut pair = Pair { srv, cli: None };
  let mut srv_out = BufReader::new(pair.srv.stdout.take().expect("server stdout"));
  let ready_line = read_line_trimmed(&mut srv_out, "server READY");
  let ports = ready_line
    .strip_prefix("READY ")
    .expect("READY prefix")
    .trim();

  pair.cli = Some(spawn_child(
    exe,
    &["--role", "client", "--ports", ports, "--conn", &conn_raw],
    &[],
    Stdio::piped(),
    Stdio::piped(),
  ));
  let mut cli_in = pair.cli().stdin.take().expect("client stdin");
  let mut cli_out = BufReader::new(pair.cli().stdout.take().expect("client stdout"));

  let cli_t1 = read_line_trimmed(&mut cli_out, "client DONE_T1");
  assert_eq!(cli_t1, "DONE_T1");
  let srv_t2 = read_line_trimmed(&mut srv_out, "server DONE_T2");
  assert_eq!(srv_t2, "DONE_T2");

  writeln!(cli_in, "GO_T3").expect("send GO_T3");
  let _ = cli_in.flush();

  let cli_t4 = read_line_trimmed(&mut cli_out, "client DONE_T4");
  let cli_parity = kv_str(&cli_t4, "parity");
  let srv_res = read_line_trimmed(&mut srv_out, "server RESULT");
  let srv_parity = kv_str(&srv_res, "parity");
  assert_eq!(
    cli_parity, srv_parity,
    "parity mismatch for {rt_name}: cli={cli_parity} srv={srv_parity}"
  );

  assert!(pair.cli().wait().expect("client wait").success());
  assert!(pair.srv.wait().expect("server wait").success());

  let t0_heap = kv_u64(&srv_res, "t0_heap");
  let t2_heap = kv_u64(&srv_res, "t2_heap");
  let peak_heap = kv_u64(&srv_res, "peak_heap");
  let t0_rss = kv_u64(&srv_res, "t0_rss");
  let t2_rss = kv_u64(&srv_res, "t2_rss");
  BenchRow {
    rt: String::from(rt_name),
    conn: conn_cnt,
    idle_heap_kb: t2_heap.saturating_sub(t0_heap) as f64 / 1024.0,
    peak_heap_kb: peak_heap as f64 / 1024.0,
    idle_rss_kb: t2_rss.saturating_sub(t0_rss) as f64 / 1024.0,
    per_conn_heap_b: kv_u64(&srv_res, "per_conn_heap"),
    per_conn_rss_b: kv_u64(&srv_res, "per_conn_rss"),
    reclaim_pct: kv_u64(&srv_res, "reclaim_pct"),
    parity: srv_parity,
  }
}

/// Per-channel resident bytes of `IDLE_CHAN` idle bounded MPMC pairs.
fn idle_chan_resident<H, F: Fn() -> H>(build: F) -> Option<u64> {
  let before = rss::rss_byte()?;
  let mut held = Vec::with_capacity(IDLE_CHAN);
  for _ in 0..IDLE_CHAN {
    held.push(build());
  }
  let after = rss::rss_byte()?;
  black_box(&held);
  drop(held);
  Some(after.saturating_sub(before) / IDLE_CHAN as u64)
}

/// Per-channel resident bytes of the `hio` idle MPMC channel.
fn idle_chan_hio() -> Option<u64> {
  idle_chan_resident(|| {
    let pair = bounded_block::<u64>(IDLE_CAP);
    let endpoint = size_of_val(&pair.0) + size_of_val(&pair.1);
    black_box(endpoint);
    pair
  })
}

/// Per-channel resident bytes of the `crossfire` idle MPMC channel.
fn idle_chan_cf() -> Option<u64> {
  idle_chan_resident(|| {
    let pair = bounded_blocking::<u64>(IDLE_CAP);
    let endpoint = size_of_val(&pair.0) + size_of_val(&pair.1);
    black_box(endpoint);
    pair
  })
}

/// Pushes one million messages into an unbounded channel, then reports the
/// resident share reclaimed one second after dropping it.
fn flood_reclaim() -> Option<u64> {
  let before = rss::rss_byte()?;
  let (tx, rx) = unbounded_block::<u64>();
  for idx in 0..FLOOD {
    tx.send(idx).expect("flood send");
  }
  let peak = rss::rss_byte()?;
  drop(tx);
  drop(rx);
  sleep(Duration::from_secs(1));
  let after = rss::rss_byte()?;
  let span = peak.saturating_sub(before);
  Some(
    peak
      .saturating_sub(after)
      .saturating_mul(100)
      .checked_div(span)
      .expect("the flood must grow the resident set"),
  )
}

/// Runs one `chan-resident` child and returns its single measured value.
#[expect(
  clippy::disallowed_methods,
  reason = "the orchestrator spawns an isolated child per channel memory arm"
)]
fn run_chan_child(exe: &Path, target: &str) -> u64 {
  let out = Command::new(exe)
    .args(["--role", "chan-resident-child", "--target", target])
    .output()
    .expect("spawn chan-resident child");
  assert!(
    out.status.success(),
    "chan-resident child failed for {target}"
  );
  let text = String::from_utf8_lossy(&out.stdout);
  let line = text
    .lines()
    .find(|line| line.starts_with("RESULT "))
    .expect("chan-resident child result");
  line["RESULT ".len()..]
    .trim()
    .parse()
    .expect("chan-resident child value")
}

/// Runs the channel resident-memory arms, each in a fresh child process.
fn run_chan_resident(exe: &Path) {
  println!("| runtime | scene | value | unit |");
  println!("| --- | --- | ---: | --- |");
  for (target, rt_name) in [("hio", "hio+chan"), ("cf", "crossfire")] {
    let value = run_chan_child(exe, target);
    println!("| {rt_name} | idle_mpmc_10k | {value} | bytes/channel |");
  }
  let reclaim = run_chan_child(exe, "flood");
  println!("| hio+chan | flood_reclaim | {reclaim} | % |");
}

/// Runs one channel measurement in this fresh process and prints its value.
fn run_chan_resident_child(target: &str) {
  let value = match target {
    "hio" => idle_chan_hio(),
    "cf" => idle_chan_cf(),
    "flood" => flood_reclaim(),
    other => panic!("unknown --target: {other}"),
  };
  println!("RESULT {}", value.expect("channel resident measurement"));
}

fn main() {
  let mut role = String::from("all");
  let mut rt_li = vec![
    String::from("tokio-buf"),
    String::from("tokio-readable"),
    String::from("hio-readable"),
    String::from("hio-idle"),
  ];
  let mut ports_raw = String::new();
  let mut target = String::new();
  let mut conn_cnt = DEFAULT_CONN;
  let mut port_cnt = DEFAULT_PORT_CNT;

  let mut arg_li = env::args().skip(1);
  while let Some(arg) = arg_li.next() {
    match arg.as_str() {
      "--role" => role = arg_li.next().expect("--role value"),
      "--rt" => {
        let raw = arg_li.next().expect("--rt value");
        rt_li = raw
          .split(',')
          .filter(|item| !item.is_empty())
          .map(String::from)
          .collect();
      }
      "--ports" => ports_raw = arg_li.next().expect("--ports value"),
      "--conn" => {
        conn_cnt = arg_li
          .next()
          .expect("--conn value")
          .parse()
          .expect("positive integer --conn");
      }
      "--port-cnt" => {
        port_cnt = arg_li
          .next()
          .expect("--port-cnt value")
          .parse()
          .expect("positive integer --port-cnt");
      }
      "--target" => target = arg_li.next().expect("--target value"),
      other => panic!("unexpected argument: {other}"),
    }
  }

  if conn_cnt == 0 || port_cnt == 0 {
    panic!("--conn and --port-cnt must be positive");
  }
  rss::raise_nofile(conn_cnt);
  match role.as_str() {
    "server" => {
      let rt_name = rt_li.first().expect("server --rt");
      match rt_name.as_str() {
        "tokio-buf" => run_tokio_server("tokio-buf", true, conn_cnt, port_cnt),
        "tokio-readable" => run_tokio_server("tokio-readable", false, conn_cnt, port_cnt),
        "hio-readable" => run_hio_readable_server(conn_cnt, port_cnt),
        "hio-idle" => run_hio_idle_server(conn_cnt, port_cnt),
        other => panic!("unknown runtime: {other}"),
      }
    }
    "client" => run_client(&ports_raw, conn_cnt),
    "chan-resident" => {
      let exe = env::current_exe().expect("current_exe");
      run_chan_resident(&exe);
    }
    "chan-resident-child" => {
      assert!(!target.is_empty(), "chan-resident-child requires --target");
      run_chan_resident_child(&target);
    }
    "all" => {
      assert!(!rt_li.is_empty(), "--rt must specify at least one runtime");
      let exe = env::current_exe().expect("current_exe");
      let mut row_li = Vec::with_capacity(rt_li.len());
      for rt_name in &rt_li {
        row_li.push(run_pair(&exe, rt_name, conn_cnt, port_cnt));
      }
      let baseline_parity = &row_li[0].parity;
      for row in &row_li {
        assert_eq!(
          &row.parity, baseline_parity,
          "cross-runtime parity mismatch"
        );
      }
      println!(
        "| runtime | conn | idle_heap (KiB) | peak_heap (KiB) | per_conn_heap (B) | idle_rss (KiB) | per_conn_rss (B) | t4_reclaim (%) |"
      );
      println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
      for row in &row_li {
        println!(
          "| {} | {} | {:.1} | {:.1} | {} | {:.1} | {} | {} |",
          row.rt,
          row.conn,
          row.idle_heap_kb,
          row.peak_heap_kb,
          row.per_conn_heap_b,
          row.idle_rss_kb,
          row.per_conn_rss_b,
          row.reclaim_pct
        );
      }
    }
    other => panic!("unknown --role: {other}"),
  }
}

#[cfg(test)]
#[path = "../tests/unit/reap.rs"]
mod tests;

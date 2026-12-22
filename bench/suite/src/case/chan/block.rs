//! Blocking channel gradient scenes across thread topologies.
//!
//! [`ChanLib`] abstracts one producer-consumer flavour: the capacity is part
//! of the implementation type because several libraries switch the endpoint
//! type between the unbounded and the bounded flavour. `hio_chan` plugs in
//! through the same trait, exactly like `crossfire`, `crossbeam`, `kanal`,
//! `flume` and the standard library do here.

use std::{
  hint::black_box,
  marker::PhantomData,
  sync::mpsc::{self, Receiver, Sender, SyncSender},
};

#[cfg(feature = "bench-chan")]
use crossfire::{MRx, MTx, Rx, Tx, mpmc as cf_mpmc, mpsc as cf_mpsc, spsc as cf_spsc};
#[cfg(feature = "bench-hiochan")]
use hio_chan::{
  MRx as QMRx, MTx as QMTx, Rx as QRx, Tx as QTx, mpmc as qmpmc, mpsc as qmpsc, spsc as qspsc,
};

use super::pool::{JobJoin, spawn};
#[cfg(feature = "bench-hiochan")]
use crate::lib_meta::META_HIO_CHAN_BLOCK;
#[cfg(feature = "bench-chan")]
use crate::lib_meta::{META_CROSSBEAM, META_CROSSFIRE_BLOCK, META_FLUME_BLOCK, META_KANAL_BLOCK};
use crate::{
  Registry, RowMeta,
  base::{SyncCase, Work},
  lib_meta::META_STD_CHAN,
};

/// Capacity stamp meaning an unbounded channel.
const UNBOUNDED: usize = 0;
/// Capacity of the bounded gradient, mirroring the crossfire suite.
const BOUND: usize = 100;
/// Bit offset of the worker index inside a stamped payload.
const SEQ_SHIFT: u32 = 32;

/// Stamps one producer sequence number as `worker << SEQ_SHIFT | seq`.
#[inline]
pub(crate) fn stamp(worker: usize, seq: u64) -> u64 {
  (worker as u64) << SEQ_SHIFT | seq
}

/// Marker error meaning the queue drained while every producer is gone.
#[derive(Debug)]
pub(crate) struct RecvClosed;

/// Emits the shared `send`/`recv` bodies of one blocking flavour.
macro_rules! chan_ops {
  () => {
    #[inline]
    fn send<T: Send + 'static>(tx: &Self::Tx<T>, item: T) {
      tx.send(item).unwrap();
    }
    #[inline]
    fn recv<T: Send + 'static>(rx: &Self::Rx<T>) -> Result<T, RecvClosed> {
      rx.recv().map_err(|_| RecvClosed)
    }
  };
}

/// Emits the shared consumer-clone body of one multi-consumer flavour.
macro_rules! mpmc_clone {
  () => {
    #[inline]
    fn rx_clone<T: Send + 'static>(rx: &Self::Rx<T>) -> Self::Rx<T> {
      rx.clone()
    }
  };
}

/// Blocking producer-consumer flavour abstraction shared by every scene.
trait ChanLib {
  /// Implementation name stamped into the result row.
  const NAME: &'static str;
  /// Conditions of this flavour, stamped before each registered case.
  const META: RowMeta;
  /// Queue capacity this flavour builds, zero meaning unbounded.
  const BOUND: usize;
  /// Producer half, cloneable across threads when the topology demands it.
  type Tx<T: Send + 'static>;
  /// Consumer half.
  type Rx<T: Send + 'static>;

  /// Builds one pair of this flavour at its own capacity.
  #[expect(
    clippy::type_complexity,
    reason = "the sender/receiver pair is the channel endpoint contract"
  )]
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>);
  /// Enqueues one item, blocking when the bound is reached.
  fn send<T: Send + 'static>(tx: &Self::Tx<T>, item: T);
  /// Dequeues one item, blocking until it arrives or the channel closes.
  fn recv<T: Send + 'static>(rx: &Self::Rx<T>) -> Result<T, RecvClosed>;
}

/// Blocking flavour whose consumer half clones across consumer threads.
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
trait MpmcLib: ChanLib {
  /// Clones the consumer half for one more draining thread.
  fn rx_clone<T: Send + 'static>(rx: &Self::Rx<T>) -> Self::Rx<T>;
}

/// Scene id of the single-slot spsc row.
const SCENE_SPSC_ONE: &str = "chan/spsc_one";
/// Scene id of the bounded spsc row.
const SCENE_SPSC_BOUND: &str = "chan/spsc_b100";
/// Scene id of the unbounded spsc row.
const SCENE_SPSC_UNBOUNDED: &str = "chan/spsc_unbounded";
/// Scene ids of the bounded mpsc gradient, indexed by [`prod_idx`].
const SCENE_MPSC_BOUND: [&str; 5] = [
  "chan/mpsc1_b100",
  "chan/mpsc2_b100",
  "chan/mpsc4_b100",
  "chan/mpsc8_b100",
  "chan/mpsc16_b100",
];
/// Scene ids of the unbounded mpsc gradient, indexed by [`prod_idx`].
const SCENE_MPSC_UNBOUNDED: [&str; 5] = [
  "chan/mpsc1_unbounded",
  "chan/mpsc2_unbounded",
  "chan/mpsc4_unbounded",
  "chan/mpsc8_unbounded",
  "chan/mpsc16_unbounded",
];
/// Scene ids of the bounded mpmc gradient, indexed by [`fan_idx`].
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
const SCENE_MPMC_BOUND: [&str; 4] = [
  "chan/mpmc2_b100",
  "chan/mpmc4_b100",
  "chan/mpmc8_b100",
  "chan/mpmc16_b100",
];
/// Scene ids of the unbounded mpmc gradient, indexed by [`fan_idx`].
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
const SCENE_MPMC_UNBOUNDED: [&str; 4] = [
  "chan/mpmc2_unbounded",
  "chan/mpmc4_unbounded",
  "chan/mpmc8_unbounded",
  "chan/mpmc16_unbounded",
];

/// Index of a producer count inside the gradient table.
const fn prod_idx(prod: usize) -> usize {
  match prod {
    1 => 0,
    2 => 1,
    4 => 2,
    8 => 3,
    _ => 4,
  }
}

/// Index of a fan-out count inside the mpmc table.
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
const fn fan_idx(fan: usize) -> usize {
  match fan {
    2 => 0,
    4 => 1,
    8 => 2,
    _ => 3,
  }
}

/// Scene id of one spsc capacity point.
const fn spsc_scene(bound: usize) -> &'static str {
  match bound {
    UNBOUNDED => SCENE_SPSC_UNBOUNDED,
    1 => SCENE_SPSC_ONE,
    _ => SCENE_SPSC_BOUND,
  }
}

/// `std::sync::mpsc` unbounded flavour.
struct StdU;

impl ChanLib for StdU {
  const META: RowMeta = META_STD_CHAN;
  const NAME: &'static str = "std";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = Sender<T>;
  type Rx<T: Send + 'static> = Receiver<T>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    mpsc::channel()
  }
  #[inline]
  fn send<T: Send + 'static>(tx: &Self::Tx<T>, item: T) {
    // The consumer drains every item, so the channel cannot close early.
    tx.send(item).unwrap();
  }
  #[inline]
  fn recv<T: Send + 'static>(rx: &Self::Rx<T>) -> Result<T, RecvClosed> {
    rx.recv().map_err(|_| RecvClosed)
  }
}

/// `std::sync::mpsc` bounded rendezvous flavour.
struct StdB<const CAP: usize>;

impl<const CAP: usize> ChanLib for StdB<CAP> {
  const META: RowMeta = META_STD_CHAN;
  const NAME: &'static str = "std";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = SyncSender<T>;
  type Rx<T: Send + 'static> = Receiver<T>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    mpsc::sync_channel(CAP)
  }
  chan_ops!();
}

/// `crossbeam-channel` flavour at capacity `CAP`, zero meaning unbounded.
#[cfg(feature = "bench-chan")]
struct CrossbeamB<const CAP: usize>;

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> ChanLib for CrossbeamB<CAP> {
  const META: RowMeta = META_CROSSBEAM;
  const NAME: &'static str = "crossbeam";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = crossbeam_channel::Sender<T>;
  type Rx<T: Send + 'static> = crossbeam_channel::Receiver<T>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    if CAP == UNBOUNDED {
      crossbeam_channel::unbounded()
    } else {
      crossbeam_channel::bounded(CAP)
    }
  }
  chan_ops!();
}

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> MpmcLib for CrossbeamB<CAP> {
  mpmc_clone!();
}

/// `flume` flavour at capacity `CAP`, zero meaning unbounded.
#[cfg(feature = "bench-chan")]
struct FlumeB<const CAP: usize>;

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> ChanLib for FlumeB<CAP> {
  const META: RowMeta = META_FLUME_BLOCK;
  const NAME: &'static str = "flume";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = flume::Sender<T>;
  type Rx<T: Send + 'static> = flume::Receiver<T>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    if CAP == UNBOUNDED {
      flume::unbounded()
    } else {
      flume::bounded(CAP)
    }
  }
  chan_ops!();
}

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> MpmcLib for FlumeB<CAP> {
  mpmc_clone!();
}

/// `kanal` flavour at capacity `CAP`, zero meaning unbounded.
#[cfg(feature = "bench-chan")]
struct KanalB<const CAP: usize>;

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> ChanLib for KanalB<CAP> {
  const META: RowMeta = META_KANAL_BLOCK;
  const NAME: &'static str = "kanal";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = kanal::Sender<T>;
  type Rx<T: Send + 'static> = kanal::Receiver<T>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    if CAP == UNBOUNDED {
      kanal::unbounded()
    } else {
      kanal::bounded(CAP)
    }
  }
  chan_ops!();
}

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> MpmcLib for KanalB<CAP> {
  mpmc_clone!();
}

/// `crossfire` dedicated spsc unbounded flavour.
#[cfg(feature = "bench-chan")]
struct CfSpscU;

#[cfg(feature = "bench-chan")]
impl ChanLib for CfSpscU {
  const META: RowMeta = META_CROSSFIRE_BLOCK;
  const NAME: &'static str = "crossfire";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = Tx<cf_spsc::List<T>>;
  type Rx<T: Send + 'static> = Rx<cf_spsc::List<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    cf_spsc::unbounded_blocking()
  }
  chan_ops!();
}

/// `crossfire` dedicated spsc bounded flavour.
#[cfg(feature = "bench-chan")]
struct CfSpscB<const CAP: usize>;

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> ChanLib for CfSpscB<CAP> {
  const META: RowMeta = META_CROSSFIRE_BLOCK;
  const NAME: &'static str = "crossfire";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = Tx<cf_spsc::Array<T>>;
  type Rx<T: Send + 'static> = Rx<cf_spsc::Array<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    cf_spsc::bounded_blocking(CAP)
  }
  chan_ops!();
}

/// `crossfire` mpsc unbounded flavour.
#[cfg(feature = "bench-chan")]
struct CfMpscU;

#[cfg(feature = "bench-chan")]
impl ChanLib for CfMpscU {
  const META: RowMeta = META_CROSSFIRE_BLOCK;
  const NAME: &'static str = "crossfire";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = MTx<cf_mpsc::List<T>>;
  type Rx<T: Send + 'static> = Rx<cf_mpsc::List<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    cf_mpsc::unbounded_blocking()
  }
  chan_ops!();
}

/// `crossfire` mpsc bounded flavour.
#[cfg(feature = "bench-chan")]
struct CfMpscB<const CAP: usize>;

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> ChanLib for CfMpscB<CAP> {
  const META: RowMeta = META_CROSSFIRE_BLOCK;
  const NAME: &'static str = "crossfire";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = MTx<cf_mpsc::Array<T>>;
  type Rx<T: Send + 'static> = Rx<cf_mpsc::Array<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    cf_mpsc::bounded_blocking(CAP)
  }
  chan_ops!();
}

/// `crossfire` mpmc unbounded flavour.
#[cfg(feature = "bench-chan")]
struct CfMpmcU;

#[cfg(feature = "bench-chan")]
impl ChanLib for CfMpmcU {
  const META: RowMeta = META_CROSSFIRE_BLOCK;
  const NAME: &'static str = "crossfire";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = MTx<cf_mpmc::List<T>>;
  type Rx<T: Send + 'static> = MRx<cf_mpmc::List<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    cf_mpmc::unbounded_blocking()
  }
  chan_ops!();
}

#[cfg(feature = "bench-chan")]
impl MpmcLib for CfMpmcU {
  mpmc_clone!();
}

/// `crossfire` mpmc bounded flavour.
#[cfg(feature = "bench-chan")]
struct CfMpmcB<const CAP: usize>;

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> ChanLib for CfMpmcB<CAP> {
  const META: RowMeta = META_CROSSFIRE_BLOCK;
  const NAME: &'static str = "crossfire";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = MTx<cf_mpmc::Array<T>>;
  type Rx<T: Send + 'static> = MRx<cf_mpmc::Array<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    cf_mpmc::bounded_blocking(CAP)
  }
  chan_ops!();
}

#[cfg(feature = "bench-chan")]
impl<const CAP: usize> MpmcLib for CfMpmcB<CAP> {
  mpmc_clone!();
}

/// `hio_chan` spsc unbounded segmented flavour.
#[cfg(feature = "bench-hiochan")]
struct HioSpscU;

#[cfg(feature = "bench-hiochan")]
impl ChanLib for HioSpscU {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = QTx<qspsc::Seg<T>>;
  type Rx<T: Send + 'static> = QRx<qspsc::Seg<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qspsc::unbounded_block()
  }
  chan_ops!();
}

/// `hio_chan` spsc bounded ring flavour.
#[cfg(feature = "bench-hiochan")]
struct HioSpscB<const CAP: usize>;

#[cfg(feature = "bench-hiochan")]
impl<const CAP: usize> ChanLib for HioSpscB<CAP> {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = QTx<qspsc::Ring<T>>;
  type Rx<T: Send + 'static> = QRx<qspsc::Ring<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qspsc::bounded_block(CAP)
  }
  chan_ops!();
}

/// `hio_chan` dedicated one-slot handoff flavour.
#[cfg(feature = "bench-hiochan")]
struct HioSpscOne;

#[cfg(feature = "bench-hiochan")]
impl ChanLib for HioSpscOne {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = 1;
  type Tx<T: Send + 'static> = QTx<qspsc::One<T>>;
  type Rx<T: Send + 'static> = QRx<qspsc::One<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qspsc::one_block()
  }
  chan_ops!();
}

/// `hio_chan` mpsc unbounded segmented flavour.
#[cfg(feature = "bench-hiochan")]
struct HioMpscU;

#[cfg(feature = "bench-hiochan")]
impl ChanLib for HioMpscU {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = QMTx<qmpsc::Seg<T>>;
  type Rx<T: Send + 'static> = QRx<qmpsc::Seg<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qmpsc::unbounded_block()
  }
  chan_ops!();
}

/// `hio_chan` mpsc bounded ring flavour.
#[cfg(feature = "bench-hiochan")]
struct HioMpscB<const CAP: usize>;

#[cfg(feature = "bench-hiochan")]
impl<const CAP: usize> ChanLib for HioMpscB<CAP> {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = QMTx<qmpsc::Ring<T>>;
  type Rx<T: Send + 'static> = QRx<qmpsc::Ring<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qmpsc::bounded_block(CAP)
  }
  chan_ops!();
}

/// `hio_chan` mpmc unbounded segmented flavour.
#[cfg(feature = "bench-hiochan")]
struct HioMpmcU;

#[cfg(feature = "bench-hiochan")]
impl ChanLib for HioMpmcU {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = UNBOUNDED;
  type Tx<T: Send + 'static> = QMTx<qmpmc::Seg<T>>;
  type Rx<T: Send + 'static> = QMRx<qmpmc::Seg<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qmpmc::unbounded_block()
  }
  chan_ops!();
}

#[cfg(feature = "bench-hiochan")]
impl MpmcLib for HioMpmcU {
  mpmc_clone!();
}

/// `hio_chan` mpmc bounded ring flavour.
#[cfg(feature = "bench-hiochan")]
struct HioMpmcB<const CAP: usize>;

#[cfg(feature = "bench-hiochan")]
impl<const CAP: usize> ChanLib for HioMpmcB<CAP> {
  const META: RowMeta = META_HIO_CHAN_BLOCK;
  const NAME: &'static str = "hio-chan";
  const BOUND: usize = CAP;
  type Tx<T: Send + 'static> = QMTx<qmpmc::Ring<T>>;
  type Rx<T: Send + 'static> = QMRx<qmpmc::Ring<T>>;
  fn pair<T: Send + 'static>() -> (Self::Tx<T>, Self::Rx<T>) {
    qmpmc::bounded_block(CAP)
  }
  chan_ops!();
}

#[cfg(feature = "bench-hiochan")]
impl<const CAP: usize> MpmcLib for HioMpmcB<CAP> {
  mpmc_clone!();
}

/// Sum of the stamped payloads `producer << SEQ_SHIFT | seq` of one batch.
pub(crate) fn stamped_sum(producer_cnt: usize, share: u64) -> u64 {
  let seq_sum = share.wrapping_mul(share.saturating_sub(1)) / 2;
  (0..producer_cnt as u64)
    .map(|w| share.wrapping_mul(w << SEQ_SHIFT).wrapping_add(seq_sum))
    .fold(0, u64::wrapping_add)
}

/// Single producer, single consumer gradient.
struct SpscCase<C: ChanLib> {
  _marker: PhantomData<C>,
}

impl<C: ChanLib> SyncCase for SpscCase<C>
where
  C::Tx<u64>: Send + 'static,
{
  const NAME: &'static str = C::NAME;
  fn run(&mut self, iter: u64) -> u64 {
    let (tx, rx) = C::pair::<u64>();
    let producer = spawn(move || {
      for i in 0..iter {
        C::send(&tx, i);
      }
    });
    let mut checksum = 0_u64;
    for _ in 0..iter {
      checksum = checksum.wrapping_add(C::recv(&rx).unwrap());
    }
    producer.recv();
    // The single producer stamps plain sequence numbers, so the batch sum must
    // match the closed form every implementation shares.
    assert_eq!(checksum, stamped_sum(1, iter), "spsc checksum drift");
    black_box(checksum);
    iter
  }
}

/// Multi producer, single consumer gradient over cloneable producer halves.
struct MpscCase<C: ChanLib, const PROD: usize> {
  _marker: PhantomData<C>,
}

impl<C: ChanLib, const PROD: usize> SyncCase for MpscCase<C, PROD>
where
  C::Tx<u64>: Send + Clone + 'static,
{
  const NAME: &'static str = C::NAME;
  fn run(&mut self, iter: u64) -> u64 {
    let (tx, rx) = C::pair::<u64>();
    // A batch always moves at least one message per producer, so a tiny
    // calibration step cannot silently report zero throughput.
    let share = (iter / PROD as u64).max(1);
    let producer_li: Vec<JobJoin<()>> = (0..PROD)
      .map(|worker| {
        let tx = tx.clone();
        spawn(move || {
          for i in 0..share {
            C::send(&tx, stamp(worker, i));
          }
        })
      })
      .collect();
    let total = share * PROD as u64;
    let mut checksum = 0_u64;
    for _ in 0..total {
      checksum = checksum.wrapping_add(C::recv(&rx).unwrap());
    }
    for producer in producer_li {
      producer.recv();
    }
    assert_eq!(checksum, stamped_sum(PROD, share), "mpsc checksum drift");
    black_box(checksum);
    total
  }
}

/// Multi producer, multi consumer gradient with per-consumer drain loops.
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
struct MpmcCase<C: MpmcLib, const PROD: usize, const CONS: usize> {
  _marker: PhantomData<C>,
}

#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
impl<C: MpmcLib, const PROD: usize, const CONS: usize> SyncCase for MpmcCase<C, PROD, CONS>
where
  C::Tx<u64>: Send + Clone + 'static,
  C::Rx<u64>: Send + 'static,
{
  const NAME: &'static str = C::NAME;
  fn run(&mut self, iter: u64) -> u64 {
    let (tx, rx) = C::pair::<u64>();
    // A batch always moves at least one message per producer, so a tiny
    // calibration step cannot silently report zero throughput.
    let share = (iter / PROD as u64).max(1);
    let producer_li: Vec<JobJoin<()>> = (0..PROD)
      .map(|worker| {
        let tx = tx.clone();
        spawn(move || {
          for i in 0..share {
            C::send(&tx, stamp(worker, i));
          }
        })
      })
      .collect();
    let total = share * PROD as u64;
    let consumer_li: Vec<JobJoin<u64>> = (0..CONS)
      .map(|_| {
        let rx = C::rx_clone(&rx);
        spawn(move || {
          let mut local = 0_u64;
          while let Ok(v) = C::recv(&rx) {
            local = local.wrapping_add(v);
          }
          local
        })
      })
      .collect();
    // Dropping the last producer half lets the consumers terminate.
    drop(tx);
    let checksum = consumer_li
      .into_iter()
      .map(JobJoin::recv)
      .fold(0_u64, |a, v| a.wrapping_add(v));
    for producer in producer_li {
      producer.recv();
    }
    assert_eq!(checksum, stamped_sum(PROD, share), "mpmc checksum drift");
    black_box(checksum);
    total
  }
}

/// Registers the spsc scenes of one flavour at its own capacity.
fn reg_spsc<C: ChanLib + 'static>(reg: &mut Registry)
where
  C::Tx<u64>: Send + 'static,
{
  reg.set_meta(C::META);
  let bound = C::BOUND as u64;
  reg.sync(
    spsc_scene(C::BOUND),
    Work::Msg,
    vec![("bound", bound), ("producer", 1)],
    || SpscCase::<C> {
      _marker: PhantomData,
    },
  );
}

/// Registers one mpsc gradient point of one flavour.
fn reg_mpsc<C: ChanLib + 'static, const PROD: usize>(reg: &mut Registry)
where
  C::Tx<u64>: Send + Clone + 'static,
{
  reg.set_meta(C::META);
  let scene = if C::BOUND == UNBOUNDED {
    SCENE_MPSC_UNBOUNDED[prod_idx(PROD)]
  } else {
    SCENE_MPSC_BOUND[prod_idx(PROD)]
  };
  reg.sync(
    scene,
    Work::Msg,
    vec![("bound", C::BOUND as u64), ("producer", PROD as u64)],
    || MpscCase::<C, PROD> {
      _marker: PhantomData,
    },
  );
}

/// Registers one mpmc gradient point of one flavour.
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
fn reg_mpmc<C: MpmcLib + 'static, const PROD: usize, const CONS: usize>(reg: &mut Registry)
where
  C::Tx<u64>: Send + Clone + 'static,
  C::Rx<u64>: Send + 'static,
{
  reg.set_meta(C::META);
  let scene = if C::BOUND == UNBOUNDED {
    SCENE_MPMC_UNBOUNDED[fan_idx(PROD)]
  } else {
    SCENE_MPMC_BOUND[fan_idx(PROD)]
  };
  reg.sync(
    scene,
    Work::Msg,
    vec![
      ("bound", C::BOUND as u64),
      ("producer", PROD as u64),
      ("consumer", CONS as u64),
    ],
    || MpmcCase::<C, PROD, CONS> {
      _marker: PhantomData,
    },
  );
}

/// Instantiates one mpsc scene per producer count of the gradient.
macro_rules! reg_mpsc_grad {
  ($reg:expr, $lib:ty, [$($prod:expr),*]) => {
    $(reg_mpsc::<$lib, { $prod }>($reg);)*
  };
}

/// Instantiates one mpmc scene per fan-out of the gradient.
#[cfg(any(feature = "bench-chan", feature = "bench-hiochan"))]
macro_rules! reg_mpmc_grad {
  ($reg:expr, $lib:ty, [$($fan:expr),*]) => {
    $(reg_mpmc::<$lib, { $fan }, { $fan }>($reg);)*
  };
}

/// Registers every blocking channel scene of the matrix.
pub(crate) fn reg(reg: &mut Registry) {
  // Capacity 1: the dedicated one-slot designs against plain bounded(1).
  reg_spsc::<StdB<1>>(reg);
  #[cfg(feature = "bench-chan")]
  {
    reg_spsc::<CrossbeamB<1>>(reg);
    reg_spsc::<FlumeB<1>>(reg);
    reg_spsc::<KanalB<1>>(reg);
    reg_spsc::<CfSpscB<1>>(reg);
  }
  #[cfg(feature = "bench-hiochan")]
  reg_spsc::<HioSpscOne>(reg);

  // Bounded and unbounded spsc.
  reg_spsc::<StdB<BOUND>>(reg);
  reg_spsc::<StdU>(reg);
  #[cfg(feature = "bench-chan")]
  {
    reg_spsc::<CrossbeamB<BOUND>>(reg);
    reg_spsc::<CrossbeamB<UNBOUNDED>>(reg);
    reg_spsc::<FlumeB<BOUND>>(reg);
    reg_spsc::<FlumeB<UNBOUNDED>>(reg);
    reg_spsc::<KanalB<BOUND>>(reg);
    reg_spsc::<KanalB<UNBOUNDED>>(reg);
    reg_spsc::<CfSpscB<BOUND>>(reg);
    reg_spsc::<CfSpscU>(reg);
  }
  #[cfg(feature = "bench-hiochan")]
  {
    reg_spsc::<HioSpscB<BOUND>>(reg);
    reg_spsc::<HioSpscU>(reg);
  }

  // Mpsc gradient at both capacities.
  reg_mpsc_grad!(reg, StdB<BOUND>, [1, 2, 4, 8, 16]);
  reg_mpsc_grad!(reg, StdU, [1, 2, 4, 8, 16]);
  #[cfg(feature = "bench-chan")]
  {
    reg_mpsc_grad!(reg, CrossbeamB<BOUND>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, CrossbeamB<UNBOUNDED>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, FlumeB<BOUND>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, FlumeB<UNBOUNDED>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, KanalB<BOUND>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, KanalB<UNBOUNDED>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, CfMpscB<BOUND>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, CfMpscU, [1, 2, 4, 8, 16]);
  }
  #[cfg(feature = "bench-hiochan")]
  {
    reg_mpsc_grad!(reg, HioMpscB<BOUND>, [1, 2, 4, 8, 16]);
    reg_mpsc_grad!(reg, HioMpscU, [1, 2, 4, 8, 16]);
  }

  // Mpmc gradient: the standard library has no cloneable consumer half.
  #[cfg(feature = "bench-chan")]
  {
    reg_mpmc_grad!(reg, CrossbeamB<BOUND>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, CrossbeamB<UNBOUNDED>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, FlumeB<BOUND>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, FlumeB<UNBOUNDED>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, KanalB<BOUND>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, KanalB<UNBOUNDED>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, CfMpmcB<BOUND>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, CfMpmcU, [2, 4, 8, 16]);
  }
  #[cfg(feature = "bench-hiochan")]
  {
    reg_mpmc_grad!(reg, HioMpmcB<BOUND>, [2, 4, 8, 16]);
    reg_mpmc_grad!(reg, HioMpmcU, [2, 4, 8, 16]);
  }
}

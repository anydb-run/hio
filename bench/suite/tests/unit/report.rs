//! Percentile-index tests for the private `Sample` statistics.

use core::array::from_fn;

use super::{P05_IDX, P95_IDX, SAMPLE_CNT, Sample};

/// Ascending fixed sample set whose values make the nearest-rank picks
/// unambiguous.
fn ascending() -> [f64; SAMPLE_CNT] {
  from_fn(|i| i as f64 + 1.0)
}

#[test]
fn percentiles_pick_the_extremes() {
  let sorted = ascending();
  let set = Sample::from_sorted(sorted);
  assert_eq!(set.sorted[P05_IDX], *sorted.first().unwrap());
  assert_eq!(set.sorted[P95_IDX], *sorted.last().unwrap());
}

#[test]
fn spread_uses_the_same_p95() {
  let set = Sample::from_sorted(ascending());
  assert!(set.med > 0.0);
  assert_eq!(set.spread, set.sorted[P95_IDX] / set.med);
}

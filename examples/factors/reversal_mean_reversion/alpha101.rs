//! Reversal and mean-reversion examples inspired by the Alpha101 family.

// source_family: Alpha101
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha101_family_one_day_reversal(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<1>(close) - close
}

// source_family: Alpha101
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha101_family_five_day_reversal(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<5>(close) - close
}

// source_family: Alpha101
// category: reversal_mean_reversion
// exactness: adapted
// note: volume-scaled reversal proxy.
#[module]
fn alpha101_family_reversal_with_volume(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let price_reversal = lag::<1>(close) - close;
    let volume_ratio = volume / lag::<1>(volume);
    price_reversal * volume_ratio
}

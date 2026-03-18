//! Volatility and range examples inspired by the Alpha101 family.

// source_family: Alpha101
// category: volatility_range
// exactness: adapted
#[module]
fn alpha101_family_range_expansion(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let range = high - low;
    let prev_range = lag::<1>(range);
    range / prev_range
}

// source_family: Alpha101
// category: volatility_range
// exactness: adapted
// note: close location within the current bar.
#[module]
fn alpha101_family_close_location(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let lower = close - low;
    let upper = high - close;
    (lower - upper) / (high - low)
}

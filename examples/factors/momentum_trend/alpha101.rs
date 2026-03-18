//! Momentum and trend examples inspired by the Alpha101 family.

// source_family: Alpha101
// category: momentum_trend
// exactness: adapted
// note: trend continuation proxy using only lag and division.
#[module]
fn alpha101_family_close_over_lag5(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close / lag::<5>(close)
}

// source_family: Alpha101
// category: momentum_trend
// exactness: adapted
// note: short-minus-medium acceleration proxy.
#[module]
fn alpha101_family_price_acceleration(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let fast = close - lag::<1>(close);
    let slow = lag::<1>(close) - lag::<5>(close);
    fast - slow
}

//! Momentum and trend examples inspired by the Alpha191 family.

// source_family: Alpha191
// category: momentum_trend
// exactness: adapted
// note: delayed VWAP strength proxy.
#[module]
fn alpha191_family_vwap_over_lag10(vwap: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    vwap / lag::<10>(vwap)
}

// source_family: Alpha191
// category: momentum_trend
// exactness: adapted
// note: medium-horizon drift proxy.
#[module]
fn alpha191_family_close_minus_lag20(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close - lag::<20>(close)
}

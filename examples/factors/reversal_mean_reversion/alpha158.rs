//! Reversal and mean-reversion examples inspired by the Alpha158 family.

// source_family: Alpha158
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha158_price_reversion_5(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<5>(close) - close
}

// source_family: Alpha158
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha158_open_close_reversion(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    open - close
}

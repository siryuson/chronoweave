//! Reversal and mean-reversion examples inspired by the Alpha191 family.

// source_family: Alpha191
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha191_family_vwap_reversion(
    close: Stream<f64, Bar1d>,
    vwap: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    vwap - close
}

// source_family: Alpha191
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha191_family_open_close_reversion(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    open - close
}

// source_family: Alpha191
// category: reversal_mean_reversion
// exactness: adapted
#[module]
fn alpha191_family_delayed_vwap_reversion(vwap: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<3>(vwap) - vwap
}

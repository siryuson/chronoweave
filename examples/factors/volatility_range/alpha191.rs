//! Volatility and range examples inspired by the Alpha191 family.

// source_family: Alpha191
// category: volatility_range
// exactness: adapted
#[module]
fn alpha191_family_intrabar_range(
    open: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (high - low) / open
}

// source_family: Alpha191
// category: volatility_range
// exactness: adapted
#[module]
fn alpha191_family_range_reversal(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let range = high - low;
    lag::<5>(range) - range
}

// source_family: Alpha191
// category: volatility_range
// exactness: subset
// note: ratio-to-range style factor without an epsilon guard.
#[module]
fn alpha191_family_close_to_range(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    close / (high - low)
}

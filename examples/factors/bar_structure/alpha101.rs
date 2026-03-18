//! Bar-structure examples inspired by the Alpha101 family.

// source_family: Alpha101
// original_id: Alpha101#101
// category: bar_structure
// exactness: subset
// note: original formula uses `(high - low) + 0.001`; current DSL omits the epsilon guard.
#[module]
fn alpha101_101_subset(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (close - open) / (high - low)
}

// source_family: Alpha101
// category: bar_structure
// exactness: adapted
#[module]
fn alpha101_family_open_close_ratio(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    close / open
}

// source_family: Alpha101
// category: bar_structure
// exactness: subset
#[module]
fn alpha101_family_shadow_balance(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let upper = high - close;
    let lower = close - low;
    lower / upper
}

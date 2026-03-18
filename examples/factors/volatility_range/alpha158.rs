//! Volatility and range examples from the Alpha158 feature family.

// source_family: Alpha158
// original_id: KLEN
// category: volatility_range
// exactness: exact
#[module]
fn alpha158_klen_exact(
    open: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (high - low) / open
}

// source_family: Alpha158
// original_id: KMID2
// category: volatility_range
// exactness: subset
// note: omits the epsilon guard used by the public feature definition.
#[module]
fn alpha158_kmid2_subset(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (close - open) / (high - low)
}

// source_family: Alpha158
// original_id: KSFT2
// category: volatility_range
// exactness: subset
// note: algebraically equivalent to the public numerator, without the epsilon guard.
#[module]
fn alpha158_ksft2_subset(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ((close - high) + (close - low)) / (high - low)
}

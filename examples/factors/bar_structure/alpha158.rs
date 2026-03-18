//! Bar-structure examples from the Alpha158 feature family.

// source_family: Alpha158
// original_id: KMID
// category: bar_structure
// exactness: exact
#[module]
fn alpha158_kmid_exact(open: Stream<f64, Bar1d>, close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    (close - open) / open
}

// source_family: Alpha158
// original_id: OPEN0
// category: bar_structure
// exactness: exact
#[module]
fn alpha158_open0_exact(open: Stream<f64, Bar1d>, close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    open / close
}

// source_family: Alpha158
// original_id: HIGH0
// category: bar_structure
// exactness: exact
#[module]
fn alpha158_high0_exact(high: Stream<f64, Bar1d>, close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    high / close
}

// source_family: Alpha158
// original_id: LOW0
// category: bar_structure
// exactness: exact
#[module]
fn alpha158_low0_exact(low: Stream<f64, Bar1d>, close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    low / close
}

// source_family: Alpha158
// original_id: KSFT
// category: bar_structure
// exactness: exact
// note: algebraically equivalent to `(2 * close - high - low) / open` without requiring a numeric literal.
#[module]
fn alpha158_ksft_exact(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ((close - high) + (close - low)) / open
}

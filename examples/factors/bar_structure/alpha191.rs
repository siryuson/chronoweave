//! Bar-structure examples inspired by the Alpha191 family.

// source_family: Alpha191
// category: bar_structure
// exactness: adapted
#[module]
fn alpha191_family_open_to_close(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    close / open
}

// source_family: Alpha191
// category: bar_structure
// exactness: adapted
#[module]
fn alpha191_family_high_to_low(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    high / low
}

// source_family: Alpha191
// category: bar_structure
// exactness: adapted
#[module]
fn alpha191_family_vwap_to_open(
    open: Stream<f64, Bar1d>,
    vwap: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    vwap / open
}

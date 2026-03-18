//! Momentum and trend examples from the Alpha158 feature family.

// source_family: Alpha158
// original_id: ROC5
// category: momentum_trend
// exactness: subset
// note: original feature is Ref(close, 5) / close or close / Ref(close, 5) depending on convention;
// this keeps the delayed-price ratio but omits any constant offset normalization.
#[module]
fn alpha158_roc5_subset(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close / lag::<5>(close)
}

// source_family: Alpha158
// original_id: ROC20
// category: momentum_trend
// exactness: subset
#[module]
fn alpha158_roc20_subset(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close / lag::<20>(close)
}

// source_family: Alpha158
// original_id: BETA5
// category: momentum_trend
// exactness: adapted
// note: the official feature is a rolling slope; current DSL uses a lag-difference trend proxy.
#[module]
fn alpha158_beta5_adapted(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close - lag::<5>(close)
}

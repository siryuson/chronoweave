//! Volume and liquidity examples from the Alpha158 feature family.

// source_family: Alpha158
// original_id: VOLUME5
// category: volume_liquidity
// exactness: subset
// note: omits the epsilon guard used by the public feature definition.
#[module]
fn alpha158_volume5_subset(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<5>(volume) / volume
}

// source_family: Alpha158
// original_id: VOLUME20
// category: volume_liquidity
// exactness: subset
#[module]
fn alpha158_volume20_subset(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<20>(volume) / volume
}

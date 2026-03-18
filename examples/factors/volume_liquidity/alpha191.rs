//! Volume and liquidity examples inspired by the Alpha191 family.

// source_family: Alpha191
// category: volume_liquidity
// exactness: adapted
#[module]
fn alpha191_family_volume_over_lag20(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    volume / lag::<20>(volume)
}

// source_family: Alpha191
// category: volume_liquidity
// exactness: adapted
#[module]
fn alpha191_family_volume_drop(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    lag::<5>(volume) - volume
}

// source_family: Alpha191
// category: volume_liquidity
// exactness: adapted
#[module]
fn alpha191_family_intraday_flow_to_day(
    signed_trade_volume: Stream<f64, Trade>,
    _day_close: Stream<(), DayClose>,
) -> Stream<f64, DayClose> {
    window_sum::<DayClose>(signed_trade_volume)
}

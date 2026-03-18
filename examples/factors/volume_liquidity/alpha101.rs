//! Volume and liquidity examples inspired by the Alpha101 family.

// source_family: Alpha101
// category: volume_liquidity
// exactness: adapted
#[module]
fn alpha101_family_volume_over_lag5(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    volume / lag::<5>(volume)
}

// source_family: Alpha101
// category: volume_liquidity
// exactness: adapted
// note: uses cross-domain tumbling aggregation to emulate end-of-day liquidity accumulation.
#[module]
fn alpha101_family_trade_volume_to_day(
    trade_volume: Stream<f64, Trade>,
    _day_close: Stream<(), DayClose>,
) -> Stream<f64, DayClose> {
    window_sum::<DayClose>(trade_volume)
}

// source_family: Alpha101
// category: volume_liquidity
// exactness: adapted
#[module]
fn alpha101_family_volume_acceleration(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let fast = volume - lag::<1>(volume);
    let slow = lag::<1>(volume) - lag::<5>(volume);
    fast - slow
}

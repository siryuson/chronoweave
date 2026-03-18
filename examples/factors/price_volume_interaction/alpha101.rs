//! Price-volume interaction examples inspired by the Alpha101 family.

// source_family: Alpha101
// category: price_volume_interaction
// exactness: adapted
#[module]
fn alpha101_family_return_times_volume(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let price_change = close - lag::<1>(close);
    let volume_ratio = volume / lag::<1>(volume);
    price_change * volume_ratio
}

// source_family: Alpha101
// category: price_volume_interaction
// exactness: adapted
#[module]
fn alpha101_family_close_vwap_pressure(
    close: Stream<f64, Bar1d>,
    vwap: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let spread = close - vwap;
    let volume_ratio = volume / lag::<5>(volume);
    spread * volume_ratio
}

// source_family: Alpha101
// category: price_volume_interaction
// exactness: adapted
// note: validates cross-domain transfer from trades to day-close output.
#[module]
fn alpha101_family_trade_vwap_to_close_gap(
    trade_vwap: Stream<f64, Trade>,
    day_close_price: Stream<f64, DayClose>,
    _day_close: Stream<(), DayClose>,
) -> Stream<f64, DayClose> {
    let day_vwap = hold::<DayClose>(trade_vwap);
    day_close_price - day_vwap
}

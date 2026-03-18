//! Price-volume interaction examples inspired by the Alpha191 family.

// source_family: Alpha191
// category: price_volume_interaction
// exactness: adapted
#[module]
fn alpha191_family_vwap_discount_times_volume(
    close: Stream<f64, Bar1d>,
    vwap: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let spread = vwap - close;
    spread * volume
}

// source_family: Alpha191
// category: price_volume_interaction
// exactness: adapted
#[module]
fn alpha191_family_price_and_volume_sync(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let price_ratio = close / lag::<5>(close);
    let volume_ratio = volume / lag::<5>(volume);
    price_ratio * volume_ratio
}

// source_family: Alpha191
// category: price_volume_interaction
// exactness: adapted
#[module]
fn alpha191_family_trade_value_to_day(
    trade_price: Stream<f64, Trade>,
    trade_volume: Stream<f64, Trade>,
    _day_close: Stream<(), DayClose>,
) -> Stream<f64, DayClose> {
    let trade_value = trade_price * trade_volume;
    window_sum::<DayClose>(trade_value)
}

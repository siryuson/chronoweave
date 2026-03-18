//! Price-volume interaction examples from the Alpha158 feature family.

// source_family: Alpha158
// original_id: VWAP0
// category: price_volume_interaction
// exactness: exact
#[module]
fn alpha158_vwap0_exact(close: Stream<f64, Bar1d>, vwap: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    vwap / close
}

// source_family: Alpha158
// category: price_volume_interaction
// exactness: adapted
#[module]
fn alpha158_price_volume_drift(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let price_ratio = close / lag::<5>(close);
    let volume_ratio = volume / lag::<5>(volume);
    price_ratio * volume_ratio
}

// source_family: Alpha158
// category: price_volume_interaction
// exactness: adapted
// note: returns both local trade value and day-level aggregated value to exercise flat tuple exports.
#[module]
fn alpha158_trade_value_and_day_value(
    trade_price: Stream<f64, Trade>,
    trade_volume: Stream<f64, Trade>,
    _day_close: Stream<(), DayClose>,
) -> (Stream<f64, Trade>, Stream<f64, DayClose>) {
    let trade_value = trade_price * trade_volume;
    let day_value = window_sum::<DayClose>(trade_value);
    (trade_value, day_value)
}

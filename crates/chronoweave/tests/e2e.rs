use chronoweave::*;

struct Trade;
struct Book;
struct Timer1s;

#[module]
fn delayed(trade: Stream<f64, Trade>) -> Stream<f64, Trade> {
    lag::<1>(trade)
}

#[module]
fn scaled_lag(trade: Stream<f64, Trade>, factor: f64) -> Stream<f64, Trade> {
    let delayed = lag::<1>(trade);
    let scaled = delayed * factor;
    scaled
}

#[module]
fn alpha(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let x = lag::<3>(trade);
    let y = hold::<Trade>(book);
    let z = x + y;
    let w = window_sum::<Timer1s>(z);
    (z, w)
}

#[module]
fn spread(trade: Stream<f64, Trade>, book: Stream<f64, Book>) -> Stream<f64, Trade> {
    let x = lag::<1>(trade);
    let y = hold::<Trade>(book);
    let z = x + y;
    z
}

#[module]
fn outer(trade: Stream<f64, Trade>, book: Stream<f64, Book>) -> Stream<f64, Trade> {
    let z = spread(trade, book);
    let out = z + trade;
    out
}

#[module]
fn shifted(trade: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let x = trade - 1.5;
    let y = -x;
    y
}

#[module]
fn casted(volume: Stream<u64, Trade>) -> Stream<f64, Trade> {
    let x = volume as f64;
    let y = x / 2.0;
    y
}

#[module]
fn inline_math(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let d = delta::<1>(close);
    let a = abs(d);
    let s = sqrt(a);
    let p = pow(s, 2.0);
    let m = max(p, 1.0);
    let n = min(m, 4.0);
    n
}

#[module]
fn returns_alias(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let r = returns::<1>(close);
    r
}

#[module]
fn rolling_suite(close: Stream<f64, Trade>) -> (
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
) {
    let sum = ts_sum::<3>(close);
    let mean = ts_mean::<3>(close);
    let std = ts_std::<3>(close);
    let min = ts_min::<3>(close);
    let max = ts_max::<3>(close);
    let product = ts_product::<3>(close);
    let rank = ts_rank::<3>(close);
    let argmax = ts_argmax::<3>(close);
    let argmin = ts_argmin::<3>(close);
    (sum, mean, std, min, max, product, rank, argmax, argmin)
}

#[module]
fn phase13_suite(close: Stream<f64, Trade>) -> (
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
) {
    let ema3 = ema::<3>(close);
    let decay3 = ts_decay_linear::<3>(close);
    let sum = cum_sum(close);
    let product = cum_prod(close);
    let min = cum_min(close);
    let max = cum_max(close);
    (ema3, decay3, sum, product, min, max)
}

#[module]
fn phase3_suite(
    close: Stream<f64, Trade>,
    volume: Stream<f64, Trade>,
) -> (
    Stream<bool, Trade>,
    Stream<bool, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
    Stream<f64, Trade>,
) {
    let rising = close > lag::<1>(close);
    let active = rising & (volume > ts_mean::<3>(volume));
    let gated = select(active, close, volume);
    let corr = ts_corr::<3>(close, volume);
    let cov = ts_cov::<3>(close, volume);
    (rising, active, gated, corr, cov)
}

#[test]
fn direct_tail_call_is_lowered() {
    let mut delayed = Delayed::new();
    assert_eq!(delayed.on::<Trade>(10.0), 0.0);
    assert_eq!(delayed.on::<Trade>(12.0), 10.0);
}

#[test]
fn scalar_parameters_flow_through_constructor() {
    let mut module = ScaledLag::new(2.5);
    assert_eq!(module.on::<Trade>(4.0), 0.0);
    assert_eq!(module.on::<Trade>(6.0), 10.0);
}

#[test]
fn alpha_runs_across_trade_book_and_timer_domains() {
    let mut alpha = Alpha::new();

    assert_eq!(alpha.on::<Trade>(10.0), 0.0);
    alpha.on::<Book>(2.0);
    assert_eq!(alpha.on::<Trade>(11.0), 2.0);
    alpha.on::<Book>(3.0);
    assert_eq!(alpha.on::<Trade>(12.0), 3.0);
    assert_eq!(alpha.on::<Trade>(13.0), 13.0);
    assert_eq!(alpha.on::<Timer1s>(()), 18.0);
    assert_eq!(alpha.on::<Timer1s>(()), 0.0);
}

#[test]
fn modules_can_call_other_modules() {
    let mut outer = Outer::new();
    outer.on::<Book>(5.0);
    assert_eq!(outer.on::<Trade>(10.0), 15.0);
    outer.on::<Book>(7.0);
    assert_eq!(outer.on::<Trade>(11.0), 28.0);
}

#[test]
fn literals_and_unary_negation_work() {
    let mut shifted = Shifted::new();
    assert_eq!(shifted.on::<Trade>(4.0), -2.5);
    assert_eq!(shifted.on::<Trade>(1.5), -0.0);
}

#[test]
fn casts_and_literals_lower_inline() {
    let mut casted = Casted::new();
    assert_eq!(casted.on::<Trade>(6), 3.0);
    assert_eq!(casted.on::<Trade>(9), 4.5);
}

#[test]
fn inline_math_and_aliases_work() {
    let mut inline = InlineMath::new();
    assert_eq!(inline.on::<Trade>(1.0), 1.0);
    assert_eq!(inline.on::<Trade>(5.0), 4.0);
    assert!((inline.on::<Trade>(2.0) - 3.0).abs() < 1e-9);
}

#[test]
fn returns_alias_expands_through_lag() {
    let mut returns_alias = ReturnsAlias::new();
    assert!(returns_alias.on::<Trade>(10.0).is_infinite());
    assert!((returns_alias.on::<Trade>(15.0) - 0.5).abs() < 1e-9);
}

#[test]
fn returns_alias_reuses_single_lag_instance() {
    assert_eq!(
        std::mem::size_of::<ReturnsAlias>(),
        std::mem::size_of::<Delayed>()
    );
}

#[test]
fn same_domain_rolling_primitives_lower_through_modules() {
    let mut rolling = RollingSuite::new();

    let out1 = rolling.on::<Trade>(1.0);
    assert_eq!(out1.0, 1.0);
    assert_eq!(out1.1, 1.0);
    assert!(out1.2.is_nan());
    assert_eq!(out1.3, 1.0);
    assert_eq!(out1.4, 1.0);
    assert_eq!(out1.5, 1.0);
    assert_eq!(out1.6, 0.0);
    assert_eq!(out1.7, 0.0);
    assert_eq!(out1.8, 0.0);

    let out2 = rolling.on::<Trade>(3.0);
    assert_eq!(out2.0, 4.0);
    assert_eq!(out2.1, 2.0);
    assert!((out2.2 - 1.4142135623730951).abs() < 1e-9);
    assert_eq!(out2.3, 1.0);
    assert_eq!(out2.4, 3.0);
    assert_eq!(out2.5, 3.0);
    assert_eq!(out2.6, 1.0);
    assert_eq!(out2.7, 0.0);
    assert_eq!(out2.8, 1.0);

    let out3 = rolling.on::<Trade>(2.0);
    assert_eq!(out3.0, 6.0);
    assert_eq!(out3.1, 2.0);
    assert_eq!(out3.2, 1.0);
    assert_eq!(out3.3, 1.0);
    assert_eq!(out3.4, 3.0);
    assert_eq!(out3.5, 6.0);
    assert_eq!(out3.6, 0.5);
    assert_eq!(out3.7, 1.0);
    assert_eq!(out3.8, 2.0);
}

#[test]
fn smoothing_and_cumulative_primitives_lower_through_modules() {
    let mut phase13 = Phase13Suite::new();

    let out1 = phase13.on::<Trade>(2.0);
    assert_eq!(out1.0, 2.0);
    assert_eq!(out1.1, 2.0);
    assert_eq!(out1.2, 2.0);
    assert_eq!(out1.3, 2.0);
    assert_eq!(out1.4, 2.0);
    assert_eq!(out1.5, 2.0);

    let out2 = phase13.on::<Trade>(4.0);
    assert_eq!(out2.0, 3.0);
    assert!((out2.1 - (10.0 / 3.0)).abs() < 1e-9);
    assert_eq!(out2.2, 6.0);
    assert_eq!(out2.3, 8.0);
    assert_eq!(out2.4, 2.0);
    assert_eq!(out2.5, 4.0);

    let out3 = phase13.on::<Trade>(1.0);
    assert_eq!(out3.0, 2.0);
    assert!((out3.1 - (13.0 / 6.0)).abs() < 1e-9);
    assert_eq!(out3.2, 7.0);
    assert_eq!(out3.3, 8.0);
    assert_eq!(out3.4, 1.0);
    assert_eq!(out3.5, 4.0);
}

#[test]
fn comparison_select_and_pairwise_rollups_lower_through_modules() {
    let mut phase3 = Phase3Suite::new();

    let out1 = phase3.on::<Trade>((1.0, 10.0));
    assert!(out1.0);
    assert!(!out1.1);
    assert_eq!(out1.2, 10.0);
    assert!(out1.3.is_nan());
    assert!(out1.4.is_nan());

    let out2 = phase3.on::<Trade>((3.0, 12.0));
    assert!(out2.0);
    assert!(out2.1);
    assert_eq!(out2.2, 3.0);
    assert!((out2.3 - 1.0).abs() < 1e-9);
    assert!((out2.4 - 2.0).abs() < 1e-9);

    let out3 = phase3.on::<Trade>((2.0, 11.0));
    assert!(!out3.0);
    assert!(!out3.1);
    assert_eq!(out3.2, 11.0);
    assert!((out3.3 - 1.0).abs() < 1e-9);
    assert_eq!(out3.4, 1.0);
}

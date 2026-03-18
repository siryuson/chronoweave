use chronoweave::*;

struct Trade;
struct Book;
struct Timer1s;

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

fn main() {
    let mut alpha = Alpha::new();

    let _ = alpha.on::<Trade>(1.5);
    alpha.on::<Book>(2.0);
    let _ = alpha.on::<Timer1s>(());
}
// 12. EMA AND DECAY-WEIGHTED AVERAGES
// ============================================================

#[module]
fn ema_demo(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ema::<20>(close) // alpha = 2/(1+20), exponential moving average
}

#[module]
fn decay_linear(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_decay_linear::<10>(close) // weights [10,9,...,1] normalized
}

#[module]
fn macd_like(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ema::<12>(close) - ema::<26>(close) // MACD line
}

// ============================================================
// 13. ROLLING ARGMIN / ARGMAX — position of extremum in window
// ============================================================

#[module]
fn argmax_demo(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    // "how many bars since the 10-bar high?"
    // returns integer-valued f64 in [0, N-1]
    ts_argmax::<10>(close)
}

// ============================================================
// 14. CUMULATIVE / RUNNING AGGREGATES — no window, grows forever
// ============================================================

#[module]
fn cumulative_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let total = cum_sum(x);      // running sum from start
    let product = cum_prod(x);   // running product
    let lo = cum_min(x);         // running min
    let hi = cum_max(x);         // running max
    total
}

// ============================================================
// 15. CROSS-DOMAIN ROLLING EXPANSION — window_xxx::<To>(x)
// ============================================================

#[module]
fn window_expansion(
    x: Stream<f64, Trade>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Timer1s>, Stream<f64, Timer1s>) {
    let avg = window_mean::<Timer1s>(x);
    let vol = window_std::<Timer1s>(x);
    (avg, vol)
}

// ============================================================
// 16. COMPARISON OPERATORS → Stream<bool, C>
// ============================================================

#[module]
fn comparison_demo(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let up       = close > lag::<1>(close);          // Stream<bool, Bar1d>
    let big_move  = delta::<1>(close) > 0.01;        // vs literal
    let at_high  = close >= ts_max::<20>(close);     // == >= <= < > !=
    select(up, close, lag::<1>(close))
}

// ============================================================
// 17. BOOLEAN OPERATORS — & | ! on Stream<bool, C>
// ============================================================

#[module]
fn boolean_demo(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let up = close > lag::<1>(close);
    let hv = volume > ts_mean::<20>(volume);
    let both   = up & hv;    // AND
    let either = up | hv;    // OR
    let not_up = !up;        // NOT
    select(both, volume, 0.0)
}

// ============================================================
// 18. SELECT — pointwise conditional (NOT control flow)
//     Both branches always evaluate. No short-circuit.
// ============================================================

#[module]
fn select_demo(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let ret = delta::<1>(close);
    select(ret > 0.0, volume, -volume) // mux, not if/else
}

// ============================================================
// 19. MULTI-INPUT ROLLING — ts_corr, ts_cov
// ============================================================

#[module]
fn multi_input_rolling(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> (Stream<f64, Bar1d>, Stream<f64, Bar1d>) {
    let corr = ts_corr::<20>(close, volume);
    let cov  = ts_cov::<20>(close, volume);
    (corr, cov)
}

// ============================================================
// 20. ROLLING REGRESSION — multi-output
// ============================================================

#[module]
fn regression_demo(
    y: Stream<f64, Bar1d>,
    x: Stream<f64, Bar1d>,
) -> (Stream<f64, Bar1d>, Stream<f64, Bar1d>, Stream<f64, Bar1d>) {
    // returns (slope, intercept, residual)
    ts_regression::<20>(y, x)
}

// ============================================================
// 21. NAN HANDLING — NaN propagates by default
// ============================================================

#[module]
fn nan_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let clean = fills(x);              // forward-fill NaN
    let mask  = is_nan(x);             // Stream<bool, Trade>
    let safe  = coalesce(x, 0.0);      // if NaN then 0.0 else x
    let guarded = select(mask, 0.0, x); // equivalent to coalesce
    clean
}

// ============================================================
// 22. ZIP + MAP — stream binding and scalar transform
// ============================================================

#[module]
fn zip_map_demo(bid: Stream<f64, Book>, ask: Stream<f64, Book>) -> Stream<f64, Book> {
    map(zip(bid, ask), |(b, a)| (b + a) / 2.0) // mid price
}

#[module]
fn tuple_through_primitive(
    bid: Stream<f64, Book>,
    ask: Stream<f64, Book>,
) -> Stream<f64, Book> {
    let delayed = lag::<3>(zip(bid, ask));        // Stream<(f64, f64), Book>
    map(delayed, |(b, a)| a - b)                  // lagged spread
}

#[module]
fn map_single(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    map(x, |v| v.clamp(-1.0, 1.0))
}

#[module]
fn three_way(
    x: Stream<f64, Trade>,
    y: Stream<f64, Trade>,
    z: Stream<f64, Trade>,
) -> Stream<f64, Trade> {
    map(zip(x, y, z), |(a, b, c)| a * b + c)
}

// ============================================================
// 23. TRACE — debug observation (passthrough + side-effect log)
// ============================================================

#[module]
fn trace_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let y = trace(x, "raw_input");  // logs value, passes through unchanged
    lag::<3>(y)
}

// ============================================================
// 24. SCAN — general fold (requires closure support)
// ============================================================

#[module]
fn scan_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    // user-defined accumulation: EMA from scratch
    scan(x, 0.0, |acc, val| 0.9 * acc + 0.1 * val)
}

// ============================================================
// RUNTIME USAGE
// ============================================================

fn main() {
    // Construction — stream-only modules
    let mut m = MultiOut::new();

    // Construction — modules with scalar parameters
    let mut sl = ScaledLag::new(1.5, 10);  // factor=1.5, window=10

    // Per-domain event driving via on::<C>()
    // Scalar params are NOT passed here — they live in the struct
    let spread: f64 = m.on::<Trade>(100.5);
    m.on::<Book>(100.0);
    let windowed: f64 = m.on::<Timer1s>(());

    let _ = sl.on::<Trade>(100.5);  // only stream input passed

    // Cross-module: user only touches outer module
    let mut o = Outer::new();
    let _ = o.on::<Trade>(101.0);
    o.on::<Book>(100.5);
    o.on::<Timer1s>(());

    // Same-domain multi-input: In = (f64, f64)
    let mut s = Spread::new();
    let _ = s.on::<Book>((99.9, 100.1));

    // Event loop pattern
    let mut m = MultiOut::new();
    let events = vec![
        ("trade", 100.0_f64),
        ("book", 99.5),
        ("trade", 101.0),
        ("timer", 0.0),
    ];
    for (domain, value) in &events {
        match *domain {
            "trade"  => { let _ = m.on::<Trade>(*value); }
            "book"   => { m.on::<Book>(*value); }
            "timer"  => { let _ = m.on::<Timer1s>(()); }
            _ => {}
        }
    }
}

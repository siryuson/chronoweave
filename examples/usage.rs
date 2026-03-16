// ============================================================
// chronoweave — complete syntax surface reference
// ============================================================
//
// This file shows ALL planned user-facing syntax.
// Each section is marked with its target version.
// This is a design-time reference, not compilable.

use chronoweave::*;

// ============================================================
// Domain types — user-defined ZSTs
// ============================================================

struct Trade;
struct Book;
struct Timer1s;
struct Bar1d;

// ============================================================
// 1. MODULE DECLARATION
// ============================================================

// Basic: struct name = PascalCase of fn name
#[module]
fn simple(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    lag::<1>(x)
}
// → struct Simple, Simple::new()

// Explicit struct name
#[module(name = "TickReturn")]
fn tick_ret(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    close - lag::<1>(close)
}
// → struct TickReturn, TickReturn::new()

// Mixed stream + scalar parameters
#[module]
fn scaled_lag(
    x: Stream<f64, Trade>,   // stream → passed via on::<Trade>()
    factor: f64,              // scalar → stored in struct, passed via new()
    window: usize,            // scalar → stored in struct, passed via new()
) -> Stream<f64, Trade> {
    lag::<3>(x) * factor      // factor behaves like domain-free literal
}
// → struct ScaledLag { factor: f64, window: usize, lag_0: ... }
// → ScaledLag::new(factor: f64, window: usize)
// → scaled_lag.on::<Trade>(100.5)

// Multi-output
#[module]
fn multi_out(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let x = lag::<3>(trade);
    let mid = hold::<Trade>(book);
    let spread = x - mid;
    let w = window_sum::<Timer1s>(spread);
    (spread, w)
}

// ============================================================
// 2. LET BINDINGS AND DESTRUCTURING
// ============================================================

#[module]
fn bindings_demo(
    t: Stream<f64, Trade>,
    b: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> Stream<f64, Trade> {
    let x = lag::<3>(t);
    let (spread, _windowed) = multi_out(t, b, timer); // tuple destructuring
    let _unused = lag::<1>(t); // unused → liveness pruning
    spread + x
}

// ============================================================
// 3. CROSS-MODULE COMPOSITION
// ============================================================

#[module]
fn outer(
    t: Stream<f64, Trade>,
    b: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> Stream<f64, Trade> {
    let (spread, _w) = multi_out(t, b, timer); // child fully encapsulated
    spread + t // stream reuse: t used both in multi_out and here
}

// ============================================================
// 4. ARITHMETIC — binary operators
// ============================================================

#[module]
fn arithmetic_demo(a: Stream<f64, Trade>, b: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let sum  = a + b;
    let diff = a - b;
    let prod = a * b;
    let quot = a / b;
    let nested = (a + b) * (a - b); // parenthesized sub-expressions
    let reuse = a + a; // stream reuse is always valid
    nested
}

// ============================================================
// 5. SCALAR LITERALS — domain-free, inferred from context
// ============================================================

#[module]
fn normalized_return(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    close / lag::<1>(close) - 1.0 // 1.0 adopts Trade domain
}

#[module]
fn weighted(a: Stream<f64, Trade>, b: Stream<f64, Trade>) -> Stream<f64, Trade> {
    a * 0.7 + b * 0.3
}

#[module]
fn with_epsilon(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    x / (lag::<1>(x) + 1e-12)
}

// ============================================================
// 6. UNARY NEGATION — desugars to 0.0 - x
// ============================================================

#[module]
fn negate(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    -x // → 0.0 - x
}

#[module]
fn negate_expr(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    -(x - lag::<1>(x)) // → 0.0 - (x - lag::<1>(x))
}

// ============================================================
// 7. PRIMITIVES — v0.1 built-ins
// ============================================================

#[module]
fn v01_builtins(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let a = lag::<5>(trade);              // same-domain delay
    let b = hold::<Trade>(book);          // cross-domain latest-value hold
    let c = window_sum::<Timer1s>(a);     // cross-domain tumbling sum
    (a + b, c)
}

// ============================================================
// 8. UNARY MATH PRIMITIVES — stateless same-domain InlineExpr
// ============================================================

#[module]
fn unary_math(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    abs(x)       // |x|
}

#[module]
fn log_return(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    log(close / lag::<1>(close))  // ln(close/prev)
}

#[module]
fn misc_math(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let s = sign(x);       // -1.0, 0.0, or 1.0
    let r = sqrt(abs(x));  // √|x|
    let f = floor(x);      // ⌊x⌋
    let c = ceil(x);       // ⌈x⌉
    s + r + f + c
}

// ============================================================
// 9. BINARY MATH — dual-input same-domain operators
// ============================================================

#[module]
fn binary_math(x: Stream<f64, Trade>, y: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let p = pow(x, 2.0);     // x^2, literal as second arg
    let q = pow(x, y);       // x^y, both streams
    let lo = min(x, y);      // pointwise min (NOT rolling)
    let hi = max(x, y);      // pointwise max (NOT rolling)
    lo + hi
}

// ============================================================
// 10. CONVENIENCE ALIASES — macro-expanded to lag + arithmetic
// ============================================================

#[module]
fn aliases(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    let d  = delta::<5>(close);     // → close - lag::<5>(close)
    let r  = returns::<1>(close);   // → (close - lag::<1>(close)) / lag::<1>(close)
    d + r
}

// ============================================================
// 11. SAME-DOMAIN ROLLING PRIMITIVES — ts_xxx::<N>(x)
//     PrimitiveField, const generic window size
// ============================================================

#[module]
fn rolling_basics(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let avg = ts_mean::<20>(close);
    let vol = ts_std::<20>(close);
    vol / (avg + 1e-12) // coefficient of variation
}

#[module]
fn rolling_suite(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> (Stream<f64, Bar1d>, Stream<f64, Bar1d>, Stream<f64, Bar1d>) {
    let s  = ts_sum::<10>(close);
    let hi = ts_max::<10>(high);
    let lo = ts_min::<10>(low);
    (s, hi, lo)
}

#[module]
fn rolling_rank(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_rank::<20>(close) // fractional rank in [0, 1]
}

#[module]
fn rolling_product(ret: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_product::<20>(ret) // rolling product (compounding)
}

// ============================================================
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

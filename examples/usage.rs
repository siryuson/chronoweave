// ============================================================
// chronoweave — complete syntax surface reference
// ============================================================
//
// This file shows ALL planned user-facing syntax across versions.
// Each section is marked with its target version.
// This is a design-time reference, not compilable.

use chronoweave::*;

// ============================================================
// Domain types (v0.1)
// ============================================================

struct Trade;
struct Book;
struct Timer1s;
struct Bar1d;

// ============================================================
// Module declaration (v0.1)
// ============================================================

// Basic form: struct name = PascalCase of fn name
#[module]
fn simple(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    lag::<1>(x)
}
// → struct Simple

// Explicit struct name
#[module(name = "TickReturn")]
fn tick_ret(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    close - lag::<1>(close)
}
// → struct TickReturn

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
// Primitive calls — v0.1 built-ins
// ============================================================

#[module]
fn v01_primitives(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let a = lag::<5>(trade);            // same-domain delay, const generic N
    let b = hold::<Trade>(book);        // cross-domain hold, type generic To
    let c = window_sum::<Timer1s>(a);   // cross-domain tumbling sum, type generic To

    // Arithmetic: binary only in v0.1
    let d = a + b;
    let e = a - b;
    let f = a * b;
    let g = a / b;

    // Parenthesized sub-expressions
    let h = (a + b) * (a - b);

    // Stream reuse: same binding used multiple times
    let i = trade + trade;  // valid: stream is a graph node reference, not consumed

    (h, c)
}

// ============================================================
// Let bindings and destructuring (v0.1)
// ============================================================

#[module]
fn bindings_demo(
    t: Stream<f64, Trade>,
    b: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> Stream<f64, Trade> {
    // Simple let
    let x = lag::<3>(t);

    // Tuple destructuring from multi-output module
    let (spread, _windowed) = multi_out(t, b, timer);

    // Unused binding with _ prefix (liveness pruning applies)
    let _unused = lag::<1>(t);

    spread + x
}

// ============================================================
// Cross-module composition (v0.1)
// ============================================================

#[module]
fn outer(
    t: Stream<f64, Trade>,
    b: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> Stream<f64, Trade> {
    // Call another #[module]; alpha is fully encapsulated
    let (spread, _w) = multi_out(t, b, timer);
    spread + t
}

// ============================================================
// v0.2: Scalar literals
// ============================================================

#[module]
fn normalized_return(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    // Literals are domain-free; domain inferred from context
    close / lag::<1>(close) - 1.0
}

#[module]
fn weighted_combo(
    a: Stream<f64, Trade>,
    b: Stream<f64, Trade>,
) -> Stream<f64, Trade> {
    a * 0.7 + b * 0.3
}

#[module]
fn with_epsilon(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    x / (lag::<1>(x) + 1e-12)
}

// ============================================================
// v0.2: Unary math primitives
// ============================================================

#[module]
fn unary_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    abs(x)              // |x|, InlineExpr
}

#[module]
fn log_return(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    log(close / lag::<1>(close))   // ln(close/prev)
}

#[module]
fn sign_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    sign(x)             // -1.0, 0.0, or 1.0
}

#[module]
fn power_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    pow(x, 2.0)         // x^2, second arg is literal
}

// ============================================================
// v0.2: Same-domain rolling primitives
// ============================================================

#[module]
fn rolling_demo(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let avg = ts_mean::<20>(close);             // 20-bar rolling mean
    ts_std::<20>(close) / (avg + 1e-12)         // coefficient of variation
}

#[module]
fn rolling_suite(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> (Stream<f64, Bar1d>, Stream<f64, Bar1d>, Stream<f64, Bar1d>) {
    let s  = ts_sum::<10>(close);       // rolling sum
    let hi = ts_max::<10>(high);        // rolling max
    let lo = ts_min::<10>(low);         // rolling min
    (s, hi, lo)
}

#[module]
fn ts_rank_demo(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    // Where does today's close rank in the last 20 values? (0.0 to 1.0)
    ts_rank::<20>(close)
}

// ============================================================
// v0.2: Cross-domain rolling expansion
// ============================================================

#[module]
fn window_expansion_demo(
    x: Stream<f64, Trade>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Timer1s>, Stream<f64, Timer1s>) {
    let avg = window_mean::<Timer1s>(x);    // tumbling mean over Timer1s window
    let vol = window_std::<Timer1s>(x);     // tumbling std over Timer1s window
    (avg, vol)
}

// ============================================================
// v0.3: Comparison operators → Stream<bool, C>
// ============================================================

#[module]
fn comparison_demo(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    // Comparisons produce Stream<bool, C>
    let up = close > lag::<1>(close);           // Stream<bool, Bar1d>
    let high_vol = volume > ts_mean::<20>(volume);

    // Boolean operators
    let both = up & high_vol;       // logical AND → Stream<bool, Bar1d>
    let either = up | high_vol;     // logical OR
    let not_up = !up;               // logical NOT

    // select(condition, if_true, if_false) — all same domain
    let signal = select(both, close - lag::<1>(close), 0.0);
    signal
}

// ============================================================
// v0.3: Multi-input rolling primitives
// ============================================================

#[module]
fn correlation_demo(
    close: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_corr::<20>(close, volume)    // 20-bar rolling Pearson correlation
}

#[module]
fn covariance_demo(
    x: Stream<f64, Bar1d>,
    y: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_cov::<20>(x, y)             // 20-bar rolling covariance
}

// ============================================================
// v0.4+: Unary negation (depends on v0.2 literals)
// ============================================================

#[module]
fn negation_demo(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    -x                  // desugars to 0.0 - x (requires literal support)
}

#[module]
fn neg_expression(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    -(x - lag::<1>(x))  // negate a sub-expression
}

// ============================================================
// v0.4+: zip (multi-stream binding) + map (scalar transform)
// ============================================================

// zip: binds multiple same-domain streams into a tuple stream
// map: applies a closure to each scalar value (single stream input)
// Together they handle all multi-input transform cases.
// NO method-call syntax — both are function calls.

#[module]
fn map_single(x: Stream<f64, Trade>) -> Stream<f64, Trade> {
    map(x, |v| v.clamp(-1.0, 1.0))
}

#[module]
fn zip_and_map(bid: Stream<f64, Book>, ask: Stream<f64, Book>) -> Stream<f64, Book> {
    // zip: many → one tuple stream
    // map: transform the tuple
    map(zip(bid, ask), |(b, a)| (b + a) / 2.0)
}

#[module]
fn tuple_stream_in_primitive(
    bid: Stream<f64, Book>,
    ask: Stream<f64, Book>,
) -> Stream<f64, Book> {
    // zip produces Stream<(f64, f64), Book>
    // lag delays the pair together, preserving alignment
    let delayed = lag::<3>(zip(bid, ask));       // Stream<(f64, f64), Book>
    map(delayed, |(b, a)| a - b)                 // extract lagged spread
}

#[module]
fn three_way_zip(
    x: Stream<f64, Trade>,
    y: Stream<f64, Trade>,
    z: Stream<f64, Trade>,
) -> Stream<f64, Trade> {
    map(zip(x, y, z), |(a, b, c)| a * b + c)
}

// ============================================================
// Runtime usage (v0.1, applies to all versions)
// ============================================================

fn main() {
    // --- Construction ---
    let mut m = MultiOut::new();

    // --- Per-domain event driving via on::<C>() ---
    let spread: f64 = m.on::<Trade>(100.5);         // single export
    m.on::<Book>(100.0);                             // no export: ()
    let windowed: f64 = m.on::<Timer1s>(());         // single export

    // --- Same-domain multi-input ---
    let mut s = BookSpread::new();
    let _spread = s.on::<Book>((99.9, 100.1));       // In = (f64, f64)

    // --- Cross-module: user only touches the outer module ---
    let mut o = Outer::new();
    let _result = o.on::<Trade>(101.0);
    o.on::<Book>(100.5);
    o.on::<Timer1s>(());

    // --- Event loop pattern ---
    let mut m = MultiOut::new();
    for (domain, value) in events() {
        match domain {
            "trade"   => { let _ = m.on::<Trade>(value); }
            "book"    => { m.on::<Book>(value); }
            "timer1s" => { let _ = m.on::<Timer1s>(()); }
            _ => {}
        }
    }
}

fn events() -> Vec<(&'static str, f64)> {
    vec![("trade", 100.0), ("book", 99.5), ("timer1s", 0.0)]
}

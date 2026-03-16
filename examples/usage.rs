// ============================================================
// chronoweave usage — complete API surface reference
// ============================================================
//
// This file demonstrates all user-facing API patterns.
// It is a design-time reference, not yet compilable.

use chronoweave::*;

// ============================================================
// Domain types — user-defined ZSTs
// ============================================================

struct Trade;   // tick-level trade events
struct Book;    // order book snapshots
struct Timer1s; // 1-second timer ticks

// ============================================================
// Module 1: Simple single-domain factor
// ============================================================

/// Tick-level return: (close - prev_close) / prev_close
#[module]
fn tick_return(close: Stream<f64, Trade>) -> Stream<f64, Trade> {
    (close - lag::<1>(close)) / lag::<1>(close)
}

// ============================================================
// Module 2: Multi-domain factor with cross-domain state
// ============================================================

/// Combines tick prices with order book data and periodic snapshots.
///
/// - Trade domain: computes lagged price spread relative to book mid
/// - Timer1s domain: emits 1-second windowed sum of the spread
///
/// Demonstrates: lag, hold, window_sum, arithmetic, multi-output,
///               cross-domain state transfer, tuple return.
#[module]
fn alpha(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let lagged  = lag::<3>(trade);
    let mid     = hold::<Trade>(book);     // Book → Trade: latest book mid
    let spread  = lagged - mid;
    let windowed = window_sum::<Timer1s>(spread); // Trade → Timer1s: tumbling sum
    (spread, windowed)
}

// ============================================================
// Module 3: Cross-module composition
// ============================================================

/// Calls alpha internally and adds a momentum term.
///
/// Demonstrates: module calling module, tuple destructuring,
///               stream reuse (trade used in both alpha and lag).
#[module]
fn composite(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> Stream<f64, Trade> {
    let (spread, _windowed) = alpha(trade, book, timer);
    let momentum = trade - lag::<10>(trade);
    spread + momentum   // stream reuse: trade feeds both alpha and lag
}

// ============================================================
// Module 4: Custom struct name
// ============================================================

/// Demonstrates #[module(name = "...")] for explicit struct naming.
#[module(name = "BookSpread")]
fn spread(bid: Stream<f64, Book>, ask: Stream<f64, Book>) -> Stream<f64, Book> {
    ask - bid
}
// → generates struct BookSpread, not struct Spread

// ============================================================
// Runtime usage
// ============================================================

fn main() {
    // --- Construction ---
    let mut alpha = Alpha::new();
    let mut composite = Composite::new();  // alpha is internal
    let mut spread = BookSpread::new();    // custom name

    // --- Event-by-event driving ---
    //
    // The framework does NOT manage event ordering.
    // The user/scheduler dispatches events in application order.
    // Each on::<C>() call = one atomic event on domain C.

    // Trade event: price = 100.5
    let (spread_val, ) = alpha.on::<Trade>(100.5);  // returns f64 (spread)
    //   ↑ single Trade-domain export, Out = f64

    // Book event: mid = 100.0
    alpha.on::<Book>(100.0);
    //   ↑ returns (), Book domain has no exports

    // Timer1s tick
    let windowed: f64 = alpha.on::<Timer1s>(());
    //   ↑ returns f64 (windowed sum), resets window

    // --- Cross-module: user only touches the outer module ---
    let _result = composite.on::<Trade>(101.0);
    composite.on::<Book>(100.5);
    composite.on::<Timer1s>(());
    // composite internally drives alpha for all three domains.

    // --- Same-domain multi-input ---
    let _s = spread.on::<Book>((99.9, 100.1));
    //   ↑ BookSpread has two Book inputs: In = (f64, f64)

    // --- Typical event loop ---
    let mut m = Alpha::new();

    // Simulated event stream
    let events = vec![
        ("trade", 100.0_f64),
        ("book",   99.5),
        ("trade", 101.0),
        ("trade", 102.0),
        ("book",  100.0),
        ("timer",   0.0),  // value ignored for () input
    ];

    for (domain, value) in &events {
        match *domain {
            "trade" => {
                let spread = m.on::<Trade>(*value);
                println!("Trade → spread = {spread}");
            }
            "book" => {
                m.on::<Book>(*value);
            }
            "timer" => {
                let w = m.on::<Timer1s>(());
                println!("Timer → windowed = {w}");
            }
            _ => {}
        }
    }
}

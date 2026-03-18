#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bar1d;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Trade;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BookSnapshot;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DayClose;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FactorFamily {
    Alpha101,
    Alpha191,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FactorSupport {
    CurrentDsl,
    PlannedV02,
    NeedsV03,
    ExcludedCrossSection,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FactorSpec {
    pub family: FactorFamily,
    pub id: u16,
    pub support: FactorSupport,
    pub module_name: Option<&'static str>,
}

impl FactorSpec {
    pub const fn new(
        family: FactorFamily,
        id: u16,
        support: FactorSupport,
        module_name: Option<&'static str>,
    ) -> Self {
        Self {
            family,
            id,
            support,
            module_name,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DailyBar {
    pub day: u32,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub vwap: f64,
    pub amount: f64,
}

impl DailyBar {
    const fn new(
        day: u32,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
        volume: f64,
        vwap: f64,
    ) -> Self {
        Self {
            day,
            open,
            high,
            low,
            close,
            volume,
            vwap,
            amount: volume * vwap,
        }
    }
}

// Unified test naming rules for quant fixtures:
// - `Bar1d` is the canonical daily bar event domain for public factor corpora.
// - `Trade` means tick-by-tick prints, `BookSnapshot` means an order-book snapshot,
//   and `DayClose` is a pure boundary trigger.
// - `returns` and `prev_close` are derived from `close`; they are not separate event types.
// - benchmark series stay on the same `Bar1d` clock and should be named
//   `benchmark_open` / `benchmark_close` instead of introducing new domains.
pub const SAMPLE_BARS: [DailyBar; 7] = [
    DailyBar::new(1, 100.0, 103.0, 99.0, 102.0, 1000.0, 101.0),
    DailyBar::new(2, 102.0, 104.0, 101.0, 103.0, 1100.0, 102.5),
    DailyBar::new(3, 103.0, 105.0, 100.0, 101.0, 1200.0, 102.0),
    DailyBar::new(4, 101.0, 106.0, 100.0, 105.0, 1500.0, 103.5),
    DailyBar::new(5, 105.0, 107.0, 104.0, 106.0, 1600.0, 105.5),
    DailyBar::new(6, 106.0, 108.0, 105.0, 107.0, 1700.0, 106.0),
    DailyBar::new(7, 107.0, 110.0, 106.0, 109.0, 1800.0, 108.0),
];

pub fn assert_close(actual: f64, expected: f64) {
    if actual.is_infinite() || expected.is_infinite() {
        assert_eq!(actual.is_sign_positive(), expected.is_sign_positive());
        assert!(actual.is_infinite() && expected.is_infinite());
        return;
    }

    let delta = (actual - expected).abs();
    assert!(
        delta < 1e-9,
        "expected {expected}, got {actual}, delta {delta}"
    );
}

pub mod alpha101;
pub mod alpha191;

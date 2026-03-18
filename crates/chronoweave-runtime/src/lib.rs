use std::collections::VecDeque;
use std::marker::PhantomData;
use std::ops::AddAssign;
use std::ops::Mul;

#[cfg(rust_analyzer)]
pub mod ide;

pub struct Stream<T, D> {
    _t: PhantomData<fn() -> T>,
    _d: PhantomData<fn() -> D>,
}

impl<T, D> Stream<T, D> {
    #[doc(hidden)]
    pub const fn __dsl_stub() -> Self {
        Self {
            _t: PhantomData,
            _d: PhantomData,
        }
    }
}

pub trait InputOf<C> {
    type In;
}

pub trait OutputOf<C> {
    type Out;
}

pub trait Handles<C>: InputOf<C> + OutputOf<C> {
    fn on(&mut self, input: <Self as InputOf<C>>::In) -> <Self as OutputOf<C>>::Out;
}

struct RollingWindow<T, const N: usize> {
    values: VecDeque<T>,
}

impl<T, const N: usize> RollingWindow<T, N> {
    fn new() -> Self {
        assert!(N > 0, "rolling windows require N > 0");
        Self {
            values: VecDeque::with_capacity(N),
        }
    }

    fn push(&mut self, input: T) {
        if self.values.len() == N {
            self.values.pop_front();
        }
        self.values.push_back(input);
    }

    fn len(&self) -> usize {
        self.values.len()
    }

    fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        self.values.iter()
    }
}

pub struct Lag<C, T, const N: usize> {
    history: VecDeque<T>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> Lag<C, T, N>
where
    T: Default + Clone,
{
    pub fn new() -> Self {
        assert!(N > 0, "Lag requires N > 0");
        Self {
            history: VecDeque::with_capacity(N),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        let out = if self.history.len() == N {
            self.history.front().cloned().unwrap_or_default()
        } else {
            T::default()
        };

        if self.history.len() == N {
            self.history.pop_front();
        }
        self.history.push_back(input);
        out
    }
}

pub struct TsSum<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsSum<C, T, N>
where
    T: Default + Clone + AddAssign,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        self.window.push(input);
        let mut out = T::default();
        for value in self.window.iter() {
            out += value.clone();
        }
        out
    }
}

pub struct TsMean<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsMean<C, T, N>
where
    T: Copy + Into<f64>,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        self.window.push(input);
        let sum: f64 = self.window.iter().map(|value| (*value).into()).sum();
        sum / self.window.len() as f64
    }
}

pub struct TsStd<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsStd<C, T, N>
where
    T: Copy + Into<f64>,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        self.window.push(input);
        let len = self.window.len();
        if len < 2 {
            return f64::NAN;
        }

        let values = self
            .window
            .iter()
            .map(|value| (*value).into())
            .collect::<Vec<_>>();
        let mean = values.iter().sum::<f64>() / len as f64;
        let variance = values
            .iter()
            .map(|value| {
                let delta = *value - mean;
                delta * delta
            })
            .sum::<f64>()
            / (len as f64 - 1.0);
        variance.sqrt()
    }
}

pub struct TsMin<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsMin<C, T, N>
where
    T: Clone + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        self.window.push(input);
        let mut values = self.window.iter();
        let mut best = values
            .next()
            .cloned()
            .expect("window is non-empty after push");
        for value in values {
            match value.partial_cmp(&best) {
                Some(std::cmp::Ordering::Less) => best = value.clone(),
                Some(_) => {}
                None => return value.clone(),
            }
        }
        best
    }
}

pub struct TsMax<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsMax<C, T, N>
where
    T: Clone + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        self.window.push(input);
        let mut values = self.window.iter();
        let mut best = values
            .next()
            .cloned()
            .expect("window is non-empty after push");
        for value in values {
            match value.partial_cmp(&best) {
                Some(std::cmp::Ordering::Greater) => best = value.clone(),
                Some(_) => {}
                None => return value.clone(),
            }
        }
        best
    }
}

pub struct TsProduct<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsProduct<C, T, N>
where
    T: Clone + Mul<Output = T>,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        self.window.push(input);
        let mut values = self.window.iter();
        let first = values
            .next()
            .cloned()
            .expect("window is non-empty after push");
        values.fold(first, |acc, value| acc * value.clone())
    }
}

pub struct TsRank<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsRank<C, T, N>
where
    T: Copy + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        self.window.push(input);
        let values = self.window.iter().copied().collect::<Vec<_>>();
        if values.len() <= 1 {
            return 0.0;
        }

        let current = *values.last().unwrap();
        let less = values.iter().filter(|value| **value < current).count() as f64;
        let equal = values.iter().filter(|value| **value == current).count() as f64;
        (less + (equal - 1.0) * 0.5) / (values.len() as f64 - 1.0)
    }
}

pub struct TsArgMax<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsArgMax<C, T, N>
where
    T: Copy + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        self.window.push(input);
        let mut best = None::<T>;
        let mut best_pos = 0usize;

        for (pos, value) in self.window.iter().rev().enumerate() {
            if best.map(|current| *value >= current).unwrap_or(true) {
                best = Some(*value);
                best_pos = pos;
            }
        }

        best_pos as f64
    }
}

pub struct TsArgMin<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsArgMin<C, T, N>
where
    T: Copy + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        self.window.push(input);
        let mut best = None::<T>;
        let mut best_pos = 0usize;

        for (pos, value) in self.window.iter().rev().enumerate() {
            if best.map(|current| *value <= current).unwrap_or(true) {
                best = Some(*value);
                best_pos = pos;
            }
        }

        best_pos as f64
    }
}

pub struct TsCov<C, X, Y, const N: usize> {
    lhs: RollingWindow<X, N>,
    rhs: RollingWindow<Y, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, X, Y, const N: usize> TsCov<C, X, Y, N>
where
    X: Copy + Into<f64>,
    Y: Copy + Into<f64>,
{
    pub fn new() -> Self {
        Self {
            lhs: RollingWindow::new(),
            rhs: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, lhs: X, rhs: Y) -> f64 {
        self.lhs.push(lhs);
        self.rhs.push(rhs);
        let len = self.lhs.len();
        if len < 2 {
            return f64::NAN;
        }

        let lhs_values = self
            .lhs
            .iter()
            .map(|value| (*value).into())
            .collect::<Vec<_>>();
        let rhs_values = self
            .rhs
            .iter()
            .map(|value| (*value).into())
            .collect::<Vec<_>>();
        if lhs_values.iter().any(|value| value.is_nan()) || rhs_values.iter().any(|value| value.is_nan())
        {
            return f64::NAN;
        }

        let lhs_mean = lhs_values.iter().sum::<f64>() / len as f64;
        let rhs_mean = rhs_values.iter().sum::<f64>() / len as f64;
        lhs_values
            .iter()
            .zip(rhs_values.iter())
            .map(|(lhs, rhs)| (lhs - lhs_mean) * (rhs - rhs_mean))
            .sum::<f64>()
            / (len as f64 - 1.0)
    }
}

pub struct TsCorr<C, X, Y, const N: usize> {
    cov: TsCov<C, X, Y, N>,
}

impl<C, X, Y, const N: usize> TsCorr<C, X, Y, N>
where
    X: Copy + Into<f64>,
    Y: Copy + Into<f64>,
{
    pub fn new() -> Self {
        Self { cov: TsCov::new() }
    }

    pub fn on(&mut self, lhs: X, rhs: Y) -> f64 {
        let cov = self.cov.on(lhs, rhs);
        let len = self.cov.lhs.len();
        if len < 2 || cov.is_nan() {
            return f64::NAN;
        }

        let lhs_values = self
            .cov
            .lhs
            .iter()
            .map(|value| (*value).into())
            .collect::<Vec<_>>();
        let rhs_values = self
            .cov
            .rhs
            .iter()
            .map(|value| (*value).into())
            .collect::<Vec<_>>();
        if lhs_values.iter().any(|value| value.is_nan()) || rhs_values.iter().any(|value| value.is_nan())
        {
            return f64::NAN;
        }

        let lhs_mean = lhs_values.iter().sum::<f64>() / len as f64;
        let rhs_mean = rhs_values.iter().sum::<f64>() / len as f64;
        let lhs_var = lhs_values
            .iter()
            .map(|value| {
                let delta = *value - lhs_mean;
                delta * delta
            })
            .sum::<f64>()
            / (len as f64 - 1.0);
        let rhs_var = rhs_values
            .iter()
            .map(|value| {
                let delta = *value - rhs_mean;
                delta * delta
            })
            .sum::<f64>()
            / (len as f64 - 1.0);
        let denom = lhs_var.sqrt() * rhs_var.sqrt();
        if denom == 0.0 {
            f64::NAN
        } else {
            cov / denom
        }
    }
}

pub struct Ema<C, T, const N: usize> {
    value: Option<f64>,
    _clock: PhantomData<fn() -> C>,
    _input: PhantomData<fn() -> T>,
}

impl<C, T, const N: usize> Ema<C, T, N>
where
    T: Copy + Into<f64>,
{
    pub fn new() -> Self {
        assert!(N > 0, "ema requires N > 0");
        Self {
            value: None,
            _clock: PhantomData,
            _input: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        let input = input.into();
        let alpha = 2.0 / (N as f64 + 1.0);
        let out = match self.value {
            Some(prev) => (alpha * input) + ((1.0 - alpha) * prev),
            None => input,
        };
        self.value = Some(out);
        out
    }
}

pub struct TsDecayLinear<C, T, const N: usize> {
    window: RollingWindow<T, N>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T, const N: usize> TsDecayLinear<C, T, N>
where
    T: Copy + Into<f64>,
{
    pub fn new() -> Self {
        Self {
            window: RollingWindow::new(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> f64 {
        self.window.push(input);
        let len = self.window.len();
        let denom = (len * (len + 1) / 2) as f64;
        self.window
            .iter()
            .enumerate()
            .map(|(idx, value)| (*value).into() * (idx + 1) as f64)
            .sum::<f64>()
            / denom
    }
}

pub struct Hold<From, To, T> {
    value: T,
    _clock: PhantomData<fn() -> (From, To)>,
}

impl<From, To, T> Hold<From, To, T>
where
    T: Default + Clone,
{
    pub fn new() -> Self {
        Self {
            value: T::default(),
            _clock: PhantomData,
        }
    }

    pub fn on_from(&mut self, input: T) {
        self.value = input;
    }

    pub fn on_to(&mut self) -> T {
        self.value.clone()
    }
}

pub struct WindowSum<From, To, T> {
    value: T,
    _clock: PhantomData<fn() -> (From, To)>,
}

impl<From, To, T> WindowSum<From, To, T>
where
    T: Default + AddAssign,
{
    pub fn new() -> Self {
        Self {
            value: T::default(),
            _clock: PhantomData,
        }
    }

    pub fn on_from(&mut self, input: T) {
        self.value += input;
    }

    pub fn on_to(&mut self) -> T {
        std::mem::take(&mut self.value)
    }
}

pub struct CumSum<C, T> {
    value: T,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T> CumSum<C, T>
where
    T: Default + AddAssign + Clone,
{
    pub fn new() -> Self {
        Self {
            value: T::default(),
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        self.value += input;
        self.value.clone()
    }
}

pub struct CumProd<C, T> {
    value: Option<T>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T> CumProd<C, T>
where
    T: Clone + Mul<Output = T>,
{
    pub fn new() -> Self {
        Self {
            value: None,
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        let out = match self.value.take() {
            Some(acc) => acc * input,
            None => input,
        };
        self.value = Some(out.clone());
        out
    }
}

pub struct CumMin<C, T> {
    value: Option<T>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T> CumMin<C, T>
where
    T: Clone + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            value: None,
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        let out = match self.value.take() {
            Some(acc) => {
                match input.partial_cmp(&acc) {
                    Some(std::cmp::Ordering::Less) => input,
                    Some(_) => acc,
                    None => input,
                }
            }
            None => input,
        };
        self.value = Some(out.clone());
        out
    }
}

pub struct CumMax<C, T> {
    value: Option<T>,
    _clock: PhantomData<fn() -> C>,
}

impl<C, T> CumMax<C, T>
where
    T: Clone + PartialOrd,
{
    pub fn new() -> Self {
        Self {
            value: None,
            _clock: PhantomData,
        }
    }

    pub fn on(&mut self, input: T) -> T {
        let out = match self.value.take() {
            Some(acc) => {
                match input.partial_cmp(&acc) {
                    Some(std::cmp::Ordering::Greater) => input,
                    Some(_) => acc,
                    None => input,
                }
            }
            None => input,
        };
        self.value = Some(out.clone());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CumMax, CumMin, CumProd, CumSum, Ema, Hold, Lag, TsArgMax, TsArgMin, TsCorr, TsCov,
        TsDecayLinear, TsMax, TsMean, TsMin, TsProduct, TsRank, TsStd, TsSum, WindowSum,
    };

    struct Trade;
    struct Book;
    struct Timer1s;

    #[test]
    fn lag_returns_default_until_history_is_full() {
        let mut lag = Lag::<Trade, i32, 2>::new();
        assert_eq!(lag.on(10), 0);
        assert_eq!(lag.on(20), 0);
        assert_eq!(lag.on(30), 10);
        assert_eq!(lag.on(40), 20);
    }

    #[test]
    fn hold_tracks_latest_value() {
        let mut hold = Hold::<Book, Trade, i32>::new();
        assert_eq!(hold.on_to(), 0);
        hold.on_from(7);
        assert_eq!(hold.on_to(), 7);
        assert_eq!(hold.on_to(), 7);
        hold.on_from(11);
        assert_eq!(hold.on_to(), 11);
    }

    #[test]
    fn window_sum_emits_and_resets() {
        let mut sum = WindowSum::<Trade, Timer1s, i32>::new();
        assert_eq!(sum.on_to(), 0);
        sum.on_from(2);
        sum.on_from(3);
        assert_eq!(sum.on_to(), 5);
        assert_eq!(sum.on_to(), 0);
    }

    #[test]
    fn same_domain_rolling_primitives_track_window_state() {
        let mut sum = TsSum::<Trade, i32, 3>::new();
        assert_eq!(sum.on(2), 2);
        assert_eq!(sum.on(3), 5);
        assert_eq!(sum.on(5), 10);
        assert_eq!(sum.on(7), 15);

        let mut min = TsMin::<Trade, i32, 3>::new();
        assert_eq!(min.on(5), 5);
        assert_eq!(min.on(3), 3);
        assert_eq!(min.on(8), 3);
        assert_eq!(min.on(6), 3);

        let mut max = TsMax::<Trade, i32, 3>::new();
        assert_eq!(max.on(5), 5);
        assert_eq!(max.on(3), 5);
        assert_eq!(max.on(8), 8);
        assert_eq!(max.on(6), 8);

        let mut product = TsProduct::<Trade, i32, 3>::new();
        assert_eq!(product.on(2), 2);
        assert_eq!(product.on(3), 6);
        assert_eq!(product.on(5), 30);
        assert_eq!(product.on(7), 105);
    }

    #[test]
    fn floating_rolling_primitives_match_documented_shapes() {
        let mut mean = TsMean::<Trade, f64, 3>::new();
        assert_eq!(mean.on(1.0), 1.0);
        assert_eq!(mean.on(2.0), 1.5);
        assert_eq!(mean.on(3.0), 2.0);
        assert_eq!(mean.on(4.0), 3.0);

        let mut std = TsStd::<Trade, f64, 3>::new();
        assert!(std.on(1.0).is_nan());
        assert!((std.on(2.0) - 0.7071067811865476).abs() < 1e-9);
        assert!((std.on(3.0) - 1.0).abs() < 1e-9);
        assert!((std.on(4.0) - 1.0).abs() < 1e-9);

        let mut rank = TsRank::<Trade, f64, 3>::new();
        assert_eq!(rank.on(1.0), 0.0);
        assert_eq!(rank.on(3.0), 1.0);
        assert_eq!(rank.on(2.0), 0.5);
        assert_eq!(rank.on(2.0), 0.25);
    }

    #[test]
    fn extremum_positions_count_bars_since_extremum() {
        let mut argmax = TsArgMax::<Trade, f64, 4>::new();
        assert_eq!(argmax.on(1.0), 0.0);
        assert_eq!(argmax.on(3.0), 0.0);
        assert_eq!(argmax.on(2.0), 1.0);
        assert_eq!(argmax.on(4.0), 0.0);

        let mut argmin = TsArgMin::<Trade, f64, 4>::new();
        assert_eq!(argmin.on(4.0), 0.0);
        assert_eq!(argmin.on(3.0), 0.0);
        assert_eq!(argmin.on(5.0), 1.0);
        assert_eq!(argmin.on(2.0), 0.0);
    }

    #[test]
    fn nan_inputs_propagate_in_extremum_rollups() {
        let mut min = TsMin::<Trade, f64, 3>::new();
        assert_eq!(min.on(2.0), 2.0);
        assert!(min.on(f64::NAN).is_nan());

        let mut max = TsMax::<Trade, f64, 3>::new();
        assert_eq!(max.on(2.0), 2.0);
        assert!(max.on(f64::NAN).is_nan());
    }

    #[test]
    fn smoothing_primitives_follow_documented_weights() {
        let mut ema = Ema::<Trade, f64, 3>::new();
        assert_eq!(ema.on(2.0), 2.0);
        assert_eq!(ema.on(4.0), 3.0);
        assert_eq!(ema.on(6.0), 4.5);

        let mut decay = TsDecayLinear::<Trade, f64, 3>::new();
        assert_eq!(decay.on(1.0), 1.0);
        assert!((decay.on(2.0) - (5.0 / 3.0)).abs() < 1e-9);
        assert!((decay.on(3.0) - (14.0 / 6.0)).abs() < 1e-9);
        assert!((decay.on(4.0) - (20.0 / 6.0)).abs() < 1e-9);
    }

    #[test]
    fn cumulative_primitives_accumulate_without_reset() {
        let mut sum = CumSum::<Trade, i32>::new();
        assert_eq!(sum.on(2), 2);
        assert_eq!(sum.on(3), 5);
        assert_eq!(sum.on(-1), 4);

        let mut product = CumProd::<Trade, i32>::new();
        assert_eq!(product.on(2), 2);
        assert_eq!(product.on(3), 6);
        assert_eq!(product.on(4), 24);

        let mut min = CumMin::<Trade, i32>::new();
        assert_eq!(min.on(5), 5);
        assert_eq!(min.on(3), 3);
        assert_eq!(min.on(7), 3);

        let mut max = CumMax::<Trade, i32>::new();
        assert_eq!(max.on(5), 5);
        assert_eq!(max.on(3), 5);
        assert_eq!(max.on(7), 7);
    }

    #[test]
    fn cumulative_extremum_rollups_propagate_nan() {
        let mut min = CumMin::<Trade, f64>::new();
        assert_eq!(min.on(2.0), 2.0);
        assert!(min.on(f64::NAN).is_nan());

        let mut max = CumMax::<Trade, f64>::new();
        assert_eq!(max.on(2.0), 2.0);
        assert!(max.on(f64::NAN).is_nan());
    }

    #[test]
    fn pairwise_rolling_statistics_match_sample_formulas() {
        let mut cov = TsCov::<Trade, f64, f64, 3>::new();
        assert!(cov.on(1.0, 2.0).is_nan());
        assert!((cov.on(2.0, 4.0) - 1.0).abs() < 1e-9);
        assert!((cov.on(3.0, 6.0) - 2.0).abs() < 1e-9);

        let mut corr = TsCorr::<Trade, f64, f64, 3>::new();
        assert!(corr.on(1.0, 2.0).is_nan());
        assert!((corr.on(2.0, 4.0) - 1.0).abs() < 1e-9);
        assert!((corr.on(3.0, 6.0) - 1.0).abs() < 1e-9);
    }
}

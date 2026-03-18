#![cfg(rust_analyzer)]

//! IDE-only DSL stubs used by rust-analyzer before `#[module]` expansion.
//!
//! These items are not part of the runtime execution model. They only exist so
//! that editor features can resolve primitive names, generic arguments, and
//! common expression shapes inside `#[module]` bodies.

use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ops::{Add, BitAnd, BitOr, Div, Mul, Neg, Not, Sub};

use crate::Stream;

#[doc(hidden)]
pub const fn stub_stream<T, D>() -> Stream<T, D> {
    Stream {
        _t: PhantomData,
        _d: PhantomData,
    }
}

pub trait DslF64Expr<D> {}

impl<D> DslF64Expr<D> for Stream<f64, D> {}
impl<D> DslF64Expr<D> for f64 {}

pub trait DslBoolExpr<D> {}

impl<D> DslBoolExpr<D> for Stream<bool, D> {}
impl<D> DslBoolExpr<D> for bool {}

pub trait DslValue<D, T> {}

impl<D, T> DslValue<D, T> for Stream<T, D> {}
impl<D> DslValue<D, f64> for f64 {}
impl<D> DslValue<D, bool> for bool {}
impl<D> DslValue<D, i32> for i32 {}
impl<D> DslValue<D, i64> for i64 {}
impl<D> DslValue<D, u32> for u32 {}
impl<D> DslValue<D, u64> for u64 {}

macro_rules! impl_stream_binop {
    ($trait:ident, $method:ident) => {
        impl<T, D> $trait<Stream<T, D>> for Stream<T, D> {
            type Output = Stream<T, D>;

            fn $method(self, _: Stream<T, D>) -> Self::Output {
                stub_stream()
            }
        }

        impl<T, D> $trait<T> for Stream<T, D> {
            type Output = Stream<T, D>;

            fn $method(self, _: T) -> Self::Output {
                stub_stream()
            }
        }
    };
}

macro_rules! impl_scalar_lhs_binop {
    ($ty:ty, $trait:ident, $method:ident) => {
        impl<D> $trait<Stream<$ty, D>> for $ty {
            type Output = Stream<$ty, D>;

            fn $method(self, _: Stream<$ty, D>) -> Self::Output {
                let _ = self;
                stub_stream()
            }
        }
    };
}

impl_stream_binop!(Add, add);
impl_stream_binop!(Sub, sub);
impl_stream_binop!(Mul, mul);
impl_stream_binop!(Div, div);

impl_scalar_lhs_binop!(f64, Add, add);
impl_scalar_lhs_binop!(f64, Sub, sub);
impl_scalar_lhs_binop!(f64, Mul, mul);
impl_scalar_lhs_binop!(f64, Div, div);
impl_scalar_lhs_binop!(i32, Add, add);
impl_scalar_lhs_binop!(i32, Sub, sub);
impl_scalar_lhs_binop!(i32, Mul, mul);
impl_scalar_lhs_binop!(i32, Div, div);
impl_scalar_lhs_binop!(i64, Add, add);
impl_scalar_lhs_binop!(i64, Sub, sub);
impl_scalar_lhs_binop!(i64, Mul, mul);
impl_scalar_lhs_binop!(i64, Div, div);
impl_scalar_lhs_binop!(u32, Add, add);
impl_scalar_lhs_binop!(u32, Sub, sub);
impl_scalar_lhs_binop!(u32, Mul, mul);
impl_scalar_lhs_binop!(u32, Div, div);
impl_scalar_lhs_binop!(u64, Add, add);
impl_scalar_lhs_binop!(u64, Sub, sub);
impl_scalar_lhs_binop!(u64, Mul, mul);
impl_scalar_lhs_binop!(u64, Div, div);

impl<T, D> Neg for Stream<T, D> {
    type Output = Stream<T, D>;

    fn neg(self) -> Self::Output {
        stub_stream()
    }
}

impl<T, D> PartialEq for Stream<T, D> {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl<T, D> PartialEq<T> for Stream<T, D> {
    fn eq(&self, _: &T) -> bool {
        false
    }
}

impl<T, D> PartialOrd for Stream<T, D> {
    fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
        Some(Ordering::Equal)
    }
}

impl<T, D> PartialOrd<T> for Stream<T, D> {
    fn partial_cmp(&self, _: &T) -> Option<Ordering> {
        Some(Ordering::Equal)
    }
}

impl<D> BitAnd<Stream<bool, D>> for Stream<bool, D> {
    type Output = Stream<bool, D>;

    fn bitand(self, _: Stream<bool, D>) -> Self::Output {
        stub_stream()
    }
}

impl<D> BitAnd<bool> for Stream<bool, D> {
    type Output = Stream<bool, D>;

    fn bitand(self, _: bool) -> Self::Output {
        stub_stream()
    }
}

impl<D> BitAnd<Stream<bool, D>> for bool {
    type Output = Stream<bool, D>;

    fn bitand(self, _: Stream<bool, D>) -> Self::Output {
        let _ = self;
        stub_stream()
    }
}

impl<D> BitOr<Stream<bool, D>> for Stream<bool, D> {
    type Output = Stream<bool, D>;

    fn bitor(self, _: Stream<bool, D>) -> Self::Output {
        stub_stream()
    }
}

impl<D> BitOr<bool> for Stream<bool, D> {
    type Output = Stream<bool, D>;

    fn bitor(self, _: bool) -> Self::Output {
        stub_stream()
    }
}

impl<D> BitOr<Stream<bool, D>> for bool {
    type Output = Stream<bool, D>;

    fn bitor(self, _: Stream<bool, D>) -> Self::Output {
        let _ = self;
        stub_stream()
    }
}

impl<D> Not for Stream<bool, D> {
    type Output = Stream<bool, D>;

    fn not(self) -> Self::Output {
        stub_stream()
    }
}

/// `lag::<N>(x)` returns the value of `x` delayed by `N` events on the same domain.
pub fn lag<const N: usize, T, D>(_: Stream<T, D>) -> Stream<T, D> {
    stub_stream()
}

/// `returns::<N>(x)` is an alias for `(x - lag::<N>(x)) / lag::<N>(x)`.
pub fn returns<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// `delta::<N>(x)` is an alias for `x - lag::<N>(x)`.
pub fn delta<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// `hold::<To>(x)` forwards the latest value of `x` onto domain `To`.
pub fn hold<To, T, From>(_: Stream<T, From>) -> Stream<T, To> {
    stub_stream()
}

/// `window_sum::<To>(x)` accumulates same-day or same-window values and emits on `To`.
pub fn window_sum<To, D>(_: Stream<f64, D>) -> Stream<f64, To> {
    stub_stream()
}

/// Rolling sum over the last `N` events on the same domain.
pub fn ts_sum<const N: usize, T, D>(_: Stream<T, D>) -> Stream<T, D> {
    stub_stream()
}

/// Rolling mean over the last `N` events on the same domain.
pub fn ts_mean<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Sample standard deviation over the last `N` events on the same domain.
pub fn ts_std<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Rolling minimum over the last `N` events on the same domain.
pub fn ts_min<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Rolling maximum over the last `N` events on the same domain.
pub fn ts_max<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Rolling product over the last `N` events on the same domain.
pub fn ts_product<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Fractional rank of the current value inside the last `N` events.
pub fn ts_rank<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Distance to the maximum inside the last `N` events.
pub fn ts_argmax<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Distance to the minimum inside the last `N` events.
pub fn ts_argmin<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Exponential moving average over the same domain.
pub fn ema<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Linearly decayed weighted rolling average over the same domain.
pub fn ts_decay_linear<const N: usize, D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Rolling correlation between two same-domain series.
pub fn ts_corr<const N: usize, D>(_: Stream<f64, D>, _: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Rolling covariance between two same-domain series.
pub fn ts_cov<const N: usize, D>(_: Stream<f64, D>, _: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Cumulative sum on the same domain.
pub fn cum_sum<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Cumulative product on the same domain.
pub fn cum_prod<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Cumulative minimum on the same domain.
pub fn cum_min<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Cumulative maximum on the same domain.
pub fn cum_max<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Eager conditional selection. Both branches are evaluated by the DSL.
pub fn select<D, T, C, A, B>(_: C, _: A, _: B) -> Stream<T, D>
where
    C: DslBoolExpr<D>,
    A: DslValue<D, T>,
    B: DslValue<D, T>,
{
    stub_stream()
}

/// Absolute value.
pub fn abs<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Natural logarithm.
pub fn log<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Sign function.
pub fn sign<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Square root.
pub fn sqrt<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Floor.
pub fn floor<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Ceil.
pub fn ceil<D>(_: Stream<f64, D>) -> Stream<f64, D> {
    stub_stream()
}

/// Power function.
pub fn pow<D, L, R>(_: L, _: R) -> Stream<f64, D>
where
    L: DslF64Expr<D>,
    R: DslF64Expr<D>,
{
    stub_stream()
}

/// Element-wise minimum.
pub fn min<D, L, R>(_: L, _: R) -> Stream<f64, D>
where
    L: DslF64Expr<D>,
    R: DslF64Expr<D>,
{
    stub_stream()
}

/// Element-wise maximum.
pub fn max<D, L, R>(_: L, _: R) -> Stream<f64, D>
where
    L: DslF64Expr<D>,
    R: DslF64Expr<D>,
{
    stub_stream()
}

extern crate self as chronoweave;

pub use chronoweave_macros::module;
pub use chronoweave_runtime::{
    CumMax, CumMin, CumProd, CumSum, Ema, Handles, Hold, InputOf, Lag, OutputOf, Stream,
    TsArgMax, TsArgMin, TsCorr, TsCov, TsDecayLinear, TsMax, TsMean, TsMin, TsProduct, TsRank,
    TsStd, TsSum, WindowSum,
};

#[cfg(rust_analyzer)]
pub use chronoweave_runtime::ide;

#[cfg(rust_analyzer)]
pub use chronoweave_runtime::ide::{
    abs, ceil, cum_max, cum_min, cum_prod, cum_sum, delta, ema, floor, hold, lag, log, max, min,
    pow, returns, select, sign, sqrt, ts_argmax, ts_argmin, ts_corr, ts_cov, ts_decay_linear,
    ts_max, ts_mean, ts_min, ts_product, ts_rank, ts_std, ts_sum, window_sum,
};

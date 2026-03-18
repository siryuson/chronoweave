use std::collections::VecDeque;

use chronoweave::*;

use super::{assert_close, Bar1d, FactorFamily, FactorSpec, FactorSupport, SAMPLE_BARS};

const CURRENT_DSL_IDS: &[u16] = &[
    2, 3, 4, 9, 11, 13, 14, 15, 18, 19, 20, 22, 23, 24, 26, 28, 29, 31, 34, 38, 40, 43, 46, 47,
    48, 49, 52, 53, 57, 58, 59, 60, 63, 65, 66, 67, 68, 70, 71, 72, 76, 78, 79, 80, 81, 82, 84,
    86, 88, 89, 95, 96, 97, 100, 102, 103, 106, 109, 110, 111, 112, 118, 122, 126, 129, 132, 134,
    135, 139, 144, 145, 150, 152, 153, 154, 155, 158, 159, 160, 161, 162, 167, 168, 169, 171, 172,
    173, 174, 175, 177, 178, 186, 187, 188, 189, 190, 191,
];
const PLANNED_V02_IDS: &[u16] = &[
    30, 50, 51, 55, 69, 73, 121, 127, 128, 131, 137, 146, 147, 149, 151, 165, 166, 183,
];
const NEEDS_V03_IDS: &[u16] = &[
    21, 116, 143, 164, 182,
];

#[module(name = "Alpha191_9")]
fn alpha191_009(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<6>(
        (((high + low) * 0.5)
            - (((lag::<1>(high) + lag::<1>(low)) * 0.5) * (high - low) / volume)),
    )
}

#[module(name = "Alpha191_11")]
fn alpha191_011(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (((close - low) - (high - close)) / (high - low)) * volume
}

#[module(name = "Alpha191_13")]
fn alpha191_013(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    vwap: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    sqrt(high - low) - vwap
}

#[module(name = "Alpha191_14")]
fn alpha191_014(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close - lag::<5>(close)
}

#[module(name = "Alpha191_15")]
fn alpha191_015(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (open / lag::<1>(close)) - 1.0
}

#[module(name = "Alpha191_18")]
fn alpha191_018(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close / lag::<5>(close)
}

#[module(name = "Alpha191_20")]
fn alpha191_020(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((close - lag::<6>(close)) * 100.0) / lag::<6>(close)
}

#[module(name = "Alpha191_22")]
fn alpha191_022(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let bias = (close - ts_mean::<6>(close)) / ts_mean::<6>(close);
    ema::<23>(bias - lag::<3>(bias))
}

#[module(name = "Alpha191_24")]
fn alpha191_024(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ema::<9>(close - lag::<5>(close))
}

#[module(name = "Alpha191_28")]
fn alpha191_028(
    close: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let x = ((close - ts_min::<9>(low)) / (ts_max::<9>(high) - ts_min::<9>(low))) * 100.0;
    (ema::<5>(x) * 3.0) - (ema::<5>(ema::<5>(x)) * 2.0)
}

#[module(name = "Alpha191_29")]
fn alpha191_029(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((close - lag::<6>(close)) * volume) / lag::<6>(close)
}

#[module(name = "Alpha191_31")]
fn alpha191_031(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((close - ts_mean::<12>(close)) * 100.0) / ts_mean::<12>(close)
}

#[module(name = "Alpha191_34")]
fn alpha191_034(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_mean::<12>(close) / close
}

#[module(name = "Alpha191_46")]
fn alpha191_046(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((ts_mean::<3>(close) + ts_mean::<6>(close) + ts_mean::<12>(close) + ts_mean::<24>(close))
        * 0.25)
        / close
}

#[module(name = "Alpha191_47")]
fn alpha191_047(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<17>((100.0 * (ts_max::<6>(high) - close)) / (ts_max::<6>(high) - ts_min::<6>(low)))
}

#[module(name = "Alpha191_57")]
fn alpha191_057(
    close: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<5>((100.0 * (close - ts_min::<9>(low))) / (ts_max::<9>(high) - ts_min::<9>(low)))
}

#[module(name = "Alpha191_60")]
fn alpha191_060(
    close: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_sum::<20>(volume * (((close - low) - (high - close)) / (high - low)))
}

#[module(name = "Alpha191_63")]
fn alpha191_063(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta = delta::<1>(close);
    (ema::<11>(max(delta, 0.0)) / ema::<11>(abs(delta))) * 100.0
}

#[module(name = "Alpha191_65")]
fn alpha191_065(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_mean::<6>(close) / close
}

#[module(name = "Alpha191_66")]
fn alpha191_066(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let mean6 = ts_mean::<6>(close);
    (close - mean6) / mean6
}

#[module(name = "Alpha191_67")]
fn alpha191_067(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta = delta::<1>(close);
    (ema::<47>(max(delta, 0.0)) / ema::<47>(abs(delta))) * 100.0
}

#[module(name = "Alpha191_68")]
fn alpha191_068(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<14>(((((high + low) * 0.5) - lag::<1>(high))
        + ((lag::<1>(low) * 0.5) * (high - low) / volume))
        * 100.0)
}

#[module(name = "Alpha191_70")]
fn alpha191_070(amount: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_std::<6>(amount)
}

#[module(name = "Alpha191_72")]
fn alpha191_072(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<29>((100.0 * (ts_max::<6>(high) - close)) / (ts_max::<6>(high) - ts_min::<6>(low)))
}

#[module(name = "Alpha191_78")]
fn alpha191_078(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let typical = (high + low + close) / 3.0;
    let mean12 = ts_mean::<12>(typical);
    let denom = ts_mean::<12>(abs(close - mean12)) * 0.015;
    (typical - mean12) / denom
}

#[module(name = "Alpha191_79")]
fn alpha191_079(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta = delta::<1>(close);
    (ema::<23>(max(delta, 0.0)) / ema::<23>(abs(delta))) * 100.0
}

#[module(name = "Alpha191_80")]
fn alpha191_080(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    returns::<5>(volume) * 100.0
}

#[module(name = "Alpha191_81")]
fn alpha191_081(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ema::<20>(volume)
}

#[module(name = "Alpha191_82")]
fn alpha191_082(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<39>((100.0 * (ts_max::<6>(high) - close)) / (ts_max::<6>(high) - ts_min::<6>(low)))
}

#[module(name = "Alpha191_88")]
fn alpha191_088(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    returns::<20>(close) * 100.0
}

#[module(name = "Alpha191_89")]
fn alpha191_089(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let spread = ema::<12>(close) - ema::<26>(close);
    (spread - ema::<9>(spread)) * 2.0
}

#[module(name = "Alpha191_95")]
fn alpha191_095(amount: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_std::<20>(amount)
}

#[module(name = "Alpha191_96")]
fn alpha191_096(
    close: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let x = ((close - ts_min::<9>(low)) / (ts_max::<9>(high) - ts_min::<9>(low))) * 100.0;
    ema::<5>(ema::<5>(x))
}

#[module(name = "Alpha191_97")]
fn alpha191_097(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_std::<10>(volume)
}

#[module(name = "Alpha191_100")]
fn alpha191_100(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_std::<20>(volume)
}

#[module(name = "Alpha191_103")]
fn alpha191_103(low: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((19.0 - ts_argmin::<20>(low)) / 20.0) * 100.0
}

#[module(name = "Alpha191_106")]
fn alpha191_106(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    close - lag::<20>(close)
}

#[module(name = "Alpha191_109")]
fn alpha191_109(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ema::<9>(high - low) / ema::<9>(ema::<9>(high - low))
}

#[module(name = "Alpha191_111")]
fn alpha191_111(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let x = volume * (((close - low) - (high - close)) / (high - low));
    ema::<10>(x) - ema::<3>(x)
}

#[module(name = "Alpha191_118")]
fn alpha191_118(
    high: Stream<f64, Bar1d>,
    open: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (ts_sum::<20>(high - open) / ts_sum::<20>(open - low)) * 100.0
}

#[module(name = "Alpha191_122")]
fn alpha191_122(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let x = ema::<12>(ema::<12>(ema::<12>(log(close))));
    (x / lag::<1>(x)) - 1.0
}

#[module(name = "Alpha191_126")]
fn alpha191_126(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (close + high + low) / 3.0
}

#[module(name = "Alpha191_132")]
fn alpha191_132(amount: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_mean::<20>(amount)
}

#[module(name = "Alpha191_134")]
fn alpha191_134(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    returns::<12>(close) * volume
}

#[module(name = "Alpha191_135")]
fn alpha191_135(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let ratio = close / lag::<20>(close);
    ema::<39>(lag::<1>(ratio))
}

#[module(name = "Alpha191_145")]
fn alpha191_145(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((ts_mean::<9>(volume) - ts_mean::<26>(volume)) / ts_mean::<12>(volume)) * 100.0
}

#[module(name = "Alpha191_150")]
fn alpha191_150(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    volume: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ((close + high + low) / 3.0) * volume
}

#[module(name = "Alpha191_153")]
fn alpha191_153(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    (ts_mean::<3>(close) + ts_mean::<6>(close) + ts_mean::<12>(close) + ts_mean::<24>(close))
        / 4.0
}

#[module(name = "Alpha191_155")]
fn alpha191_155(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let spread = ema::<12>(volume) - ema::<26>(volume);
    spread - ema::<9>(spread)
}

#[module(name = "Alpha191_158")]
fn alpha191_158(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ((high - ema::<14>(close)) - (low - ema::<14>(close))) / close
}

#[module(name = "Alpha191_168")]
fn alpha191_168(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    (-volume) / ts_mean::<20>(volume)
}

#[module(name = "Alpha191_169")]
fn alpha191_169(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let smooth = ema::<17>(delta::<1>(close));
    let delayed = lag::<1>(smooth);
    ema::<19>(ts_mean::<12>(delayed) - ts_mean::<26>(delayed))
}

#[module(name = "Alpha191_171")]
fn alpha191_171(
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    open: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (-1.0 * ((low - close) * pow(open, 5.0))) / ((close - high) * pow(close, 5.0))
}

#[module(name = "Alpha191_173")]
fn alpha191_173(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let ema1 = ema::<12>(close);
    let ema2 = ema::<12>(ema1);
    let log_ema = ema::<12>(ema::<12>(ema::<12>(log(close))));
    (ema1 * 3.0) - (ema2 * 2.0) + log_ema
}

#[module(name = "Alpha191_177")]
fn alpha191_177(high: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((19.0 - ts_argmax::<20>(high)) / 20.0) * 100.0
}

#[module(name = "Alpha191_178")]
fn alpha191_178(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    returns::<1>(close) * volume
}

#[module(name = "Alpha191_188")]
fn alpha191_188(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let spread = high - low;
    ((spread - ema::<10>(spread)) / ema::<10>(spread)) * 100.0
}

#[module(name = "Alpha191_189")]
fn alpha191_189(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_mean::<6>(abs(close - ts_mean::<6>(close)))
}

#[module(name = "Alpha191_2")]
fn alpha191_002(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    -delta::<1>(((close - low) - (high - close)) / (high - low))
}

#[module(name = "Alpha191_3")]
fn alpha191_003(
    close: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let prev_close = lag::<1>(close);
    ts_sum::<6>(select(
        close > prev_close,
        close - min(prev_close, low),
        select(close < prev_close, close - max(prev_close, low), 0.0),
    ))
}

#[module(name = "Alpha191_4")]
fn alpha191_004(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let avg8 = ts_mean::<8>(close);
    let avg2 = ts_mean::<2>(close);
    let std8 = ts_std::<8>(close);
    select(
        (avg8 + std8) < avg2,
        -1.0,
        select(
            avg2 < (avg8 - std8),
            1.0,
            select((volume / ts_mean::<20>(volume)) >= 1.0, 1.0, -1.0),
        ),
    )
}

#[module(name = "Alpha191_19")]
fn alpha191_019(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delayed = lag::<5>(close);
    select(
        close < delayed,
        (close - delayed) / delayed,
        select(close > delayed, (close - delayed) / close, 0.0),
    )
}

#[module(name = "Alpha191_23")]
fn alpha191_023(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let std20 = ts_std::<20>(close);
    let up = select(close > lag::<1>(close), std20, 0.0);
    let down = select(close > lag::<1>(close), 0.0, std20);
    (ema::<39>(up) * 100.0) / (ema::<39>(up) + ema::<39>(down))
}

#[module(name = "Alpha191_26")]
fn alpha191_026(close: Stream<f64, Bar1d>, vwap: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    (ts_mean::<7>(close) - close) + ts_corr::<230>(vwap, lag::<5>(close))
}

#[module(name = "Alpha191_38")]
fn alpha191_038(high: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    select(ts_mean::<20>(high) < high, -delta::<2>(high), 0.0)
}

#[module(name = "Alpha191_40")]
fn alpha191_040(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    (100.0 * ts_sum::<26>(select(close > lag::<1>(close), volume, 0.0)))
        / ts_sum::<26>(select(close > lag::<1>(close), 0.0, volume))
}

#[module(name = "Alpha191_43")]
fn alpha191_043(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_sum::<6>(select(
        close > lag::<1>(close),
        volume,
        select(close < lag::<1>(close), -volume, 0.0),
    ))
}

#[module(name = "Alpha191_48")]
fn alpha191_048(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let step1 = select(
        close > lag::<1>(close),
        1.0,
        select(close != lag::<1>(close), -1.0, 0.0),
    );
    let step2 = select(
        lag::<1>(close) > lag::<2>(close),
        1.0,
        select(lag::<1>(close) != lag::<2>(close), -1.0, 0.0),
    );
    let step3 = select(
        lag::<2>(close) > lag::<3>(close),
        1.0,
        select(lag::<2>(close) != lag::<3>(close), -1.0, 0.0),
    );
    -(step1 + step2 + step3) * (ts_sum::<5>(volume) / ts_sum::<20>(volume))
}

#[module(name = "Alpha191_49")]
fn alpha191_049(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let prev_high = lag::<1>(high);
    let prev_low = lag::<1>(low);
    let move_size = max(abs(high - prev_high), abs(low - prev_low));
    let upper = ts_sum::<12>(select((high + low) < (prev_high + prev_low), move_size, 0.0));
    let lower = ts_sum::<12>(select((high + low) > (prev_high + prev_low), move_size, 0.0));
    upper / (upper + lower)
}

#[module(name = "Alpha191_52")]
fn alpha191_052(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let typical_prev = lag::<1>((high + low + close) / 3.0);
    ts_sum::<26>(max(high - typical_prev, 0.0)) + ts_sum::<26>(max(typical_prev - low, 0.0))
}

#[module(name = "Alpha191_53")]
fn alpha191_053(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let one = (close * 0.0) + 1.0;
    let zero = close * 0.0;
    (ts_sum::<12>(select(close > lag::<1>(close), one, zero)) * 100.0) / 12.0
}

#[module(name = "Alpha191_58")]
fn alpha191_058(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let one = (close * 0.0) + 1.0;
    let zero = close * 0.0;
    (ts_sum::<20>(select(close > lag::<1>(close), one, zero)) * 100.0) / 20.0
}

#[module(name = "Alpha191_59")]
fn alpha191_059(
    close: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_sum::<20>(select(
        close > lag::<1>(close),
        close - min(low, lag::<1>(close)),
        select(close < lag::<1>(close), close - max(high, lag::<1>(close)), close),
    ))
}

#[module(name = "Alpha191_71")]
fn alpha191_071(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ((close - ts_mean::<24>(close)) / ts_mean::<24>(close)) * 100.0
}

#[module(name = "Alpha191_76")]
fn alpha191_076(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let shock = abs(returns::<1>(close)) / volume;
    ts_std::<20>(shock) / ts_mean::<20>(shock)
}

#[module(name = "Alpha191_84")]
fn alpha191_084(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_sum::<20>(select(
        close > lag::<1>(close),
        volume,
        select(close < lag::<1>(close), -volume, 0.0),
    ))
}

#[module(name = "Alpha191_86")]
fn alpha191_086(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let slope = ((lag::<20>(close) - lag::<10>(close)) / 10.0) - ((lag::<10>(close) - close) / 10.0);
    select(slope > 0.25, -1.0, select(slope < 0.0, 1.0, -(close - lag::<1>(close))))
}

#[module(name = "Alpha191_102")]
fn alpha191_102(volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta_volume = delta::<1>(volume);
    (ema::<11>(max(delta_volume, 0.0)) / ema::<11>(abs(delta_volume))) * 100.0
}

#[module(name = "Alpha191_110")]
fn alpha191_110(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (ts_sum::<20>(max(high - lag::<1>(close), 0.0))
        / ts_sum::<20>(max(lag::<1>(close) - low, 0.0)))
        * 100.0
}

#[module(name = "Alpha191_112")]
fn alpha191_112(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta_close = delta::<1>(close);
    let up = ts_sum::<12>(select(delta_close > 0.0, delta_close, 0.0));
    let down = ts_sum::<12>(select(delta_close < 0.0, abs(delta_close), 0.0));
    ((up - down) / (up + down)) * 100.0
}

#[module(name = "Alpha191_129")]
fn alpha191_129(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_sum::<12>(select(delta::<1>(close) < 0.0, abs(delta::<1>(close)), 0.0))
}

#[module(name = "Alpha191_139")]
fn alpha191_139(open: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    -ts_corr::<10>(open, volume)
}

#[module(name = "Alpha191_144")]
fn alpha191_144(close: Stream<f64, Bar1d>, amount: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let cond = close < lag::<1>(close);
    let shock = abs(returns::<1>(close)) / amount;
    let one = (close * 0.0) + 1.0;
    let zero = close * 0.0;
    ts_sum::<20>(select(cond, shock, zero)) / ts_sum::<20>(select(cond, one, zero))
}

#[module(name = "Alpha191_152")]
fn alpha191_152(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let base = ema::<17>(lag::<1>(close / lag::<9>(close)));
    let delayed = lag::<1>(base);
    ema::<17>(ts_mean::<12>(delayed) - ts_mean::<26>(delayed))
}

#[module(name = "Alpha191_154")]
fn alpha191_154(vwap: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<bool, Bar1d> {
    (vwap - ts_min::<16>(vwap)) < ts_corr::<18>(vwap, ts_mean::<180>(volume))
}

#[module(name = "Alpha191_159")]
fn alpha191_159(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let low_cap = min(low, lag::<1>(close));
    let high_cap = max(high, lag::<1>(close));
    let x = ((close - ts_sum::<6>(low_cap)) / ts_sum::<6>(high_cap - low_cap)) * (12.0 * 24.0);
    let y = ((close - ts_sum::<12>(low_cap)) / ts_sum::<12>(high_cap - low_cap)) * (6.0 * 24.0);
    let z = ((close - ts_sum::<24>(low_cap)) / ts_sum::<24>(high_cap - low_cap)) * (6.0 * 12.0);
    ((x + y + z) * 100.0) / (6.0 * 12.0 + 12.0 * 24.0 + 6.0 * 24.0)
}

#[module(name = "Alpha191_160")]
fn alpha191_160(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ema::<39>(select(close <= lag::<1>(close), ts_std::<20>(close), 0.0))
}

#[module(name = "Alpha191_161")]
fn alpha191_161(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let tr = max(max(high - low, abs(lag::<1>(close) - high)), abs(lag::<1>(close) - low));
    ts_mean::<12>(tr)
}

#[module(name = "Alpha191_162")]
fn alpha191_162(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta_close = delta::<1>(close);
    let ratio = (ema::<23>(max(delta_close, 0.0)) / ema::<23>(abs(delta_close))) * 100.0;
    (ratio - ts_min::<12>(ratio)) / (ts_max::<12>(ratio) - ts_min::<12>(ratio))
}

#[module(name = "Alpha191_167")]
fn alpha191_167(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ts_sum::<12>(max(delta::<1>(close), 0.0))
}

#[module(name = "Alpha191_172")]
fn alpha191_172(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let hd = high - lag::<1>(high);
    let ld = lag::<1>(low) - low;
    let tr = max(max(high - low, abs(high - lag::<1>(close))), abs(low - lag::<1>(close)));
    let sum_tr = ts_sum::<14>(tr);
    let plus = (ts_sum::<14>(select((ld > 0.0) & (ld > hd), ld, 0.0)) * 100.0) / sum_tr;
    let minus = (ts_sum::<14>(select((hd > 0.0) & (hd > ld), hd, 0.0)) * 100.0) / sum_tr;
    ts_mean::<6>((abs(plus - minus) / (plus + minus)) * 100.0)
}

#[module(name = "Alpha191_174")]
fn alpha191_174(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    ema::<39>(select(close > lag::<1>(close), ts_std::<20>(close), 0.0))
}

#[module(name = "Alpha191_175")]
fn alpha191_175(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let tr = max(max(high - low, abs(lag::<1>(close) - high)), abs(lag::<1>(close) - low));
    ts_mean::<6>(tr)
}

#[module(name = "Alpha191_186")]
fn alpha191_186(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    let hd = high - lag::<1>(high);
    let ld = lag::<1>(low) - low;
    let tr = max(max(high - low, abs(high - lag::<1>(close))), abs(low - lag::<1>(close)));
    let sum_tr = ts_sum::<14>(tr);
    let plus = (ts_sum::<14>(select((ld > 0.0) & (ld > hd), ld, 0.0)) * 100.0) / sum_tr;
    let minus = (ts_sum::<14>(select((hd > 0.0) & (hd > ld), hd, 0.0)) * 100.0) / sum_tr;
    let core = (abs(plus - minus) / (plus + minus)) * 100.0;
    let mean6 = ts_mean::<6>(core);
    (mean6 + lag::<6>(mean6)) / 2.0
}

#[module(name = "Alpha191_187")]
fn alpha191_187(
    open: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_sum::<20>(select(
        open <= lag::<1>(open),
        0.0,
        max(high - open, open - lag::<1>(open)),
    ))
}

#[module(name = "Alpha191_190")]
fn alpha191_190(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let ret1 = returns::<1>(close);
    let benchmark = pow(close / lag::<19>(close), 1.0 / 20.0) - 1.0;
    let diff_sq = pow(ret1 - benchmark, 2.0);
    let one = (close * 0.0) + 1.0;
    let zero = close * 0.0;
    let gt_count = ts_sum::<20>(select(ret1 > benchmark, one, zero));
    let lt_count = ts_sum::<20>(select(ret1 < benchmark, one, zero));
    let lt_sum = ts_sum::<20>(select(ret1 < benchmark, diff_sq, 0.0));
    let gt_sum = ts_sum::<20>(select(ret1 > benchmark, diff_sq, 0.0));
    log(((gt_count - 1.0) * lt_sum) / (lt_count * gt_sum))
}

#[module(name = "Alpha191_191")]
fn alpha191_191(
    volume: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_corr::<5>(ts_mean::<20>(volume), low) + ((high + low) * 0.5) - close
}

pub fn specs() -> Vec<FactorSpec> {
    (1..=191)
        .map(|id| {
            let support = if CURRENT_DSL_IDS.contains(&id) {
                FactorSupport::CurrentDsl
            } else if PLANNED_V02_IDS.contains(&id) {
                FactorSupport::PlannedV02
            } else if NEEDS_V03_IDS.contains(&id) {
                FactorSupport::NeedsV03
            } else {
                FactorSupport::ExcludedCrossSection
            };

            let module_name = match id {
                2 => Some("Alpha191_2"),
                3 => Some("Alpha191_3"),
                4 => Some("Alpha191_4"),
                9 => Some("Alpha191_9"),
                11 => Some("Alpha191_11"),
                13 => Some("Alpha191_13"),
                14 => Some("Alpha191_14"),
                15 => Some("Alpha191_15"),
                18 => Some("Alpha191_18"),
                19 => Some("Alpha191_19"),
                20 => Some("Alpha191_20"),
                22 => Some("Alpha191_22"),
                23 => Some("Alpha191_23"),
                24 => Some("Alpha191_24"),
                26 => Some("Alpha191_26"),
                28 => Some("Alpha191_28"),
                29 => Some("Alpha191_29"),
                31 => Some("Alpha191_31"),
                34 => Some("Alpha191_34"),
                38 => Some("Alpha191_38"),
                40 => Some("Alpha191_40"),
                43 => Some("Alpha191_43"),
                46 => Some("Alpha191_46"),
                47 => Some("Alpha191_47"),
                48 => Some("Alpha191_48"),
                49 => Some("Alpha191_49"),
                52 => Some("Alpha191_52"),
                53 => Some("Alpha191_53"),
                57 => Some("Alpha191_57"),
                58 => Some("Alpha191_58"),
                59 => Some("Alpha191_59"),
                60 => Some("Alpha191_60"),
                63 => Some("Alpha191_63"),
                65 => Some("Alpha191_65"),
                66 => Some("Alpha191_66"),
                67 => Some("Alpha191_67"),
                68 => Some("Alpha191_68"),
                70 => Some("Alpha191_70"),
                71 => Some("Alpha191_71"),
                72 => Some("Alpha191_72"),
                76 => Some("Alpha191_76"),
                78 => Some("Alpha191_78"),
                79 => Some("Alpha191_79"),
                80 => Some("Alpha191_80"),
                81 => Some("Alpha191_81"),
                82 => Some("Alpha191_82"),
                84 => Some("Alpha191_84"),
                86 => Some("Alpha191_86"),
                88 => Some("Alpha191_88"),
                89 => Some("Alpha191_89"),
                95 => Some("Alpha191_95"),
                96 => Some("Alpha191_96"),
                97 => Some("Alpha191_97"),
                100 => Some("Alpha191_100"),
                102 => Some("Alpha191_102"),
                103 => Some("Alpha191_103"),
                106 => Some("Alpha191_106"),
                109 => Some("Alpha191_109"),
                110 => Some("Alpha191_110"),
                111 => Some("Alpha191_111"),
                112 => Some("Alpha191_112"),
                118 => Some("Alpha191_118"),
                122 => Some("Alpha191_122"),
                126 => Some("Alpha191_126"),
                129 => Some("Alpha191_129"),
                132 => Some("Alpha191_132"),
                134 => Some("Alpha191_134"),
                135 => Some("Alpha191_135"),
                139 => Some("Alpha191_139"),
                144 => Some("Alpha191_144"),
                145 => Some("Alpha191_145"),
                150 => Some("Alpha191_150"),
                152 => Some("Alpha191_152"),
                153 => Some("Alpha191_153"),
                154 => Some("Alpha191_154"),
                155 => Some("Alpha191_155"),
                158 => Some("Alpha191_158"),
                159 => Some("Alpha191_159"),
                160 => Some("Alpha191_160"),
                161 => Some("Alpha191_161"),
                162 => Some("Alpha191_162"),
                167 => Some("Alpha191_167"),
                168 => Some("Alpha191_168"),
                169 => Some("Alpha191_169"),
                171 => Some("Alpha191_171"),
                172 => Some("Alpha191_172"),
                173 => Some("Alpha191_173"),
                174 => Some("Alpha191_174"),
                175 => Some("Alpha191_175"),
                177 => Some("Alpha191_177"),
                178 => Some("Alpha191_178"),
                186 => Some("Alpha191_186"),
                187 => Some("Alpha191_187"),
                188 => Some("Alpha191_188"),
                189 => Some("Alpha191_189"),
                190 => Some("Alpha191_190"),
                191 => Some("Alpha191_191"),
                _ => None,
            };

            FactorSpec::new(FactorFamily::Alpha191, id, support, module_name)
        })
        .collect()
}

fn lag(history: &VecDeque<f64>, depth: usize) -> f64 {
    if history.len() == depth {
        *history.front().unwrap_or(&0.0)
    } else {
        0.0
    }
}

#[test]
fn alpha191_registry_covers_all_ids() {
    let specs = specs();
    assert_eq!(specs.len(), 191);
    for (idx, spec) in specs.iter().enumerate() {
        assert_eq!(usize::from(spec.id), idx + 1);
    }
    assert_eq!(
        specs
            .iter()
            .filter(|spec| spec.support == FactorSupport::CurrentDsl)
            .count(),
        CURRENT_DSL_IDS.len()
    );
    assert_eq!(
        specs
            .iter()
            .filter(|spec| spec.support == FactorSupport::PlannedV02)
            .count(),
        PLANNED_V02_IDS.len()
    );
    assert_eq!(
        specs
            .iter()
            .filter(|spec| spec.support == FactorSupport::NeedsV03)
            .count(),
        NEEDS_V03_IDS.len()
    );
    assert_eq!(
        specs
            .iter()
            .filter(|spec| spec.support == FactorSupport::ExcludedCrossSection)
            .count(),
        191 - CURRENT_DSL_IDS.len() - PLANNED_V02_IDS.len() - NEEDS_V03_IDS.len()
    );
}

#[test]
fn alpha191_implemented_modules_run_on_sample_bars() {
    let mut alpha11 = Alpha191_11::new();
    let mut alpha13 = Alpha191_13::new();
    let mut alpha14 = Alpha191_14::new();
    let mut alpha15 = Alpha191_15::new();
    let mut alpha18 = Alpha191_18::new();
    let mut alpha20 = Alpha191_20::new();
    let mut alpha31 = Alpha191_31::new();
    let mut alpha34 = Alpha191_34::new();
    let mut alpha46 = Alpha191_46::new();
    let mut alpha118 = Alpha191_118::new();
    let mut alpha153 = Alpha191_153::new();
    let mut alpha168 = Alpha191_168::new();
    let mut alpha189 = Alpha191_189::new();

    let mut out11 = Vec::new();
    let mut out13 = Vec::new();
    let mut out14 = Vec::new();
    let mut out15 = Vec::new();
    let mut out18 = Vec::new();
    let mut out20 = Vec::new();
    let mut out31 = Vec::new();
    let mut out34 = Vec::new();
    let mut out46 = Vec::new();
    let mut out118 = Vec::new();
    let mut out153 = Vec::new();
    let mut out168 = Vec::new();
    let mut out189 = Vec::new();

    for bar in SAMPLE_BARS {
        out11.push(alpha11.on::<Bar1d>((bar.close, bar.high, bar.low, bar.volume)));
        out13.push(alpha13.on::<Bar1d>((bar.high, bar.low, bar.vwap)));
        out14.push(alpha14.on::<Bar1d>(bar.close));
        out15.push(alpha15.on::<Bar1d>((bar.open, bar.close)));
        out18.push(alpha18.on::<Bar1d>(bar.close));
        out20.push(alpha20.on::<Bar1d>(bar.close));
        out31.push(alpha31.on::<Bar1d>(bar.close));
        out34.push(alpha34.on::<Bar1d>(bar.close));
        out46.push(alpha46.on::<Bar1d>(bar.close));
        out118.push(alpha118.on::<Bar1d>((bar.high, bar.open, bar.low)));
        out153.push(alpha153.on::<Bar1d>(bar.close));
        out168.push(alpha168.on::<Bar1d>(bar.volume));
        out189.push(alpha189.on::<Bar1d>(bar.close));
    }

    let mut close_lag1 = VecDeque::new();
    let mut close_lag5 = VecDeque::new();
    let mut close_lag6 = VecDeque::new();
    let mut close_window3 = VecDeque::new();
    let mut close_window6 = VecDeque::new();
    let mut close_window12 = VecDeque::new();
    let mut close_window24 = VecDeque::new();
    let mut volume_window20 = VecDeque::new();
    let mut high_minus_open_window20 = VecDeque::new();
    let mut open_minus_low_window20 = VecDeque::new();
    let mut close_minus_mean6_window = VecDeque::new();

    let mut expected11 = Vec::new();
    let mut expected13 = Vec::new();
    let mut expected14 = Vec::new();
    let mut expected15 = Vec::new();
    let mut expected18 = Vec::new();
    let mut expected20 = Vec::new();
    let mut expected31 = Vec::new();
    let mut expected34 = Vec::new();
    let mut expected46 = Vec::new();
    let mut expected118 = Vec::new();
    let mut expected153 = Vec::new();
    let mut expected168 = Vec::new();
    let mut expected189 = Vec::new();

    for bar in SAMPLE_BARS {
        expected11.push((((bar.close - bar.low) - (bar.high - bar.close)) / (bar.high - bar.low)) * bar.volume);
        expected13.push((bar.high - bar.low).sqrt() - bar.vwap);

        let lag5 = lag(&close_lag5, 5);
        let lag6 = lag(&close_lag6, 6);
        let lag1 = lag(&close_lag1, 1);

        expected14.push(bar.close - lag5);
        expected15.push((bar.open / lag1) - 1.0);
        expected18.push(bar.close / lag5);
        expected20.push(((bar.close - lag6) * 100.0) / lag6);

        push_window(&mut close_window3, bar.close, 3);
        push_window(&mut close_window6, bar.close, 6);
        push_window(&mut close_window12, bar.close, 12);
        push_window(&mut close_window24, bar.close, 24);
        push_window(&mut volume_window20, bar.volume, 20);
        push_window(&mut high_minus_open_window20, bar.high - bar.open, 20);
        push_window(&mut open_minus_low_window20, bar.open - bar.low, 20);

        let mean3 = rolling_mean(&close_window3);
        let mean6 = rolling_mean(&close_window6);
        let mean12 = rolling_mean(&close_window12);
        let mean24 = rolling_mean(&close_window24);
        expected31.push(((bar.close - mean12) * 100.0) / mean12);
        expected34.push(mean12 / bar.close);
        expected46.push(((mean3 + mean6 + mean12 + mean24) * 0.25) / bar.close);
        expected118.push(
            (rolling_sum(&high_minus_open_window20) / rolling_sum(&open_minus_low_window20))
                * 100.0,
        );
        expected153.push((mean3 + mean6 + mean12 + mean24) / 4.0);
        expected168.push((-bar.volume) / rolling_mean(&volume_window20));

        let delta_to_mean6 = (bar.close - mean6).abs();
        push_window(&mut close_minus_mean6_window, delta_to_mean6, 6);
        expected189.push(rolling_mean(&close_minus_mean6_window));

        if close_lag1.len() == 1 {
            close_lag1.pop_front();
        }
        close_lag1.push_back(bar.close);
        if close_lag5.len() == 5 {
            close_lag5.pop_front();
        }
        close_lag5.push_back(bar.close);
        if close_lag6.len() == 6 {
            close_lag6.pop_front();
        }
        close_lag6.push_back(bar.close);
    }

    for (actual, expected) in out11.into_iter().zip(expected11) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out13.into_iter().zip(expected13) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out14.into_iter().zip(expected14) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out15.into_iter().zip(expected15) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out18.into_iter().zip(expected18) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out20.into_iter().zip(expected20) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out31.into_iter().zip(expected31) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out34.into_iter().zip(expected34) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out46.into_iter().zip(expected46) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out118.into_iter().zip(expected118) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out153.into_iter().zip(expected153) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out168.into_iter().zip(expected168) {
        assert_close(actual, expected);
    }
    for (actual, expected) in out189.into_iter().zip(expected189) {
        assert_close(actual, expected);
    }
}

#[test]
fn alpha191_smoothed_modules_run_on_sample_bars() {
    let mut alpha9 = Alpha191_9::new();
    let mut alpha22 = Alpha191_22::new();
    let mut alpha24 = Alpha191_24::new();
    let mut alpha47 = Alpha191_47::new();
    let mut alpha57 = Alpha191_57::new();
    let mut alpha63 = Alpha191_63::new();
    let mut alpha67 = Alpha191_67::new();
    let mut alpha68 = Alpha191_68::new();
    let mut alpha72 = Alpha191_72::new();
    let mut alpha79 = Alpha191_79::new();
    let mut alpha81 = Alpha191_81::new();
    let mut alpha89 = Alpha191_89::new();
    let mut alpha109 = Alpha191_109::new();
    let mut alpha111 = Alpha191_111::new();
    let mut alpha122 = Alpha191_122::new();
    let mut alpha126 = Alpha191_126::new();
    let mut alpha132 = Alpha191_132::new();
    let mut alpha145 = Alpha191_145::new();
    let mut alpha150 = Alpha191_150::new();
    let mut alpha155 = Alpha191_155::new();
    let mut alpha158 = Alpha191_158::new();
    let mut alpha171 = Alpha191_171::new();
    let mut alpha173 = Alpha191_173::new();
    let mut alpha178 = Alpha191_178::new();
    let mut alpha188 = Alpha191_188::new();

    let mut out9 = Vec::new();
    let mut out22 = Vec::new();
    let mut out24 = Vec::new();
    let mut out47 = Vec::new();
    let mut out57 = Vec::new();
    let mut out63 = Vec::new();
    let mut out67 = Vec::new();
    let mut out68 = Vec::new();
    let mut out72 = Vec::new();
    let mut out79 = Vec::new();
    let mut out81 = Vec::new();
    let mut out89 = Vec::new();
    let mut out109 = Vec::new();
    let mut out111 = Vec::new();
    let mut out122 = Vec::new();
    let mut out126 = Vec::new();
    let mut out132 = Vec::new();
    let mut out145 = Vec::new();
    let mut out150 = Vec::new();
    let mut out155 = Vec::new();
    let mut out158 = Vec::new();
    let mut out171 = Vec::new();
    let mut out173 = Vec::new();
    let mut out178 = Vec::new();
    let mut out188 = Vec::new();

    for bar in SAMPLE_BARS {
        out9.push(alpha9.on::<Bar1d>((bar.high, bar.low, bar.volume)));
        out22.push(alpha22.on::<Bar1d>(bar.close));
        out24.push(alpha24.on::<Bar1d>(bar.close));
        out47.push(alpha47.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out57.push(alpha57.on::<Bar1d>((bar.close, bar.low, bar.high)));
        out63.push(alpha63.on::<Bar1d>(bar.close));
        out67.push(alpha67.on::<Bar1d>(bar.close));
        out68.push(alpha68.on::<Bar1d>((bar.high, bar.low, bar.volume)));
        out72.push(alpha72.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out79.push(alpha79.on::<Bar1d>(bar.close));
        out81.push(alpha81.on::<Bar1d>(bar.volume));
        out89.push(alpha89.on::<Bar1d>(bar.close));
        out109.push(alpha109.on::<Bar1d>((bar.high, bar.low)));
        out111.push(alpha111.on::<Bar1d>((bar.close, bar.high, bar.low, bar.volume)));
        out122.push(alpha122.on::<Bar1d>(bar.close));
        out126.push(alpha126.on::<Bar1d>((bar.close, bar.high, bar.low)));
        out132.push(alpha132.on::<Bar1d>(bar.amount));
        out145.push(alpha145.on::<Bar1d>(bar.volume));
        out150.push(alpha150.on::<Bar1d>((bar.close, bar.high, bar.low, bar.volume)));
        out155.push(alpha155.on::<Bar1d>(bar.volume));
        out158.push(alpha158.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out171.push(alpha171.on::<Bar1d>((bar.low, bar.close, bar.open, bar.high)));
        out173.push(alpha173.on::<Bar1d>(bar.close));
        out178.push(alpha178.on::<Bar1d>((bar.close, bar.volume)));
        out188.push(alpha188.on::<Bar1d>((bar.high, bar.low)));
    }

    let mut high_lag1 = VecDeque::new();
    let mut low_lag1 = VecDeque::new();
    let mut close_lag1 = VecDeque::new();
    let mut close_lag5 = VecDeque::new();
    let mut bias_lag3 = VecDeque::new();
    let mut high_window6 = VecDeque::new();
    let mut low_window6 = VecDeque::new();
    let mut high_window9 = VecDeque::new();
    let mut low_window9 = VecDeque::new();
    let mut close_window6 = VecDeque::new();
    let mut amount_window20 = VecDeque::new();
    let mut volume_window9 = VecDeque::new();
    let mut volume_window12 = VecDeque::new();
    let mut volume_window20 = VecDeque::new();
    let mut volume_window26 = VecDeque::new();
    let mut smooth_lag1 = VecDeque::new();

    let mut ema9_state = None;
    let mut ema22_state = None;
    let mut ema24_state = None;
    let mut ema47_state = None;
    let mut ema57_state = None;
    let mut ema63_up_state = None;
    let mut ema63_abs_state = None;
    let mut ema67_up_state = None;
    let mut ema67_abs_state = None;
    let mut ema68_state = None;
    let mut ema72_state = None;
    let mut ema79_up_state = None;
    let mut ema79_abs_state = None;
    let mut ema81_state = None;
    let mut ema89_fast = None;
    let mut ema89_slow = None;
    let mut ema89_signal = None;
    let mut ema109_fast = None;
    let mut ema109_signal = None;
    let mut ema111_slow = None;
    let mut ema111_fast = None;
    let mut ema122_1 = None;
    let mut ema122_2 = None;
    let mut ema122_3 = None;
    let mut ema155_fast = None;
    let mut ema155_slow = None;
    let mut ema155_signal = None;
    let mut ema173_close_1 = None;
    let mut ema173_close_2 = None;
    let mut ema173_log_1 = None;
    let mut ema173_log_2 = None;
    let mut ema173_log_3 = None;
    let mut ema188_state = None;

    let mut expected9 = Vec::new();
    let mut expected22 = Vec::new();
    let mut expected24 = Vec::new();
    let mut expected47 = Vec::new();
    let mut expected57 = Vec::new();
    let mut expected63 = Vec::new();
    let mut expected67 = Vec::new();
    let mut expected68 = Vec::new();
    let mut expected72 = Vec::new();
    let mut expected79 = Vec::new();
    let mut expected81 = Vec::new();
    let mut expected89 = Vec::new();
    let mut expected109 = Vec::new();
    let mut expected111 = Vec::new();
    let mut expected122 = Vec::new();
    let mut expected126 = Vec::new();
    let mut expected132 = Vec::new();
    let mut expected145 = Vec::new();
    let mut expected150 = Vec::new();
    let mut expected155 = Vec::new();
    let mut expected158 = Vec::new();
    let mut expected171 = Vec::new();
    let mut expected173 = Vec::new();
    let mut expected178 = Vec::new();
    let mut expected188 = Vec::new();

    for bar in SAMPLE_BARS {
        let prev_high = lag(&high_lag1, 1);
        let prev_low = lag(&low_lag1, 1);
        let prev_close = lag(&close_lag1, 1);
        let prev_close5 = lag(&close_lag5, 5);

        push_window(&mut close_window6, bar.close, 6);
        push_window(&mut high_window6, bar.high, 6);
        push_window(&mut low_window6, bar.low, 6);
        push_window(&mut high_window9, bar.high, 9);
        push_window(&mut low_window9, bar.low, 9);
        push_window(&mut amount_window20, bar.amount, 20);
        push_window(&mut volume_window9, bar.volume, 9);
        push_window(&mut volume_window12, bar.volume, 12);
        push_window(&mut volume_window20, bar.volume, 20);
        push_window(&mut volume_window26, bar.volume, 26);

        let alpha9_input =
            ((bar.high + bar.low) * 0.5) - (((prev_high + prev_low) * 0.5) * (bar.high - bar.low) / bar.volume);
        expected9.push(ema_step(&mut ema9_state, alpha9_input, 6));

        let mean6 = rolling_mean(&close_window6);
        let bias = (bar.close - mean6) / mean6;
        expected22.push(ema_step(&mut ema22_state, bias - lag(&bias_lag3, 3), 23));
        push_window(&mut bias_lag3, bias, 3);

        expected24.push(ema_step(&mut ema24_state, bar.close - prev_close5, 9));

        let stochastic6 =
            (100.0 * (rolling_max(&high_window6) - bar.close)) / (rolling_max(&high_window6) - rolling_min(&low_window6));
        expected47.push(ema_step(&mut ema47_state, stochastic6, 17));

        let stochastic9 =
            (100.0 * (bar.close - rolling_min(&low_window9))) / (rolling_max(&high_window9) - rolling_min(&low_window9));
        expected57.push(ema_step(&mut ema57_state, stochastic9, 5));

        let close_delta = bar.close - prev_close;
        expected63.push(
            (ema_step(&mut ema63_up_state, close_delta.max(0.0), 11)
                / ema_step(&mut ema63_abs_state, close_delta.abs(), 11))
                * 100.0,
        );
        expected67.push(
            (ema_step(&mut ema67_up_state, close_delta.max(0.0), 47)
                / ema_step(&mut ema67_abs_state, close_delta.abs(), 47))
                * 100.0,
        );

        let alpha68_input =
            ((((bar.high + bar.low) * 0.5) - prev_high) + ((prev_low * 0.5) * (bar.high - bar.low) / bar.volume))
                * 100.0;
        expected68.push(ema_step(&mut ema68_state, alpha68_input, 14));
        expected72.push(ema_step(&mut ema72_state, stochastic6, 29));
        expected79.push(
            (ema_step(&mut ema79_up_state, close_delta.max(0.0), 23)
                / ema_step(&mut ema79_abs_state, close_delta.abs(), 23))
                * 100.0,
        );
        expected81.push(ema_step(&mut ema81_state, bar.volume, 20));

        let alpha89_spread =
            ema_step(&mut ema89_fast, bar.close, 12) - ema_step(&mut ema89_slow, bar.close, 26);
        expected89.push((alpha89_spread - ema_step(&mut ema89_signal, alpha89_spread, 9)) * 2.0);

        let spread = bar.high - bar.low;
        let spread_ema9 = ema_step(&mut ema109_fast, spread, 9);
        expected109.push(spread_ema9 / ema_step(&mut ema109_signal, spread_ema9, 9));

        let alpha111_input =
            bar.volume * (((bar.close - bar.low) - (bar.high - bar.close)) / (bar.high - bar.low));
        expected111.push(
            ema_step(&mut ema111_slow, alpha111_input, 10)
                - ema_step(&mut ema111_fast, alpha111_input, 3),
        );

        let log_close = bar.close.ln();
        let log_ema1 = ema_step(&mut ema122_1, log_close, 12);
        let log_ema2 = ema_step(&mut ema122_2, log_ema1, 12);
        let log_ema3 = ema_step(&mut ema122_3, log_ema2, 12);
        expected122.push((log_ema3 / lag(&smooth_lag1, 1)) - 1.0);
        push_window(&mut smooth_lag1, log_ema3, 1);

        expected126.push((bar.close + bar.high + bar.low) / 3.0);
        expected132.push(rolling_mean(&amount_window20));
        expected145.push(
            ((rolling_mean(&volume_window9) - rolling_mean(&volume_window26))
                / rolling_mean(&volume_window12))
                * 100.0,
        );
        expected150.push(((bar.close + bar.high + bar.low) / 3.0) * bar.volume);

        let alpha155_spread =
            ema_step(&mut ema155_fast, bar.volume, 12) - ema_step(&mut ema155_slow, bar.volume, 26);
        expected155.push(alpha155_spread - ema_step(&mut ema155_signal, alpha155_spread, 9));
        expected158.push((bar.high - bar.low) / bar.close);
        expected171.push(
            (-1.0 * ((bar.low - bar.close) * bar.open.powf(5.0)))
                / ((bar.close - bar.high) * bar.close.powf(5.0)),
        );

        let alpha173_ema1 = ema_step(&mut ema173_close_1, bar.close, 12);
        let alpha173_ema2 = ema_step(&mut ema173_close_2, alpha173_ema1, 12);
        let alpha173_log1 = ema_step(&mut ema173_log_1, log_close, 12);
        let alpha173_log2 = ema_step(&mut ema173_log_2, alpha173_log1, 12);
        let alpha173_log3 = ema_step(&mut ema173_log_3, alpha173_log2, 12);
        expected173.push((alpha173_ema1 * 3.0) - (alpha173_ema2 * 2.0) + alpha173_log3);

        expected178.push(((bar.close - prev_close) / prev_close) * bar.volume);
        expected188.push(((spread - ema_step(&mut ema188_state, spread, 10)) / ema188_state.unwrap()) * 100.0);

        push_window(&mut high_lag1, bar.high, 1);
        push_window(&mut low_lag1, bar.low, 1);
        push_window(&mut close_lag1, bar.close, 1);
        push_window(&mut close_lag5, bar.close, 5);
    }

    for (idx, (actual, expected)) in out9.into_iter().zip(expected9).enumerate() {
        assert_close_labeled("alpha191_9", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out22.into_iter().zip(expected22).enumerate() {
        assert_close_labeled("alpha191_22", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out24.into_iter().zip(expected24).enumerate() {
        assert_close_labeled("alpha191_24", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out47.into_iter().zip(expected47).enumerate() {
        assert_close_labeled("alpha191_47", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out57.into_iter().zip(expected57).enumerate() {
        assert_close_labeled("alpha191_57", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out63.into_iter().zip(expected63).enumerate() {
        assert_close_labeled("alpha191_63", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out67.into_iter().zip(expected67).enumerate() {
        assert_close_labeled("alpha191_67", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out68.into_iter().zip(expected68).enumerate() {
        assert_close_labeled("alpha191_68", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out72.into_iter().zip(expected72).enumerate() {
        assert_close_labeled("alpha191_72", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out79.into_iter().zip(expected79).enumerate() {
        assert_close_labeled("alpha191_79", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out81.into_iter().zip(expected81).enumerate() {
        assert_close_labeled("alpha191_81", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out89.into_iter().zip(expected89).enumerate() {
        assert_close_labeled("alpha191_89", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out109.into_iter().zip(expected109).enumerate() {
        assert_close_labeled("alpha191_109", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out111.into_iter().zip(expected111).enumerate() {
        assert_close_labeled("alpha191_111", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out122.into_iter().zip(expected122).enumerate() {
        assert_close_labeled("alpha191_122", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out126.into_iter().zip(expected126).enumerate() {
        assert_close_labeled("alpha191_126", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out132.into_iter().zip(expected132).enumerate() {
        assert_close_labeled("alpha191_132", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out145.into_iter().zip(expected145).enumerate() {
        assert_close_labeled("alpha191_145", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out150.into_iter().zip(expected150).enumerate() {
        assert_close_labeled("alpha191_150", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out155.into_iter().zip(expected155).enumerate() {
        assert_close_labeled("alpha191_155", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out158.into_iter().zip(expected158).enumerate() {
        assert_close_labeled("alpha191_158", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out171.into_iter().zip(expected171).enumerate() {
        assert_close_labeled("alpha191_171", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out173.into_iter().zip(expected173).enumerate() {
        assert_close_labeled("alpha191_173", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out178.into_iter().zip(expected178).enumerate() {
        assert_close_labeled("alpha191_178", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out188.into_iter().zip(expected188).enumerate() {
        assert_close_labeled("alpha191_188", idx, actual, expected);
    }
}

#[test]
fn alpha191_additional_time_series_modules_run_on_sample_bars() {
    let mut alpha28 = Alpha191_28::new();
    let mut alpha29 = Alpha191_29::new();
    let mut alpha60 = Alpha191_60::new();
    let mut alpha65 = Alpha191_65::new();
    let mut alpha66 = Alpha191_66::new();
    let mut alpha70 = Alpha191_70::new();
    let mut alpha78 = Alpha191_78::new();
    let mut alpha80 = Alpha191_80::new();
    let mut alpha82 = Alpha191_82::new();
    let mut alpha88 = Alpha191_88::new();
    let mut alpha95 = Alpha191_95::new();
    let mut alpha96 = Alpha191_96::new();
    let mut alpha97 = Alpha191_97::new();
    let mut alpha100 = Alpha191_100::new();
    let mut alpha103 = Alpha191_103::new();
    let mut alpha106 = Alpha191_106::new();
    let mut alpha134 = Alpha191_134::new();
    let mut alpha135 = Alpha191_135::new();
    let mut alpha169 = Alpha191_169::new();
    let mut alpha177 = Alpha191_177::new();

    let mut out28 = Vec::new();
    let mut out29 = Vec::new();
    let mut out60 = Vec::new();
    let mut out65 = Vec::new();
    let mut out66 = Vec::new();
    let mut out70 = Vec::new();
    let mut out78 = Vec::new();
    let mut out80 = Vec::new();
    let mut out82 = Vec::new();
    let mut out88 = Vec::new();
    let mut out95 = Vec::new();
    let mut out96 = Vec::new();
    let mut out97 = Vec::new();
    let mut out100 = Vec::new();
    let mut out103 = Vec::new();
    let mut out106 = Vec::new();
    let mut out134 = Vec::new();
    let mut out135 = Vec::new();
    let mut out169 = Vec::new();
    let mut out177 = Vec::new();

    for bar in SAMPLE_BARS {
        out28.push(alpha28.on::<Bar1d>((bar.close, bar.low, bar.high)));
        out29.push(alpha29.on::<Bar1d>((bar.close, bar.volume)));
        out60.push(alpha60.on::<Bar1d>((bar.close, bar.low, bar.high, bar.volume)));
        out65.push(alpha65.on::<Bar1d>(bar.close));
        out66.push(alpha66.on::<Bar1d>(bar.close));
        out70.push(alpha70.on::<Bar1d>(bar.amount));
        out78.push(alpha78.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out80.push(alpha80.on::<Bar1d>(bar.volume));
        out82.push(alpha82.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out88.push(alpha88.on::<Bar1d>(bar.close));
        out95.push(alpha95.on::<Bar1d>(bar.amount));
        out96.push(alpha96.on::<Bar1d>((bar.close, bar.low, bar.high)));
        out97.push(alpha97.on::<Bar1d>(bar.volume));
        out100.push(alpha100.on::<Bar1d>(bar.volume));
        out103.push(alpha103.on::<Bar1d>(bar.low));
        out106.push(alpha106.on::<Bar1d>(bar.close));
        out134.push(alpha134.on::<Bar1d>((bar.close, bar.volume)));
        out135.push(alpha135.on::<Bar1d>(bar.close));
        out169.push(alpha169.on::<Bar1d>(bar.close));
        out177.push(alpha177.on::<Bar1d>(bar.high));
    }

    let mut close_lag1 = VecDeque::new();
    let mut close_lag6 = VecDeque::new();
    let mut close_lag12 = VecDeque::new();
    let mut close_lag20 = VecDeque::new();
    let mut volume_lag5 = VecDeque::new();
    let mut high_window6 = VecDeque::new();
    let mut low_window6 = VecDeque::new();
    let mut high_window9 = VecDeque::new();
    let mut low_window9 = VecDeque::new();
    let mut high_window20 = VecDeque::new();
    let mut low_window20 = VecDeque::new();
    let mut close_window6 = VecDeque::new();
    let mut typical_window12 = VecDeque::new();
    let mut typical_dev_window12 = VecDeque::new();
    let mut amount_window6 = VecDeque::new();
    let mut amount_window20 = VecDeque::new();
    let mut volume_window10 = VecDeque::new();
    let mut volume_window20 = VecDeque::new();
    let mut ratio_lag1 = VecDeque::new();
    let mut expr60_window20 = VecDeque::new();
    let mut delayed_window12 = VecDeque::new();
    let mut delayed_window26 = VecDeque::new();

    let mut ema28_first = None;
    let mut ema28_second = None;
    let mut ema82_state = None;
    let mut ema96_first = None;
    let mut ema96_second = None;
    let mut ema135_state = None;
    let mut ema169_inner = None;
    let mut ema169_outer = None;
    let mut smooth_lag1 = VecDeque::new();

    let mut expected28 = Vec::new();
    let mut expected29 = Vec::new();
    let mut expected60 = Vec::new();
    let mut expected65 = Vec::new();
    let mut expected66 = Vec::new();
    let mut expected70 = Vec::new();
    let mut expected78 = Vec::new();
    let mut expected80 = Vec::new();
    let mut expected82 = Vec::new();
    let mut expected88 = Vec::new();
    let mut expected95 = Vec::new();
    let mut expected96 = Vec::new();
    let mut expected97 = Vec::new();
    let mut expected100 = Vec::new();
    let mut expected103 = Vec::new();
    let mut expected106 = Vec::new();
    let mut expected134 = Vec::new();
    let mut expected135 = Vec::new();
    let mut expected169 = Vec::new();
    let mut expected177 = Vec::new();

    for bar in SAMPLE_BARS {
        let lag1 = lag(&close_lag1, 1);
        let lag6 = lag(&close_lag6, 6);
        let lag12 = lag(&close_lag12, 12);
        let lag20 = lag(&close_lag20, 20);
        let volume_prev5 = lag(&volume_lag5, 5);

        push_window(&mut high_window6, bar.high, 6);
        push_window(&mut low_window6, bar.low, 6);
        push_window(&mut high_window9, bar.high, 9);
        push_window(&mut low_window9, bar.low, 9);
        push_window(&mut high_window20, bar.high, 20);
        push_window(&mut low_window20, bar.low, 20);
        push_window(&mut close_window6, bar.close, 6);
        push_window(&mut amount_window6, bar.amount, 6);
        push_window(&mut amount_window20, bar.amount, 20);
        push_window(&mut volume_window10, bar.volume, 10);
        push_window(&mut volume_window20, bar.volume, 20);

        let stochastic9 =
            ((bar.close - rolling_min(&low_window9)) / (rolling_max(&high_window9) - rolling_min(&low_window9))) * 100.0;
        let ema28_a = ema_step(&mut ema28_first, stochastic9, 5);
        expected28.push((ema28_a * 3.0) - (ema_step(&mut ema28_second, ema28_a, 5) * 2.0));
        expected29.push(((bar.close - lag6) * bar.volume) / lag6);
        push_window(
            &mut expr60_window20,
            bar.volume * (((bar.close - bar.low) - (bar.high - bar.close)) / (bar.high - bar.low)),
            20,
        );
        expected60.push(rolling_sum(&expr60_window20));
        expected65.push(rolling_mean(&close_window6) / bar.close);
        let mean6 = rolling_mean(&close_window6);
        expected66.push((bar.close - mean6) / mean6);
        expected70.push(rolling_std(&amount_window6));

        let typical = (bar.high + bar.low + bar.close) / 3.0;
        push_window(&mut typical_window12, typical, 12);
        let mean12 = rolling_mean(&typical_window12);
        push_window(&mut typical_dev_window12, (bar.close - mean12).abs(), 12);
        expected78.push((typical - mean12) / (0.015 * rolling_mean(&typical_dev_window12)));

        expected80.push(((bar.volume - volume_prev5) / volume_prev5) * 100.0);
        let stochastic6 =
            ((rolling_max(&high_window6) - bar.close) / (rolling_max(&high_window6) - rolling_min(&low_window6))) * 100.0;
        expected82.push(ema_step(&mut ema82_state, stochastic6, 39));
        expected88.push(((bar.close - lag20) / lag20) * 100.0);
        expected95.push(rolling_std(&amount_window20));

        let ema96_a = ema_step(&mut ema96_first, stochastic9, 5);
        expected96.push(ema_step(&mut ema96_second, ema96_a, 5));
        expected97.push(rolling_std(&volume_window10));
        expected100.push(rolling_std(&volume_window20));
        expected103.push(((19.0 - rolling_argmin(&low_window20)) / 20.0) * 100.0);
        expected106.push(bar.close - lag20);
        expected134.push(((bar.close - lag12) / lag12) * bar.volume);

        let ratio = bar.close / lag20;
        expected135.push(ema_step(&mut ema135_state, lag(&ratio_lag1, 1), 39));
        push_window(&mut ratio_lag1, ratio, 1);

        let smooth = ema_step(&mut ema169_inner, bar.close - lag1, 17);
        let delayed = lag(&smooth_lag1, 1);
        push_window(&mut delayed_window12, delayed, 12);
        push_window(&mut delayed_window26, delayed, 26);
        expected169.push(ema_step(
            &mut ema169_outer,
            rolling_mean(&delayed_window12) - rolling_mean(&delayed_window26),
            19,
        ));
        if smooth_lag1.len() == 1 {
            smooth_lag1.pop_front();
        }
        smooth_lag1.push_back(smooth);
        expected177.push(((19.0 - rolling_argmax(&high_window20)) / 20.0) * 100.0);

        if close_lag1.len() == 1 {
            close_lag1.pop_front();
        }
        close_lag1.push_back(bar.close);
        if close_lag6.len() == 6 {
            close_lag6.pop_front();
        }
        close_lag6.push_back(bar.close);
        if close_lag12.len() == 12 {
            close_lag12.pop_front();
        }
        close_lag12.push_back(bar.close);
        if close_lag20.len() == 20 {
            close_lag20.pop_front();
        }
        close_lag20.push_back(bar.close);
        if volume_lag5.len() == 5 {
            volume_lag5.pop_front();
        }
        volume_lag5.push_back(bar.volume);
    }

    for (idx, (actual, expected)) in out28.into_iter().zip(expected28).enumerate() {
        assert_close_labeled("alpha191_28", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out29.into_iter().zip(expected29).enumerate() {
        assert_close_labeled("alpha191_29", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out60.into_iter().zip(expected60).enumerate() {
        assert_close_labeled("alpha191_60", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out65.into_iter().zip(expected65).enumerate() {
        assert_close_labeled("alpha191_65", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out66.into_iter().zip(expected66).enumerate() {
        assert_close_labeled("alpha191_66", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out70.into_iter().zip(expected70).enumerate() {
        assert_close_labeled("alpha191_70", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out78.into_iter().zip(expected78).enumerate() {
        assert_close_labeled("alpha191_78", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out80.into_iter().zip(expected80).enumerate() {
        assert_close_labeled("alpha191_80", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out82.into_iter().zip(expected82).enumerate() {
        assert_close_labeled("alpha191_82", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out88.into_iter().zip(expected88).enumerate() {
        assert_close_labeled("alpha191_88", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out95.into_iter().zip(expected95).enumerate() {
        assert_close_labeled("alpha191_95", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out96.into_iter().zip(expected96).enumerate() {
        assert_close_labeled("alpha191_96", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out97.into_iter().zip(expected97).enumerate() {
        assert_close_labeled("alpha191_97", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out100.into_iter().zip(expected100).enumerate() {
        assert_close_labeled("alpha191_100", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out103.into_iter().zip(expected103).enumerate() {
        assert_close_labeled("alpha191_103", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out106.into_iter().zip(expected106).enumerate() {
        assert_close_labeled("alpha191_106", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out134.into_iter().zip(expected134).enumerate() {
        assert_close_labeled("alpha191_134", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out135.into_iter().zip(expected135).enumerate() {
        assert_close_labeled("alpha191_135", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out169.into_iter().zip(expected169).enumerate() {
        assert_close_labeled("alpha191_169", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out177.into_iter().zip(expected177).enumerate() {
        assert_close_labeled("alpha191_177", idx, actual, expected);
    }
}

#[test]
fn alpha191_conditional_modules_run_on_sample_bars() {
    let mut alpha2 = Alpha191_2::new();
    let mut alpha3 = Alpha191_3::new();
    let mut alpha4 = Alpha191_4::new();
    let mut alpha19 = Alpha191_19::new();
    let mut alpha23 = Alpha191_23::new();
    let mut alpha26 = Alpha191_26::new();
    let mut alpha38 = Alpha191_38::new();
    let mut alpha40 = Alpha191_40::new();
    let mut alpha43 = Alpha191_43::new();
    let mut alpha48 = Alpha191_48::new();
    let mut alpha49 = Alpha191_49::new();
    let mut alpha52 = Alpha191_52::new();
    let mut alpha53 = Alpha191_53::new();
    let mut alpha58 = Alpha191_58::new();
    let mut alpha59 = Alpha191_59::new();
    let mut alpha71 = Alpha191_71::new();
    let mut alpha76 = Alpha191_76::new();
    let mut alpha84 = Alpha191_84::new();
    let mut alpha86 = Alpha191_86::new();

    let mut out2 = Vec::new();
    let mut out3 = Vec::new();
    let mut out4 = Vec::new();
    let mut out19 = Vec::new();
    let mut out23 = Vec::new();
    let mut out26 = Vec::new();
    let mut out38 = Vec::new();
    let mut out40 = Vec::new();
    let mut out43 = Vec::new();
    let mut out48 = Vec::new();
    let mut out49 = Vec::new();
    let mut out52 = Vec::new();
    let mut out53 = Vec::new();
    let mut out58 = Vec::new();
    let mut out59 = Vec::new();
    let mut out71 = Vec::new();
    let mut out76 = Vec::new();
    let mut out84 = Vec::new();
    let mut out86 = Vec::new();

    for bar in SAMPLE_BARS {
        out2.push(alpha2.on::<Bar1d>((bar.close, bar.high, bar.low)));
        out3.push(alpha3.on::<Bar1d>((bar.close, bar.low)));
        out4.push(alpha4.on::<Bar1d>((bar.close, bar.volume)));
        out19.push(alpha19.on::<Bar1d>(bar.close));
        out23.push(alpha23.on::<Bar1d>(bar.close));
        out26.push(alpha26.on::<Bar1d>((bar.close, bar.vwap)));
        out38.push(alpha38.on::<Bar1d>(bar.high));
        out40.push(alpha40.on::<Bar1d>((bar.close, bar.volume)));
        out43.push(alpha43.on::<Bar1d>((bar.close, bar.volume)));
        out48.push(alpha48.on::<Bar1d>((bar.close, bar.volume)));
        out49.push(alpha49.on::<Bar1d>((bar.high, bar.low)));
        out52.push(alpha52.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out53.push(alpha53.on::<Bar1d>(bar.close));
        out58.push(alpha58.on::<Bar1d>(bar.close));
        out59.push(alpha59.on::<Bar1d>((bar.close, bar.low, bar.high)));
        out71.push(alpha71.on::<Bar1d>(bar.close));
        out76.push(alpha76.on::<Bar1d>((bar.close, bar.volume)));
        out84.push(alpha84.on::<Bar1d>((bar.close, bar.volume)));
        out86.push(alpha86.on::<Bar1d>(bar.close));
    }

    let mut close_lag1 = VecDeque::new();
    let mut close_lag2 = VecDeque::new();
    let mut close_lag3 = VecDeque::new();
    let mut close_lag5 = VecDeque::new();
    let mut close_lag10 = VecDeque::new();
    let mut close_lag20 = VecDeque::new();
    let mut high_lag1 = VecDeque::new();
    let mut high_lag2 = VecDeque::new();
    let mut low_lag1 = VecDeque::new();
    let mut expr2_lag1 = VecDeque::new();
    let mut close_window2 = VecDeque::new();
    let mut close_window7 = VecDeque::new();
    let mut close_window8 = VecDeque::new();
    let mut close_window20 = VecDeque::new();
    let mut close_window24 = VecDeque::new();
    let mut high_window20 = VecDeque::new();
    let mut volume_window20 = VecDeque::new();
    let mut up_volume_window26 = VecDeque::new();
    let mut down_volume_window26 = VecDeque::new();
    let mut signed_volume_window6 = VecDeque::new();
    let mut signed_volume_window20 = VecDeque::new();
    let mut volume_window5 = VecDeque::new();
    let mut volume_window20_for_ratio = VecDeque::new();
    let mut move_upper_window12 = VecDeque::new();
    let mut move_lower_window12 = VecDeque::new();
    let mut alpha3_window6 = VecDeque::new();
    let mut alpha52_up_window26 = VecDeque::new();
    let mut alpha52_down_window26 = VecDeque::new();
    let mut alpha59_window20 = VecDeque::new();
    let mut count_up12 = VecDeque::new();
    let mut count_up20 = VecDeque::new();
    let mut shock_window20 = VecDeque::new();
    let mut vwap_window230 = VecDeque::new();
    let mut lag5_close_window230 = VecDeque::new();

    let mut ema23_up = None;
    let mut ema23_down = None;

    let mut expected2 = Vec::new();
    let mut expected3 = Vec::new();
    let mut expected4 = Vec::new();
    let mut expected19 = Vec::new();
    let mut expected23 = Vec::new();
    let mut expected26 = Vec::new();
    let mut expected38 = Vec::new();
    let mut expected40 = Vec::new();
    let mut expected43 = Vec::new();
    let mut expected48 = Vec::new();
    let mut expected49 = Vec::new();
    let mut expected52 = Vec::new();
    let mut expected53 = Vec::new();
    let mut expected58 = Vec::new();
    let mut expected59 = Vec::new();
    let mut expected71 = Vec::new();
    let mut expected76 = Vec::new();
    let mut expected84 = Vec::new();
    let mut expected86 = Vec::new();

    for bar in SAMPLE_BARS {
        let prev_close = lag(&close_lag1, 1);
        let prev_close2 = lag(&close_lag2, 2);
        let prev_close3 = lag(&close_lag3, 3);
        let prev_close5 = lag(&close_lag5, 5);
        let prev_close10 = lag(&close_lag10, 10);
        let prev_close20 = lag(&close_lag20, 20);
        let prev_high = lag(&high_lag1, 1);
        let prev_high2 = lag(&high_lag2, 2);
        let prev_low = lag(&low_lag1, 1);

        let expr2 = ((bar.close - bar.low) - (bar.high - bar.close)) / (bar.high - bar.low);
        expected2.push(-(expr2 - lag(&expr2_lag1, 1)));
        push_window(&mut expr2_lag1, expr2, 1);

        let alpha3_value = if bar.close > prev_close {
            bar.close - prev_close.min(bar.low)
        } else if bar.close < prev_close {
            bar.close - prev_close.max(bar.low)
        } else {
            0.0
        };
        push_window(&mut alpha3_window6, alpha3_value, 6);
        expected3.push(rolling_sum(&alpha3_window6));

        push_window(&mut close_window8, bar.close, 8);
        push_window(&mut close_window2, bar.close, 2);
        push_window(&mut volume_window20, bar.volume, 20);
        let avg8 = rolling_mean(&close_window8);
        let avg2 = rolling_mean(&close_window2);
        let std8 = rolling_std(&close_window8);
        expected4.push(if (avg8 + std8) < avg2 {
            -1.0
        } else if avg2 < (avg8 - std8) {
            1.0
        } else if (bar.volume / rolling_mean(&volume_window20)) >= 1.0 {
            1.0
        } else {
            -1.0
        });

        expected19.push(if bar.close < prev_close5 {
            (bar.close - prev_close5) / prev_close5
        } else if bar.close > prev_close5 {
            (bar.close - prev_close5) / bar.close
        } else {
            0.0
        });

        push_window(&mut close_window20, bar.close, 20);
        let std20 = rolling_std(&close_window20);
        let up_std = if bar.close > prev_close { std20 } else { 0.0 };
        let down_std = if bar.close > prev_close { 0.0 } else { std20 };
        let ema_up = ema_step(&mut ema23_up, up_std, 39);
        let ema_down = ema_step(&mut ema23_down, down_std, 39);
        expected23.push((ema_up * 100.0) / (ema_up + ema_down));

        push_window(&mut close_window7, bar.close, 7);
        push_window(&mut vwap_window230, bar.vwap, 230);
        push_window(&mut lag5_close_window230, prev_close5, 230);
        expected26.push((rolling_mean(&close_window7) - bar.close) + rolling_corr(&vwap_window230, &lag5_close_window230));

        push_window(&mut high_window20, bar.high, 20);
        expected38.push(if rolling_mean(&high_window20) < bar.high {
            -(bar.high - prev_high2)
        } else {
            0.0
        });

        push_window(
            &mut up_volume_window26,
            if bar.close > prev_close { bar.volume } else { 0.0 },
            26,
        );
        push_window(
            &mut down_volume_window26,
            if bar.close > prev_close { 0.0 } else { bar.volume },
            26,
        );
        expected40.push((100.0 * rolling_sum(&up_volume_window26)) / rolling_sum(&down_volume_window26));

        let signed_volume = if bar.close > prev_close {
            bar.volume
        } else if bar.close < prev_close {
            -bar.volume
        } else {
            0.0
        };
        push_window(&mut signed_volume_window6, signed_volume, 6);
        push_window(&mut signed_volume_window20, signed_volume, 20);
        expected43.push(rolling_sum(&signed_volume_window6));
        expected84.push(rolling_sum(&signed_volume_window20));

        let step1 = if bar.close > prev_close {
            1.0
        } else if bar.close != prev_close {
            -1.0
        } else {
            0.0
        };
        let step2 = if prev_close > prev_close2 {
            1.0
        } else if prev_close != prev_close2 {
            -1.0
        } else {
            0.0
        };
        let step3 = if prev_close2 > prev_close3 {
            1.0
        } else if prev_close2 != prev_close3 {
            -1.0
        } else {
            0.0
        };
        push_window(&mut volume_window5, bar.volume, 5);
        push_window(&mut volume_window20_for_ratio, bar.volume, 20);
        expected48.push(-(step1 + step2 + step3) * (rolling_sum(&volume_window5) / rolling_sum(&volume_window20_for_ratio)));

        let move_size = (bar.high - prev_high).abs().max((bar.low - prev_low).abs());
        push_window(
            &mut move_upper_window12,
            if (bar.high + bar.low) < (prev_high + prev_low) {
                move_size
            } else {
                0.0
            },
            12,
        );
        push_window(
            &mut move_lower_window12,
            if (bar.high + bar.low) > (prev_high + prev_low) {
                move_size
            } else {
                0.0
            },
            12,
        );
        let upper = rolling_sum(&move_upper_window12);
        let lower = rolling_sum(&move_lower_window12);
        expected49.push(upper / (upper + lower));

        let typical_prev = lag(&close_lag1, 1) + lag(&high_lag1, 1) + lag(&low_lag1, 1);
        push_window(&mut alpha52_up_window26, (bar.high - typical_prev / 3.0).max(0.0), 26);
        push_window(&mut alpha52_down_window26, ((typical_prev / 3.0) - bar.low).max(0.0), 26);
        expected52.push(rolling_sum(&alpha52_up_window26) + rolling_sum(&alpha52_down_window26));

        push_window(
            &mut count_up12,
            if bar.close > prev_close { 1.0 } else { 0.0 },
            12,
        );
        push_window(
            &mut count_up20,
            if bar.close > prev_close { 1.0 } else { 0.0 },
            20,
        );
        expected53.push((rolling_sum(&count_up12) * 100.0) / 12.0);
        expected58.push((rolling_sum(&count_up20) * 100.0) / 20.0);

        let alpha59_value = if bar.close > prev_close {
            bar.close - bar.low.min(prev_close)
        } else if bar.close < prev_close {
            bar.close - bar.high.max(prev_close)
        } else {
            bar.close
        };
        push_window(&mut alpha59_window20, alpha59_value, 20);
        expected59.push(rolling_sum(&alpha59_window20));

        push_window(&mut close_window24, bar.close, 24);
        expected71.push(((bar.close - rolling_mean(&close_window24)) / rolling_mean(&close_window24)) * 100.0);

        let shock = ((bar.close - prev_close) / prev_close).abs() / bar.volume;
        push_window(&mut shock_window20, shock, 20);
        expected76.push(rolling_std(&shock_window20) / rolling_mean(&shock_window20));

        let slope = ((prev_close20 - prev_close10) / 10.0) - ((prev_close10 - bar.close) / 10.0);
        expected86.push(if slope > 0.25 {
            -1.0
        } else if slope < 0.0 {
            1.0
        } else {
            -(bar.close - prev_close)
        });

        push_window(&mut close_lag1, bar.close, 1);
        push_window(&mut close_lag2, bar.close, 2);
        push_window(&mut close_lag3, bar.close, 3);
        push_window(&mut close_lag5, bar.close, 5);
        push_window(&mut close_lag10, bar.close, 10);
        push_window(&mut close_lag20, bar.close, 20);
        push_window(&mut high_lag1, bar.high, 1);
        push_window(&mut high_lag2, bar.high, 2);
        push_window(&mut low_lag1, bar.low, 1);
    }

    for (idx, (actual, expected)) in out2.into_iter().zip(expected2).enumerate() {
        assert_close_labeled("alpha191_2", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out3.into_iter().zip(expected3).enumerate() {
        assert_close_labeled("alpha191_3", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out4.into_iter().zip(expected4).enumerate() {
        assert_close_labeled("alpha191_4", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out19.into_iter().zip(expected19).enumerate() {
        assert_close_labeled("alpha191_19", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out23.into_iter().zip(expected23).enumerate() {
        assert_close_labeled("alpha191_23", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out26.into_iter().zip(expected26).enumerate() {
        assert_close_labeled("alpha191_26", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out38.into_iter().zip(expected38).enumerate() {
        assert_close_labeled("alpha191_38", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out40.into_iter().zip(expected40).enumerate() {
        assert_close_labeled("alpha191_40", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out43.into_iter().zip(expected43).enumerate() {
        assert_close_labeled("alpha191_43", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out48.into_iter().zip(expected48).enumerate() {
        assert_close_labeled("alpha191_48", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out49.into_iter().zip(expected49).enumerate() {
        assert_close_labeled("alpha191_49", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out52.into_iter().zip(expected52).enumerate() {
        assert_close_labeled("alpha191_52", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out53.into_iter().zip(expected53).enumerate() {
        assert_close_labeled("alpha191_53", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out58.into_iter().zip(expected58).enumerate() {
        assert_close_labeled("alpha191_58", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out59.into_iter().zip(expected59).enumerate() {
        assert_close_labeled("alpha191_59", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out71.into_iter().zip(expected71).enumerate() {
        assert_close_labeled("alpha191_71", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out76.into_iter().zip(expected76).enumerate() {
        assert_close_labeled("alpha191_76", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out84.into_iter().zip(expected84).enumerate() {
        assert_close_labeled("alpha191_84", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out86.into_iter().zip(expected86).enumerate() {
        assert_close_labeled("alpha191_86", idx, actual, expected);
    }
}

#[test]
fn alpha191_extended_modules_run_on_sample_bars() {
    let mut alpha102 = Alpha191_102::new();
    let mut alpha110 = Alpha191_110::new();
    let mut alpha112 = Alpha191_112::new();
    let mut alpha129 = Alpha191_129::new();
    let mut alpha139 = Alpha191_139::new();
    let mut alpha144 = Alpha191_144::new();
    let mut alpha152 = Alpha191_152::new();
    let mut alpha154 = Alpha191_154::new();
    let mut alpha159 = Alpha191_159::new();
    let mut alpha160 = Alpha191_160::new();
    let mut alpha161 = Alpha191_161::new();
    let mut alpha162 = Alpha191_162::new();
    let mut alpha167 = Alpha191_167::new();
    let mut alpha172 = Alpha191_172::new();
    let mut alpha174 = Alpha191_174::new();
    let mut alpha175 = Alpha191_175::new();
    let mut alpha186 = Alpha191_186::new();
    let mut alpha187 = Alpha191_187::new();
    let mut alpha190 = Alpha191_190::new();
    let mut alpha191 = Alpha191_191::new();

    let mut out102 = Vec::new();
    let mut out110 = Vec::new();
    let mut out112 = Vec::new();
    let mut out129 = Vec::new();
    let mut out139 = Vec::new();
    let mut out144 = Vec::new();
    let mut out152 = Vec::new();
    let mut out154 = Vec::new();
    let mut out159 = Vec::new();
    let mut out160 = Vec::new();
    let mut out161 = Vec::new();
    let mut out162 = Vec::new();
    let mut out167 = Vec::new();
    let mut out172 = Vec::new();
    let mut out174 = Vec::new();
    let mut out175 = Vec::new();
    let mut out186 = Vec::new();
    let mut out187 = Vec::new();
    let mut out190 = Vec::new();
    let mut out191 = Vec::new();

    for bar in SAMPLE_BARS {
        out102.push(alpha102.on::<Bar1d>(bar.volume));
        out110.push(alpha110.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out112.push(alpha112.on::<Bar1d>(bar.close));
        out129.push(alpha129.on::<Bar1d>(bar.close));
        out139.push(alpha139.on::<Bar1d>((bar.open, bar.volume)));
        out144.push(alpha144.on::<Bar1d>((bar.close, bar.amount)));
        out152.push(alpha152.on::<Bar1d>(bar.close));
        out154.push(alpha154.on::<Bar1d>((bar.vwap, bar.volume)));
        out159.push(alpha159.on::<Bar1d>((bar.close, bar.high, bar.low)));
        out160.push(alpha160.on::<Bar1d>(bar.close));
        out161.push(alpha161.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out162.push(alpha162.on::<Bar1d>(bar.close));
        out167.push(alpha167.on::<Bar1d>(bar.close));
        out172.push(alpha172.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out174.push(alpha174.on::<Bar1d>(bar.close));
        out175.push(alpha175.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out186.push(alpha186.on::<Bar1d>((bar.high, bar.low, bar.close)));
        out187.push(alpha187.on::<Bar1d>((bar.open, bar.high)));
        out190.push(alpha190.on::<Bar1d>(bar.close));
        out191.push(alpha191.on::<Bar1d>((bar.volume, bar.low, bar.high, bar.close)));
    }

    let mut close_lag1 = VecDeque::new();
    let mut close_lag9 = VecDeque::new();
    let mut close_lag19 = VecDeque::new();
    let mut high_lag1 = VecDeque::new();
    let mut low_lag1 = VecDeque::new();
    let mut open_lag1 = VecDeque::new();
    let mut volume_lag1 = VecDeque::new();
    let mut open_window10 = VecDeque::new();
    let mut volume_window10 = VecDeque::new();
    let mut volume_window20 = VecDeque::new();
    let mut volume_mean20_window5 = VecDeque::new();
    let mut volume_window180 = VecDeque::new();
    let mut vwap_window16 = VecDeque::new();
    let mut vwap_window18 = VecDeque::new();
    let mut volume_mean180_window18 = VecDeque::new();
    let mut close_window20 = VecDeque::new();
    let mut tr_window12 = VecDeque::new();
    let mut tr_window6 = VecDeque::new();
    let mut pos_move_window20 = VecDeque::new();
    let mut neg_move_window20 = VecDeque::new();
    let mut alpha112_up_window12 = VecDeque::new();
    let mut alpha112_down_window12 = VecDeque::new();
    let mut neg_abs_delta_window12 = VecDeque::new();
    let mut alpha144_sum_window20 = VecDeque::new();
    let mut alpha144_count_window20 = VecDeque::new();
    let mut low_cap_window6 = VecDeque::new();
    let mut high_cap_window6 = VecDeque::new();
    let mut alpha159_low_cap_window12 = VecDeque::new();
    let mut alpha159_high_cap_window12 = VecDeque::new();
    let mut low_cap_window24 = VecDeque::new();
    let mut high_cap_window24 = VecDeque::new();
    let mut ratio152_lag1 = VecDeque::new();
    let mut base152_lag1 = VecDeque::new();
    let mut delayed152_window12 = VecDeque::new();
    let mut delayed152_window26 = VecDeque::new();
    let mut ratio162_window12 = VecDeque::new();
    let mut alpha190_gt_count = VecDeque::new();
    let mut alpha190_lt_count = VecDeque::new();
    let mut alpha190_gt_sum = VecDeque::new();
    let mut alpha190_lt_sum = VecDeque::new();
    let mut tr_window14 = VecDeque::new();
    let mut plus_window14 = VecDeque::new();
    let mut minus_window14 = VecDeque::new();
    let mut alpha187_window20 = VecDeque::new();
    let mut low_window5 = VecDeque::new();

    let mut ema102_up = None;
    let mut ema102_abs = None;
    let mut ema152_base = None;
    let mut ema152_outer = None;
    let mut ema160_state = None;
    let mut ema162_up = None;
    let mut ema162_abs = None;
    let mut ema174_state = None;

    let mut core172_window6 = VecDeque::new();
    let mut core186_window6 = VecDeque::new();
    let mut mean186_lag6 = VecDeque::new();

    let mut expected102 = Vec::new();
    let mut expected110 = Vec::new();
    let mut expected112 = Vec::new();
    let mut expected129 = Vec::new();
    let mut expected139 = Vec::new();
    let mut expected144 = Vec::new();
    let mut expected152 = Vec::new();
    let mut expected154 = Vec::new();
    let mut expected159 = Vec::new();
    let mut expected160 = Vec::new();
    let mut expected161 = Vec::new();
    let mut expected162 = Vec::new();
    let mut expected167 = Vec::new();
    let mut expected172 = Vec::new();
    let mut expected174 = Vec::new();
    let mut expected175 = Vec::new();
    let mut expected186 = Vec::new();
    let mut expected187 = Vec::new();
    let mut expected190 = Vec::new();
    let mut expected191 = Vec::new();

    for bar in SAMPLE_BARS {
        let prev_close = lag(&close_lag1, 1);
        let prev_close9 = lag(&close_lag9, 9);
        let prev_close19 = lag(&close_lag19, 19);
        let prev_high = lag(&high_lag1, 1);
        let prev_low = lag(&low_lag1, 1);
        let prev_open = lag(&open_lag1, 1);
        let prev_volume = lag(&volume_lag1, 1);

        let delta_volume = bar.volume - prev_volume;
        expected102.push(
            (ema_step(&mut ema102_up, delta_volume.max(0.0), 11)
                / ema_step(&mut ema102_abs, delta_volume.abs(), 11))
                * 100.0,
        );

        let up_move = (bar.high - prev_close).max(0.0);
        let down_move = (prev_close - bar.low).max(0.0);
        push_window(&mut pos_move_window20, up_move, 20);
        push_window(&mut neg_move_window20, down_move, 20);
        expected110.push((rolling_sum(&pos_move_window20) / rolling_sum(&neg_move_window20)) * 100.0);

        let delta_close = bar.close - prev_close;
        push_window(
            &mut alpha112_up_window12,
            if delta_close > 0.0 { delta_close } else { 0.0 },
            12,
        );
        push_window(
            &mut alpha112_down_window12,
            if delta_close < 0.0 { delta_close.abs() } else { 0.0 },
            12,
        );
        let up12 = rolling_sum(&alpha112_up_window12);
        let down12 = rolling_sum(&alpha112_down_window12);
        expected112.push(((up12 - down12) / (up12 + down12)) * 100.0);

        push_window(
            &mut neg_abs_delta_window12,
            if delta_close < 0.0 { delta_close.abs() } else { 0.0 },
            12,
        );
        expected129.push(rolling_sum(&neg_abs_delta_window12));

        push_window(&mut open_window10, bar.open, 10);
        push_window(&mut volume_window10, bar.volume, 10);
        push_window(&mut volume_window20, bar.volume, 20);
        expected139.push(-rolling_corr(&open_window10, &volume_window10));

        let ret1 = (bar.close - prev_close) / prev_close;
        let alpha144_cond = bar.close < prev_close;
        push_window(
            &mut alpha144_sum_window20,
            if alpha144_cond { ret1.abs() / bar.amount } else { 0.0 },
            20,
        );
        push_window(
            &mut alpha144_count_window20,
            if alpha144_cond { 1.0 } else { 0.0 },
            20,
        );
        expected144.push(rolling_sum(&alpha144_sum_window20) / rolling_sum(&alpha144_count_window20));

        let ratio152 = bar.close / prev_close9;
        let lagged_ratio152 = lag(&ratio152_lag1, 1);
        let base152 = ema_step(&mut ema152_base, lagged_ratio152, 17);
        push_window(&mut ratio152_lag1, ratio152, 1);
        let delayed152 = lag(&base152_lag1, 1);
        push_window(&mut base152_lag1, base152, 1);
        push_window(&mut delayed152_window12, delayed152, 12);
        push_window(&mut delayed152_window26, delayed152, 26);
        expected152.push(ema_step(
            &mut ema152_outer,
            rolling_mean(&delayed152_window12) - rolling_mean(&delayed152_window26),
            17,
        ));

        push_window(&mut vwap_window16, bar.vwap, 16);
        push_window(&mut volume_window180, bar.volume, 180);
        let mean180 = rolling_mean(&volume_window180);
        push_window(&mut vwap_window18, bar.vwap, 18);
        push_window(&mut volume_mean180_window18, mean180, 18);
        expected154.push((bar.vwap - rolling_min(&vwap_window16)) < rolling_corr(&vwap_window18, &volume_mean180_window18));

        let low_cap = bar.low.min(prev_close);
        let high_cap = bar.high.max(prev_close);
        push_window(&mut low_cap_window6, low_cap, 6);
        push_window(&mut high_cap_window6, high_cap, 6);
        push_window(&mut alpha159_low_cap_window12, low_cap, 12);
        push_window(&mut alpha159_high_cap_window12, high_cap, 12);
        push_window(&mut low_cap_window24, low_cap, 24);
        push_window(&mut high_cap_window24, high_cap, 24);
        let x = ((bar.close - rolling_sum(&low_cap_window6))
            / (rolling_sum(&high_cap_window6) - rolling_sum(&low_cap_window6)))
            * (12.0 * 24.0);
        let y = ((bar.close - rolling_sum(&alpha159_low_cap_window12))
            / (rolling_sum(&alpha159_high_cap_window12) - rolling_sum(&alpha159_low_cap_window12)))
            * (6.0 * 24.0);
        let z = ((bar.close - rolling_sum(&low_cap_window24))
            / (rolling_sum(&high_cap_window24) - rolling_sum(&low_cap_window24)))
            * (6.0 * 12.0);
        expected159.push(((x + y + z) * 100.0) / 504.0);

        push_window(&mut close_window20, bar.close, 20);
        let std20 = rolling_std(&close_window20);
        expected160.push(ema_step(
            &mut ema160_state,
            if bar.close <= prev_close { std20 } else { 0.0 },
            39,
        ));

        let tr = (bar.high - bar.low)
            .max((prev_close - bar.high).abs())
            .max((prev_close - bar.low).abs());
        push_window(&mut tr_window12, tr, 12);
        push_window(&mut tr_window6, tr, 6);
        push_window(&mut tr_window14, tr, 14);
        expected161.push(rolling_mean(&tr_window12));
        expected175.push(rolling_mean(&tr_window6));

        let ratio162 = (ema_step(&mut ema162_up, delta_close.max(0.0), 23)
            / ema_step(&mut ema162_abs, delta_close.abs(), 23))
            * 100.0;
        push_window(&mut ratio162_window12, ratio162, 12);
        expected162.push((ratio162 - rolling_min(&ratio162_window12)) / (rolling_max(&ratio162_window12) - rolling_min(&ratio162_window12)));
        expected167.push(rolling_sum(&alpha112_up_window12));

        let hd = bar.high - prev_high;
        let ld = prev_low - bar.low;
        let sum_tr14 = rolling_sum(&tr_window14);
        let plus = if ld > 0.0 && ld > hd { ld } else { 0.0 };
        let minus = if hd > 0.0 && hd > ld { hd } else { 0.0 };
        push_window(&mut plus_window14, plus, 14);
        push_window(&mut minus_window14, minus, 14);
        let plus_ratio = (rolling_sum(&plus_window14) * 100.0) / sum_tr14;
        let minus_ratio = (rolling_sum(&minus_window14) * 100.0) / sum_tr14;
        let core = (plus_ratio - minus_ratio).abs() / (plus_ratio + minus_ratio) * 100.0;
        push_window(&mut core172_window6, core, 6);
        push_window(&mut core186_window6, core, 6);
        expected172.push(rolling_mean(&core172_window6));
        let mean186 = rolling_mean(&core186_window6);
        expected186.push((mean186 + lag(&mean186_lag6, 6)) / 2.0);
        push_window(&mut mean186_lag6, mean186, 6);

        expected174.push(ema_step(
            &mut ema174_state,
            if bar.close > prev_close { std20 } else { 0.0 },
            39,
        ));

        push_window(
            &mut alpha187_window20,
            if bar.open <= prev_open {
                0.0
            } else {
                (bar.high - bar.open).max(bar.open - prev_open)
            },
            20,
        );
        expected187.push(rolling_sum(&alpha187_window20));

        let benchmark = (bar.close / prev_close19).powf(1.0 / 20.0) - 1.0;
        let diff_sq = (ret1 - benchmark).powi(2);
        push_window(&mut alpha190_gt_count, if ret1 > benchmark { 1.0 } else { 0.0 }, 20);
        push_window(&mut alpha190_lt_count, if ret1 < benchmark { 1.0 } else { 0.0 }, 20);
        push_window(&mut alpha190_gt_sum, if ret1 > benchmark { diff_sq } else { 0.0 }, 20);
        push_window(&mut alpha190_lt_sum, if ret1 < benchmark { diff_sq } else { 0.0 }, 20);
        expected190.push((((rolling_sum(&alpha190_gt_count) - 1.0) * rolling_sum(&alpha190_lt_sum))
            / (rolling_sum(&alpha190_lt_count) * rolling_sum(&alpha190_gt_sum)))
            .ln());

        let mean20_volume = rolling_mean(&volume_window20);
        push_window(&mut volume_mean20_window5, mean20_volume, 5);
        push_window(&mut low_window5, bar.low, 5);
        expected191.push(rolling_corr(&volume_mean20_window5, &low_window5) + ((bar.high + bar.low) * 0.5) - bar.close);

        push_window(&mut close_lag1, bar.close, 1);
        push_window(&mut close_lag9, bar.close, 9);
        push_window(&mut close_lag19, bar.close, 19);
        push_window(&mut high_lag1, bar.high, 1);
        push_window(&mut low_lag1, bar.low, 1);
        push_window(&mut open_lag1, bar.open, 1);
        push_window(&mut volume_lag1, bar.volume, 1);
    }

    for (idx, (actual, expected)) in out102.into_iter().zip(expected102).enumerate() {
        assert_close_labeled("alpha191_102", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out110.into_iter().zip(expected110).enumerate() {
        assert_close_labeled("alpha191_110", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out112.into_iter().zip(expected112).enumerate() {
        assert_close_labeled("alpha191_112", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out129.into_iter().zip(expected129).enumerate() {
        assert_close_labeled("alpha191_129", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out139.into_iter().zip(expected139).enumerate() {
        assert_close_labeled("alpha191_139", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out144.into_iter().zip(expected144).enumerate() {
        assert_close_labeled("alpha191_144", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out152.into_iter().zip(expected152).enumerate() {
        assert_close_labeled("alpha191_152", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out154.into_iter().zip(expected154).enumerate() {
        assert_bool_labeled("alpha191_154", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out159.into_iter().zip(expected159).enumerate() {
        assert_close_labeled("alpha191_159", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out160.into_iter().zip(expected160).enumerate() {
        assert_close_labeled("alpha191_160", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out161.into_iter().zip(expected161).enumerate() {
        assert_close_labeled("alpha191_161", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out162.into_iter().zip(expected162).enumerate() {
        assert_close_labeled("alpha191_162", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out167.into_iter().zip(expected167).enumerate() {
        assert_close_labeled("alpha191_167", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out172.into_iter().zip(expected172).enumerate() {
        assert_close_labeled("alpha191_172", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out174.into_iter().zip(expected174).enumerate() {
        assert_close_labeled("alpha191_174", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out175.into_iter().zip(expected175).enumerate() {
        assert_close_labeled("alpha191_175", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out186.into_iter().zip(expected186).enumerate() {
        assert_close_labeled("alpha191_186", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out187.into_iter().zip(expected187).enumerate() {
        assert_close_labeled("alpha191_187", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out190.into_iter().zip(expected190).enumerate() {
        assert_close_labeled("alpha191_190", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out191.into_iter().zip(expected191).enumerate() {
        assert_close_labeled("alpha191_191", idx, actual, expected);
    }
}

fn push_window(window: &mut VecDeque<f64>, value: f64, size: usize) {
    if window.len() == size {
        window.pop_front();
    }
    window.push_back(value);
}

fn rolling_mean(window: &VecDeque<f64>) -> f64 {
    window.iter().sum::<f64>() / window.len() as f64
}

fn rolling_sum(window: &VecDeque<f64>) -> f64 {
    window.iter().sum::<f64>()
}

fn rolling_std(window: &VecDeque<f64>) -> f64 {
    if window.len() < 2 {
        return f64::NAN;
    }
    let mean = rolling_mean(window);
    let variance = window
        .iter()
        .map(|value| {
            let delta = *value - mean;
            delta * delta
        })
        .sum::<f64>()
        / (window.len() as f64 - 1.0);
    variance.sqrt()
}

fn rolling_min(window: &VecDeque<f64>) -> f64 {
    let mut values = window.iter().copied();
    let mut best = values.next().unwrap();
    for value in values {
        match value.partial_cmp(&best) {
            Some(std::cmp::Ordering::Less) => best = value,
            Some(_) => {}
            None => return value,
        }
    }
    best
}

fn rolling_max(window: &VecDeque<f64>) -> f64 {
    let mut values = window.iter().copied();
    let mut best = values.next().unwrap();
    for value in values {
        match value.partial_cmp(&best) {
            Some(std::cmp::Ordering::Greater) => best = value,
            Some(_) => {}
            None => return value,
        }
    }
    best
}

fn rolling_corr(xs: &VecDeque<f64>, ys: &VecDeque<f64>) -> f64 {
    if xs.len() != ys.len() || xs.len() < 2 {
        return f64::NAN;
    }
    if xs.iter().any(|value| value.is_nan()) || ys.iter().any(|value| value.is_nan()) {
        return f64::NAN;
    }
    let mean_x = xs.iter().sum::<f64>() / xs.len() as f64;
    let mean_y = ys.iter().sum::<f64>() / ys.len() as f64;
    let cov = xs
        .iter()
        .zip(ys.iter())
        .map(|(x, y)| (*x - mean_x) * (*y - mean_y))
        .sum::<f64>()
        / (xs.len() as f64 - 1.0);
    let std_x = rolling_std(xs);
    let std_y = rolling_std(ys);
    cov / (std_x * std_y)
}

fn rolling_argmin(window: &VecDeque<f64>) -> f64 {
    let mut best = None::<f64>;
    let mut best_pos = 0usize;
    for (pos, value) in window.iter().rev().enumerate() {
        if best.map(|current| *value <= current).unwrap_or(true) {
            best = Some(*value);
            best_pos = pos;
        }
    }
    best_pos as f64
}

fn rolling_argmax(window: &VecDeque<f64>) -> f64 {
    let mut best = None::<f64>;
    let mut best_pos = 0usize;
    for (pos, value) in window.iter().rev().enumerate() {
        if best.map(|current| *value >= current).unwrap_or(true) {
            best = Some(*value);
            best_pos = pos;
        }
    }
    best_pos as f64
}

fn ema_step(state: &mut Option<f64>, value: f64, period: usize) -> f64 {
    let alpha = 2.0 / (period as f64 + 1.0);
    let out = match *state {
        Some(prev) => (alpha * value) + ((1.0 - alpha) * prev),
        None => value,
    };
    *state = Some(out);
    out
}

fn assert_close_labeled(label: &str, idx: usize, actual: f64, expected: f64) {
    if actual.is_nan() && expected.is_nan() {
        return;
    }
    let result = std::panic::catch_unwind(|| assert_close(actual, expected));
    if result.is_err() {
        panic!("{label}[{idx}] expected {expected}, got {actual}");
    }
}

fn assert_bool_labeled(label: &str, idx: usize, actual: bool, expected: bool) {
    assert_eq!(actual, expected, "{label}[{idx}] expected {expected}, got {actual}");
}

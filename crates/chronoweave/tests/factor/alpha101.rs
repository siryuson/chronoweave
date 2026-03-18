use std::collections::VecDeque;

use chronoweave::*;

use super::{assert_close, Bar1d, FactorFamily, FactorSpec, FactorSupport, SAMPLE_BARS};

const CURRENT_DSL_IDS: &[u16] = &[6, 7, 9, 12, 21, 23, 24, 26, 35, 41, 43, 46, 49, 51, 53, 54, 84, 101];
const PLANNED_V02_IDS: &[u16] = &[];
const NEEDS_V03_IDS: &[u16] = &[];

#[module(name = "Alpha101_6")]
fn alpha101_006(open: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    -ts_corr::<10>(open, volume)
}

#[module(name = "Alpha101_7")]
fn alpha101_007(volume: Stream<f64, Bar1d>, close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let signal = (-ts_rank::<60>(abs(delta::<7>(close)))) * sign(delta::<7>(close));
    select(volume > ts_mean::<20>(volume), signal, -1.0)
}

#[module(name = "Alpha101_9")]
fn alpha101_009(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let delta1 = delta::<1>(close);
    let keep = (ts_min::<5>(delta1) > 0.0) | (ts_max::<5>(delta1) < 0.0);
    select(keep, delta1, -delta1)
}

#[module(name = "Alpha101_12")]
fn alpha101_012(
    volume: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    sign(delta::<1>(volume)) * (-delta::<1>(close))
}

#[module(name = "Alpha101_21")]
fn alpha101_021(close: Stream<f64, Bar1d>, volume: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let avg8 = ts_mean::<8>(close);
    let avg2 = ts_mean::<2>(close);
    let std8 = ts_std::<8>(close);
    select(
        (avg8 + std8) < avg2,
        -1.0,
        select(avg2 < (avg8 - std8), 1.0, select((volume / ts_mean::<20>(volume)) >= 1.0, 1.0, -1.0)),
    )
}

#[module(name = "Alpha101_23")]
fn alpha101_023(high: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    select(ts_mean::<20>(high) < high, -delta::<2>(high), 0.0)
}

#[module(name = "Alpha101_24")]
fn alpha101_024(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let long_term = delta::<100>(ts_mean::<100>(close)) / lag::<100>(close);
    select(long_term <= 0.05, -(close - ts_min::<100>(close)), -delta::<3>(close))
}

#[module(name = "Alpha101_26")]
fn alpha101_026(volume: Stream<f64, Bar1d>, high: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    -ts_max::<3>(ts_corr::<5>(ts_rank::<5>(volume), ts_rank::<5>(high)))
}

#[module(name = "Alpha101_41")]
fn alpha101_041(
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
    vwap: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    sqrt(high * low) - vwap
}

#[module(name = "Alpha101_35")]
fn alpha101_035(
    volume: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (ts_rank::<32>(volume) * (1.0 - ts_rank::<16>(close + high - low)))
        * (1.0 - ts_rank::<32>(returns::<1>(close)))
}

#[module(name = "Alpha101_43")]
fn alpha101_043(
    volume: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    ts_rank::<20>(volume / ts_mean::<20>(volume)) * ts_rank::<8>(-delta::<7>(close))
}

#[module(name = "Alpha101_46")]
fn alpha101_046(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let slope = ((lag::<20>(close) - lag::<10>(close)) / 10.0) - ((lag::<10>(close) - close) / 10.0);
    select(slope > 0.25, -1.0, select(slope < 0.0, 1.0, -delta::<1>(close)))
}

#[module(name = "Alpha101_49")]
fn alpha101_049(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let slope = ((lag::<20>(close) - lag::<10>(close)) / 10.0) - ((lag::<10>(close) - close) / 10.0);
    select(slope < -0.1, 1.0, -delta::<1>(close))
}

#[module(name = "Alpha101_51")]
fn alpha101_051(close: Stream<f64, Bar1d>) -> Stream<f64, Bar1d> {
    let slope = ((lag::<20>(close) - lag::<10>(close)) / 10.0) - ((lag::<10>(close) - close) / 10.0);
    select(slope < -0.05, 1.0, -delta::<1>(close))
}

#[module(name = "Alpha101_53")]
fn alpha101_053(
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    -delta::<9>(((close - low) - (high - close)) / (close - low))
}

#[module(name = "Alpha101_54")]
fn alpha101_054(
    low: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    open: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (-1.0 * ((low - close) * pow(open, 5.0))) / ((low - high) * pow(close, 5.0))
}

#[module(name = "Alpha101_84")]
fn alpha101_084(
    vwap: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    pow(ts_rank::<21>(vwap - ts_max::<15>(vwap)), delta::<5>(close))
}

#[module(name = "Alpha101_101")]
fn alpha101_101(
    open: Stream<f64, Bar1d>,
    close: Stream<f64, Bar1d>,
    high: Stream<f64, Bar1d>,
    low: Stream<f64, Bar1d>,
) -> Stream<f64, Bar1d> {
    (close - open) / (high - low)
}

pub fn specs() -> Vec<FactorSpec> {
    (1..=101)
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
                6 => Some("Alpha101_6"),
                7 => Some("Alpha101_7"),
                9 => Some("Alpha101_9"),
                12 => Some("Alpha101_12"),
                21 => Some("Alpha101_21"),
                23 => Some("Alpha101_23"),
                24 => Some("Alpha101_24"),
                26 => Some("Alpha101_26"),
                35 => Some("Alpha101_35"),
                41 => Some("Alpha101_41"),
                43 => Some("Alpha101_43"),
                46 => Some("Alpha101_46"),
                49 => Some("Alpha101_49"),
                51 => Some("Alpha101_51"),
                53 => Some("Alpha101_53"),
                54 => Some("Alpha101_54"),
                84 => Some("Alpha101_84"),
                101 => Some("Alpha101_101"),
                _ => None,
            };

            FactorSpec::new(FactorFamily::Alpha101, id, support, module_name)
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
fn alpha101_registry_covers_all_ids() {
    let specs = specs();
    assert_eq!(specs.len(), 101);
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
        101 - CURRENT_DSL_IDS.len() - PLANNED_V02_IDS.len() - NEEDS_V03_IDS.len()
    );
}

#[test]
fn alpha101_implemented_modules_run_on_sample_bars() {
    let mut alpha6 = Alpha101_6::new();
    let mut alpha7 = Alpha101_7::new();
    let mut alpha9 = Alpha101_9::new();
    let mut alpha12 = Alpha101_12::new();
    let mut alpha21 = Alpha101_21::new();
    let mut alpha23 = Alpha101_23::new();
    let mut alpha24 = Alpha101_24::new();
    let mut alpha26 = Alpha101_26::new();
    let mut alpha35 = Alpha101_35::new();
    let mut alpha41 = Alpha101_41::new();
    let mut alpha43 = Alpha101_43::new();
    let mut alpha46 = Alpha101_46::new();
    let mut alpha49 = Alpha101_49::new();
    let mut alpha51 = Alpha101_51::new();
    let mut alpha53 = Alpha101_53::new();
    let mut alpha54 = Alpha101_54::new();
    let mut alpha84 = Alpha101_84::new();
    let mut alpha101 = Alpha101_101::new();

    let mut out6 = Vec::new();
    let mut out7 = Vec::new();
    let mut out9 = Vec::new();
    let mut out12 = Vec::new();
    let mut out21 = Vec::new();
    let mut out23 = Vec::new();
    let mut out24 = Vec::new();
    let mut out26 = Vec::new();
    let mut out35 = Vec::new();
    let mut out41 = Vec::new();
    let mut out43 = Vec::new();
    let mut out46 = Vec::new();
    let mut out49 = Vec::new();
    let mut out51 = Vec::new();
    let mut out53 = Vec::new();
    let mut out54 = Vec::new();
    let mut out84 = Vec::new();
    let mut out101 = Vec::new();

    for bar in SAMPLE_BARS {
        out6.push(alpha6.on::<Bar1d>((bar.open, bar.volume)));
        out7.push(alpha7.on::<Bar1d>((bar.volume, bar.close)));
        out9.push(alpha9.on::<Bar1d>(bar.close));
        out12.push(alpha12.on::<Bar1d>((bar.volume, bar.close)));
        out21.push(alpha21.on::<Bar1d>((bar.close, bar.volume)));
        out23.push(alpha23.on::<Bar1d>(bar.high));
        out24.push(alpha24.on::<Bar1d>(bar.close));
        out26.push(alpha26.on::<Bar1d>((bar.volume, bar.high)));
        out35.push(alpha35.on::<Bar1d>((bar.volume, bar.close, bar.high, bar.low)));
        out41.push(alpha41.on::<Bar1d>((bar.high, bar.low, bar.vwap)));
        out43.push(alpha43.on::<Bar1d>((bar.volume, bar.close)));
        out46.push(alpha46.on::<Bar1d>(bar.close));
        out49.push(alpha49.on::<Bar1d>(bar.close));
        out51.push(alpha51.on::<Bar1d>(bar.close));
        out53.push(alpha53.on::<Bar1d>((bar.close, bar.high, bar.low)));
        out54.push(alpha54.on::<Bar1d>((bar.low, bar.close, bar.open, bar.high)));
        out84.push(alpha84.on::<Bar1d>((bar.vwap, bar.close)));
        out101.push(alpha101.on::<Bar1d>((bar.open, bar.close, bar.high, bar.low)));
    }

    let mut open_window10 = VecDeque::new();
    let mut volume_window10 = VecDeque::new();
    let mut volume_window20 = VecDeque::new();
    let mut close_delta_window5 = VecDeque::new();
    let mut close_delta_abs_window60 = VecDeque::new();
    let mut high_window20 = VecDeque::new();
    let mut close_window2 = VecDeque::new();
    let mut close_window8 = VecDeque::new();
    let mut close_window100 = VecDeque::new();
    let mut close_mean100_lag100 = VecDeque::new();
    let mut close_window100_min = VecDeque::new();
    let mut volume_rank_window5 = VecDeque::new();
    let mut high_rank_window5 = VecDeque::new();
    let mut corr_input_window5_x = VecDeque::new();
    let mut corr_input_window5_y = VecDeque::new();
    let mut corr_window3 = VecDeque::new();
    let mut volume_lag1 = VecDeque::new();
    let mut close_lag1 = VecDeque::new();
    let mut close_lag3 = VecDeque::new();
    let mut close_lag5 = VecDeque::new();
    let mut close_lag7 = VecDeque::new();
    let mut close_lag10 = VecDeque::new();
    let mut close_lag20 = VecDeque::new();
    let mut high_lag2 = VecDeque::new();
    let mut expr_lag9 = VecDeque::new();
    let mut return_window = VecDeque::new();
    let mut volume_rank_window = VecDeque::new();
    let mut volume_mean_window = VecDeque::new();
    let mut price_shape_window = VecDeque::new();
    let mut volume_ratio_window = VecDeque::new();
    let mut neg_delta7_window = VecDeque::new();
    let mut vwap_window = VecDeque::new();
    let mut vwap_rank_input_window = VecDeque::new();

    let mut expected6 = Vec::new();
    let mut expected7 = Vec::new();
    let mut expected9 = Vec::new();
    let mut expected12 = Vec::new();
    let mut expected21 = Vec::new();
    let mut expected23 = Vec::new();
    let mut expected24 = Vec::new();
    let mut expected26 = Vec::new();
    let mut expected35 = Vec::new();
    let mut expected41 = Vec::new();
    let mut expected43 = Vec::new();
    let mut expected46 = Vec::new();
    let mut expected49 = Vec::new();
    let mut expected51 = Vec::new();
    let mut expected53 = Vec::new();
    let mut expected54 = Vec::new();
    let mut expected84 = Vec::new();
    let mut expected101 = Vec::new();

    for bar in SAMPLE_BARS {
        let close_prev3 = lag(&close_lag3, 3);
        let volume_prev = lag(&volume_lag1, 1);
        let close_prev = lag(&close_lag1, 1);
        let close_prev5 = lag(&close_lag5, 5);
        let close_prev7 = lag(&close_lag7, 7);
        let close_prev10 = lag(&close_lag10, 10);
        let close_prev20 = lag(&close_lag20, 20);
        let high_prev2 = lag(&high_lag2, 2);

        push_window(&mut open_window10, bar.open, 10);
        push_window(&mut volume_window10, bar.volume, 10);
        expected6.push(-rolling_corr(&open_window10, &volume_window10));

        let delta7 = bar.close - close_prev7;
        push_window(&mut volume_window20, bar.volume, 20);
        push_window(&mut close_delta_abs_window60, delta7.abs(), 60);
        let signal7 = -rolling_rank(&close_delta_abs_window60) * signum(delta7);
        expected7.push(if bar.volume > rolling_mean(&volume_window20) {
            signal7
        } else {
            -1.0
        });

        let delta1 = bar.close - close_prev;
        push_window(&mut close_delta_window5, delta1, 5);
        let keep9 = rolling_min(&close_delta_window5) > 0.0 || rolling_max(&close_delta_window5) < 0.0;
        expected9.push(if keep9 { delta1 } else { -delta1 });

        let volume_delta = bar.volume - volume_prev;
        let volume_sign = if volume_delta > 0.0 {
            1.0
        } else if volume_delta < 0.0 {
            -1.0
        } else {
            0.0
        };
        expected12.push(volume_sign * (-delta1));

        push_window(&mut close_window8, bar.close, 8);
        push_window(&mut close_window2, bar.close, 2);
        let avg8 = rolling_mean(&close_window8);
        let avg2 = rolling_mean(&close_window2);
        let std8 = rolling_std(&close_window8);
        expected21.push(if (avg8 + std8) < avg2 {
            -1.0
        } else if avg2 < (avg8 - std8) {
            1.0
        } else if (bar.volume / rolling_mean(&volume_window20)) >= 1.0 {
            1.0
        } else {
            -1.0
        });

        push_window(&mut high_window20, bar.high, 20);
        expected23.push(if rolling_mean(&high_window20) < bar.high {
            -(bar.high - high_prev2)
        } else {
            0.0
        });

        push_window(&mut close_window100, bar.close, 100);
        push_window(&mut close_window100_min, bar.close, 100);
        let mean100 = rolling_mean(&close_window100);
        let mean100_lag100 = lag(&close_mean100_lag100, 100);
        let long_term = (mean100 - mean100_lag100) / lag(&close_lag20, 100);
        expected24.push(if long_term <= 0.05 {
            -(bar.close - rolling_min(&close_window100_min))
        } else {
            -(bar.close - close_prev3)
        });
        if close_mean100_lag100.len() == 100 {
            close_mean100_lag100.pop_front();
        }
        close_mean100_lag100.push_back(mean100);

        push_window(&mut volume_rank_window5, bar.volume, 5);
        push_window(&mut high_rank_window5, bar.high, 5);
        let rank_volume5 = rolling_rank(&volume_rank_window5);
        let rank_high5 = rolling_rank(&high_rank_window5);
        push_window(&mut corr_input_window5_x, rank_volume5, 5);
        push_window(&mut corr_input_window5_y, rank_high5, 5);
        push_window(
            &mut corr_window3,
            rolling_corr(&corr_input_window5_x, &corr_input_window5_y),
            3,
        );
        expected26.push(-rolling_max(&corr_window3));

        if volume_lag1.len() == 1 {
            volume_lag1.pop_front();
        }
        volume_lag1.push_back(bar.volume);
        if close_lag1.len() == 1 {
            close_lag1.pop_front();
        }
        close_lag1.push_back(bar.close);
        if close_lag3.len() == 3 {
            close_lag3.pop_front();
        }
        close_lag3.push_back(bar.close);
        if close_lag5.len() == 5 {
            close_lag5.pop_front();
        }
        close_lag5.push_back(bar.close);
        if close_lag7.len() == 7 {
            close_lag7.pop_front();
        }
        close_lag7.push_back(bar.close);
        if close_lag10.len() == 10 {
            close_lag10.pop_front();
        }
        close_lag10.push_back(bar.close);
        if close_lag20.len() == 20 {
            close_lag20.pop_front();
        }
        close_lag20.push_back(bar.close);
        if high_lag2.len() == 2 {
            high_lag2.pop_front();
        }
        high_lag2.push_back(bar.high);

        let current_return = (bar.close - close_prev) / close_prev;
        push_window(&mut volume_rank_window, bar.volume, 32);
        push_window(&mut volume_mean_window, bar.volume, 20);
        push_window(&mut price_shape_window, bar.close + bar.high - bar.low, 16);
        push_window(&mut return_window, current_return, 32);
        let volume_rank = rolling_rank(&volume_rank_window);
        let price_shape_rank = rolling_rank(&price_shape_window);
        let return_rank = rolling_rank(&return_window);
        expected35.push(volume_rank * (1.0 - price_shape_rank) * (1.0 - return_rank));

        expected41.push((bar.high * bar.low).sqrt() - bar.vwap);

        let volume_mean = rolling_mean(&volume_mean_window);
        let volume_ratio = bar.volume / volume_mean;
        push_window(&mut volume_ratio_window, volume_ratio, 20);
        let neg_delta7 = -delta7;
        push_window(&mut neg_delta7_window, neg_delta7, 8);
        expected43.push(rolling_rank(&volume_ratio_window) * rolling_rank(&neg_delta7_window));

        let slope = ((close_prev20 - close_prev10) / 10.0) - ((close_prev10 - bar.close) / 10.0);
        expected46.push(if slope > 0.25 {
            -1.0
        } else if slope < 0.0 {
            1.0
        } else {
            -delta1
        });
        expected49.push(if slope < -0.1 { 1.0 } else { -delta1 });
        expected51.push(if slope < -0.05 { 1.0 } else { -delta1 });

        let expr = ((bar.close - bar.low) - (bar.high - bar.close)) / (bar.close - bar.low);
        let expr_prev = lag(&expr_lag9, 9);
        expected53.push(-(expr - expr_prev));
        if expr_lag9.len() == 9 {
            expr_lag9.pop_front();
        }
        expr_lag9.push_back(expr);

        expected54.push(
            (-1.0 * ((bar.low - bar.close) * bar.open.powf(5.0)))
                / ((bar.low - bar.high) * bar.close.powf(5.0)),
        );
        push_window(&mut vwap_window, bar.vwap, 15);
        let rank_input = bar.vwap - rolling_max(&vwap_window);
        push_window(&mut vwap_rank_input_window, rank_input, 21);
        expected84.push(rolling_rank(&vwap_rank_input_window).powf(bar.close - close_prev5));
        expected101.push((bar.close - bar.open) / (bar.high - bar.low));
    }

    for (idx, (actual, expected)) in out6.into_iter().zip(expected6).enumerate() {
        assert_close_labeled("alpha101_6", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out7.into_iter().zip(expected7).enumerate() {
        assert_close_labeled("alpha101_7", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out9.into_iter().zip(expected9).enumerate() {
        assert_close_labeled("alpha101_9", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out12.into_iter().zip(expected12).enumerate() {
        assert_close_labeled("alpha101_12", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out21.into_iter().zip(expected21).enumerate() {
        assert_close_labeled("alpha101_21", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out23.into_iter().zip(expected23).enumerate() {
        assert_close_labeled("alpha101_23", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out24.into_iter().zip(expected24).enumerate() {
        assert_close_labeled("alpha101_24", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out26.into_iter().zip(expected26).enumerate() {
        assert_close_labeled("alpha101_26", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out35.into_iter().zip(expected35).enumerate() {
        assert_close_labeled("alpha101_35", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out41.into_iter().zip(expected41).enumerate() {
        assert_close_labeled("alpha101_41", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out43.into_iter().zip(expected43).enumerate() {
        assert_close_labeled("alpha101_43", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out46.into_iter().zip(expected46).enumerate() {
        assert_close_labeled("alpha101_46", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out49.into_iter().zip(expected49).enumerate() {
        assert_close_labeled("alpha101_49", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out51.into_iter().zip(expected51).enumerate() {
        assert_close_labeled("alpha101_51", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out53.into_iter().zip(expected53).enumerate() {
        assert_close_labeled("alpha101_53", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out54.into_iter().zip(expected54).enumerate() {
        assert_close_labeled("alpha101_54", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out84.into_iter().zip(expected84).enumerate() {
        assert_close_labeled("alpha101_84", idx, actual, expected);
    }
    for (idx, (actual, expected)) in out101.into_iter().zip(expected101).enumerate() {
        assert_close_labeled("alpha101_101", idx, actual, expected);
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

fn rolling_rank(window: &VecDeque<f64>) -> f64 {
    if window.len() <= 1 {
        return 0.0;
    }
    let current = *window.back().unwrap();
    let less = window.iter().filter(|value| **value < current).count() as f64;
    let equal = window.iter().filter(|value| **value == current).count() as f64;
    (less + (equal - 1.0) * 0.5) / (window.len() as f64 - 1.0)
}

fn signum(value: f64) -> f64 {
    if value > 0.0 {
        1.0
    } else if value < 0.0 {
        -1.0
    } else {
        0.0
    }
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

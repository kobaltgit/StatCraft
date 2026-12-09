use super::ci::{
    mean_confidence_interval, median_confidence_interval, weighted_mean_confidence_interval,
};
use super::types::{RatioGroupResult, RatioRequestedStats};

#[derive(Debug, Clone)]
pub(super) struct ValidRatioCase {
    pub num: f64,
    pub denom: f64,
    pub ratio: f64,
    pub weight: usize,
}

pub(super) fn compute_group_stats(
    group_label: String,
    is_total: bool,
    cases: &[ValidRatioCase],
    ci_level: f64,
    stats: &RatioRequestedStats,
) -> RatioGroupResult {
    let total_weight: usize = cases.iter().map(|c| c.weight).sum();
    if total_weight == 0 {
        return RatioGroupResult {
            group_label,
            is_total,
            valid_n: 0,
            median: None,
            median_ci: None,
            mean: None,
            mean_ci: None,
            weighted_mean: None,
            weighted_mean_ci: None,
            min: None,
            max: None,
            range: None,
            std_dev: None,
            aad: None,
            cod: None,
            mdcov: None,
            mncov: None,
            prd: None,
            wcoc: Vec::new(),
            bcoc: Vec::new(),
        };
    }

    let mut expanded_ratios = Vec::with_capacity(total_weight);
    for c in cases {
        for _ in 0..c.weight {
            expanded_ratios.push(c.ratio);
        }
    }
    expanded_ratios.sort_by(|a, b| a.total_cmp(b));

    let min_val = expanded_ratios.first().copied();
    let max_val = expanded_ratios.last().copied();
    let range_val = match (min_val, max_val) {
        (Some(lo), Some(hi)) => Some(hi - lo),
        _ => None,
    };

    let median_val = if total_weight % 2 == 1 {
        expanded_ratios.get(total_weight / 2).copied()
    } else {
        let mid_hi = total_weight / 2;
        let mid_lo = mid_hi.saturating_sub(1);
        match (expanded_ratios.get(mid_lo), expanded_ratios.get(mid_hi)) {
            (Some(a), Some(b)) => Some((a + b) * 0.5),
            _ => None,
        }
    };

    let w_f = total_weight as f64;
    let sum_ratios: f64 = expanded_ratios.iter().sum();
    let mean_val = sum_ratios / w_f;

    let std_dev_val = if total_weight >= 2 {
        let ss: f64 = expanded_ratios
            .iter()
            .map(|&r| {
                let d = r - mean_val;
                d * d
            })
            .sum();
        Some((ss / (w_f - 1.0)).sqrt())
    } else {
        None
    };

    let sum_num: f64 = cases.iter().map(|c| (c.weight as f64) * c.num).sum();
    let sum_denom: f64 = cases.iter().map(|c| (c.weight as f64) * c.denom).sum();
    let mean_denom = sum_denom / w_f;
    let weighted_mean_val = if sum_denom > 0.0 {
        Some(sum_num / sum_denom)
    } else {
        None
    };

    let aad_val = median_val.map(|med| {
        let sum_abs: f64 = expanded_ratios.iter().map(|&r| (r - med).abs()).sum();
        sum_abs / w_f
    });

    let cod_val = match (aad_val, median_val) {
        (Some(aad), Some(med)) if med > 0.0 => Some(100.0 * aad / med),
        _ => None,
    };

    let mdcov_val = if total_weight >= 2 {
        median_val.and_then(|med| {
            if med > 0.0 {
                let ss_med: f64 = expanded_ratios
                    .iter()
                    .map(|&r| {
                        let d = r - med;
                        d * d
                    })
                    .sum();
                let rms = (ss_med / (w_f - 1.0)).sqrt();
                Some(100.0 * rms / med)
            } else {
                None
            }
        })
    } else {
        None
    };

    let mncov_val = match (std_dev_val, mean_val) {
        (Some(sd), mn) if mn > 0.0 => Some(100.0 * sd / mn),
        _ => None,
    };

    let prd_val =
        weighted_mean_val.and_then(|wm| if wm > 0.0 { Some(mean_val / wm) } else { None });

    let median_ci = if stats.ci && stats.median {
        median_confidence_interval(&expanded_ratios, ci_level)
    } else {
        None
    };

    let mean_ci = if stats.ci && stats.mean {
        std_dev_val.and_then(|sd| mean_confidence_interval(mean_val, sd, total_weight, ci_level))
    } else {
        None
    };

    let weighted_mean_ci = if stats.ci && stats.weighted_mean {
        weighted_mean_val.and_then(|wm| {
            let raw_cases: Vec<(f64, f64, usize)> =
                cases.iter().map(|c| (c.num, c.denom, c.weight)).collect();
            weighted_mean_confidence_interval(&raw_cases, wm, total_weight, mean_denom, ci_level)
        })
    } else {
        None
    };

    let wcoc: Vec<(f64, f64)> = stats
        .wcoc_percents
        .iter()
        .filter(|g| g.is_finite() && **g > 0.0 && **g < 100.0)
        .filter_map(|&g| {
            median_val.map(|med| {
                let lo = med * (1.0 - g / 100.0);
                let hi = med * (1.0 + g / 100.0);
                let count = expanded_ratios
                    .iter()
                    .filter(|&&r| r >= lo && r <= hi)
                    .count();
                (g, 100.0 * (count as f64) / w_f)
            })
        })
        .collect();

    let bcoc: Vec<(f64, f64, f64)> = stats
        .bcoc_intervals
        .iter()
        .filter(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= hi)
        .map(|&(lo, hi)| {
            let count = expanded_ratios
                .iter()
                .filter(|&&r| r >= lo && r <= hi)
                .count();
            (lo, hi, 100.0 * (count as f64) / w_f)
        })
        .collect();

    RatioGroupResult {
        group_label,
        is_total,
        valid_n: total_weight,
        median: if stats.median { median_val } else { None },
        median_ci,
        mean: if stats.mean { Some(mean_val) } else { None },
        mean_ci,
        weighted_mean: if stats.weighted_mean {
            weighted_mean_val
        } else {
            None
        },
        weighted_mean_ci,
        min: if stats.min { min_val } else { None },
        max: if stats.max { max_val } else { None },
        range: if stats.range { range_val } else { None },
        std_dev: if stats.std_dev { std_dev_val } else { None },
        aad: if stats.aad { aad_val } else { None },
        cod: if stats.cod { cod_val } else { None },
        mdcov: if stats.mdcov { mdcov_val } else { None },
        mncov: if stats.mncov { mncov_val } else { None },
        prd: if stats.prd { prd_val } else { None },
        wcoc,
        bcoc,
    }
}

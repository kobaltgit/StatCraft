use super::stats::{compute_group_stats, ValidRatioCase};
use super::types::{
    RatioCaseSummaryRow, RatioGroupSort, RatioMissingMode, RatioOptions, RatioResult,
};
use crate::anova_oneway::AlgoError;
use statcraft_core::{DataSet, RawValue};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
enum GroupKey {
    Numeric(i64, String),
    Text(String),
}

impl GroupKey {
    fn label(&self) -> &str {
        match self {
            GroupKey::Numeric(_, s) | GroupKey::Text(s) => s,
        }
    }
}

fn extract_ratio_numeric(
    dataset: &DataSet,
    row: usize,
    col_idx: usize,
    missing_mode: RatioMissingMode,
) -> Option<f64> {
    let raw = dataset.get_cell(row, col_idx)?;
    if missing_mode == RatioMissingMode::Exclude {
        if let Some(meta) = dataset.dictionary.get(col_idx) {
            if meta.missing.is_missing(raw) {
                return None;
            }
        }
    }
    match raw {
        RawValue::Number(n) if n.is_finite() => Some(*n),
        RawValue::Text(s) => s.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        _ => None,
    }
}

fn extract_group_key(dataset: &DataSet, row: usize, col_idx: usize) -> Option<GroupKey> {
    let raw = dataset.get_cell(row, col_idx)?;
    if let Some(meta) = dataset.dictionary.get(col_idx) {
        if meta.missing.is_missing(raw) {
            return None;
        }
    }
    match raw {
        RawValue::Number(n) if n.is_finite() => {
            let scaled = (n * 1_000_000.0).round() as i64;
            Some(GroupKey::Numeric(scaled, format!("{n}")))
        }
        RawValue::Text(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(GroupKey::Text(trimmed.to_string()))
            }
        }
        _ => None,
    }
}

fn compare_group_keys(a: &GroupKey, b: &GroupKey) -> std::cmp::Ordering {
    match (a, b) {
        (GroupKey::Numeric(va, sa), GroupKey::Numeric(vb, sb)) => {
            va.cmp(vb).then_with(|| sa.cmp(sb))
        }
        (GroupKey::Text(sa), GroupKey::Text(sb)) => sa.cmp(sb),
        _ => a.label().cmp(b.label()),
    }
}

pub fn compute_ratio_statistics(
    dataset: &DataSet,
    options: &RatioOptions,
) -> Result<RatioResult, AlgoError> {
    let num_name = options.numerator.trim();
    let denom_name = options.denominator.trim();
    if num_name.is_empty() || denom_name.is_empty() {
        return Err(AlgoError::InvalidInput(
            "Both numerator and denominator variables must be specified".to_string(),
        ));
    }
    if !(0.0..100.0).contains(&options.ci_level) || !options.ci_level.is_finite() {
        return Err(AlgoError::InvalidInput(
            "Confidence interval level must be in [0, 100)".to_string(),
        ));
    }

    let num_col = dataset.dictionary.find_index(num_name).ok_or_else(|| {
        AlgoError::InvalidInput(format!("Numerator variable '{num_name}' not found"))
    })?;
    let denom_col = dataset.dictionary.find_index(denom_name).ok_or_else(|| {
        AlgoError::InvalidInput(format!("Denominator variable '{denom_name}' not found"))
    })?;

    let group_info = if let Some(ref g_name) = options.group_var {
        let trimmed = g_name.trim();
        if trimmed.is_empty() {
            None
        } else {
            let g_col = dataset.dictionary.find_index(trimmed).ok_or_else(|| {
                AlgoError::InvalidInput(format!("Group variable '{trimmed}' not found"))
            })?;
            Some((trimmed.to_string(), g_col))
        }
    } else {
        None
    };

    let active_rows = dataset.active_row_indices();
    let mut total_valid_cases = Vec::new();
    let mut total_valid_weight = 0usize;
    let mut total_excluded_weight = 0usize;

    // Preserve insertion order for NOSORT, or sort keys for ASCENDING/DESCENDING
    let mut group_order: Vec<GroupKey> = Vec::new();
    let mut group_buckets: BTreeMap<String, (GroupKey, Vec<ValidRatioCase>, usize, usize)> =
        BTreeMap::new();

    for &row in &active_rows {
        let raw_w = dataset.row_weight(row);
        if !raw_w.is_finite() || raw_w <= 0.0 {
            continue;
        }
        let weight = raw_w.round() as usize;
        if weight == 0 {
            continue;
        }

        let num_opt = extract_ratio_numeric(dataset, row, num_col, options.missing);
        let denom_opt = extract_ratio_numeric(dataset, row, denom_col, options.missing);
        let is_valid_pair = match (num_opt, denom_opt) {
            (Some(n), Some(d)) if n > 0.0 && d > 0.0 => Some((n, d)),
            _ => None,
        };

        if let Some((_, g_col)) = group_info {
            let Some(g_key) = extract_group_key(dataset, row, g_col) else {
                total_excluded_weight += weight;
                continue;
            };
            let label = g_key.label().to_string();
            let entry = group_buckets.entry(label).or_insert_with(|| {
                group_order.push(g_key.clone());
                (g_key, Vec::new(), 0, 0)
            });

            if let Some((n, d)) = is_valid_pair {
                let case = ValidRatioCase {
                    num: n,
                    denom: d,
                    ratio: n / d,
                    weight,
                };
                entry.1.push(case.clone());
                entry.2 += weight;
                total_valid_cases.push(case);
                total_valid_weight += weight;
            } else {
                entry.3 += weight;
                total_excluded_weight += weight;
            }
        } else if let Some((n, d)) = is_valid_pair {
            let case = ValidRatioCase {
                num: n,
                denom: d,
                ratio: n / d,
                weight,
            };
            total_valid_cases.push(case);
            total_valid_weight += weight;
        } else {
            total_excluded_weight += weight;
        }
    }

    if total_valid_cases.is_empty() {
        return Err(AlgoError::InsufficientData(
            "No valid positive ratio cases found".to_string(),
        ));
    }

    // Combined requested stats so both print_stats and outfile stats are computed in one pass.
    let mut combined_stats = options.print_stats.clone();
    if let Some(ref out) = options.outfile {
        combined_stats.median |= out.stats.median;
        combined_stats.mean |= out.stats.mean;
        combined_stats.weighted_mean |= out.stats.weighted_mean;
        combined_stats.ci |= out.stats.ci;
        combined_stats.min |= out.stats.min;
        combined_stats.max |= out.stats.max;
        combined_stats.range |= out.stats.range;
        combined_stats.std_dev |= out.stats.std_dev;
        combined_stats.aad |= out.stats.aad;
        combined_stats.cod |= out.stats.cod;
        combined_stats.mdcov |= out.stats.mdcov;
        combined_stats.mncov |= out.stats.mncov;
        combined_stats.prd |= out.stats.prd;
        for &g in &out.stats.wcoc_percents {
            if !combined_stats
                .wcoc_percents
                .iter()
                .any(|x| (x - g).abs() < 1e-9)
            {
                combined_stats.wcoc_percents.push(g);
            }
        }
        for &(lo, hi) in &out.stats.bcoc_intervals {
            if !combined_stats
                .bcoc_intervals
                .iter()
                .any(|(a, b)| (a - lo).abs() < 1e-9 && (b - hi).abs() < 1e-9)
            {
                combined_stats.bcoc_intervals.push((lo, hi));
            }
        }
    }

    match options.group_sort {
        RatioGroupSort::Ascending => group_order.sort_by(compare_group_keys),
        RatioGroupSort::Descending => group_order.sort_by(|a, b| compare_group_keys(b, a)),
        RatioGroupSort::Nosort => {}
    }

    let mut case_summary = Vec::new();
    let mut groups = Vec::new();
    let grand_total = total_valid_weight + total_excluded_weight;

    if group_info.is_some() {
        for g_key in &group_order {
            if let Some((_, cases, valid_w, excl_w)) = group_buckets.get(g_key.label()) {
                let total_w = valid_w + excl_w;
                let pct = if grand_total > 0 {
                    100.0 * (*valid_w as f64) / (grand_total as f64)
                } else {
                    0.0
                };
                case_summary.push(RatioCaseSummaryRow {
                    group_label: g_key.label().to_string(),
                    is_total: false,
                    valid_count: *valid_w,
                    excluded_count: *excl_w,
                    total_count: total_w,
                    valid_pct: pct,
                });
                if !cases.is_empty() {
                    groups.push(compute_group_stats(
                        g_key.label().to_string(),
                        false,
                        cases,
                        options.ci_level,
                        &combined_stats,
                    ));
                }
            }
        }
    } else {
        let pct = if grand_total > 0 {
            100.0 * (total_valid_weight as f64) / (grand_total as f64)
        } else {
            0.0
        };
        case_summary.push(RatioCaseSummaryRow {
            group_label: "Total".to_string(),
            is_total: true,
            valid_count: total_valid_weight,
            excluded_count: total_excluded_weight,
            total_count: grand_total,
            valid_pct: pct,
        });
    }

    if group_info.is_some() {
        let pct = if grand_total > 0 {
            100.0 * (total_valid_weight as f64) / (grand_total as f64)
        } else {
            0.0
        };
        case_summary.push(RatioCaseSummaryRow {
            group_label: "Total".to_string(),
            is_total: true,
            valid_count: total_valid_weight,
            excluded_count: total_excluded_weight,
            total_count: grand_total,
            valid_pct: pct,
        });
    }

    groups.push(compute_group_stats(
        "Total".to_string(),
        true,
        &total_valid_cases,
        options.ci_level,
        &combined_stats,
    ));

    Ok(RatioResult {
        numerator: num_name.to_string(),
        denominator: denom_name.to_string(),
        group_var: group_info.map(|(n, _)| n),
        ci_level: options.ci_level,
        display_results: options.display_results,
        print_stats: options.print_stats.clone(),
        case_summary,
        groups,
    })
}

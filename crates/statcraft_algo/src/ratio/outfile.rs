use super::types::{RatioRequestedStats, RatioResult};
use crate::anova_oneway::AlgoError;
use statcraft_core::{DataSet, RawDataType, RawTable, RawValue};

fn opt_num(val: Option<f64>) -> RawValue {
    match val {
        Some(v) if v.is_finite() => RawValue::Number(v),
        _ => RawValue::Null,
    }
}

fn push_numeric_col<F>(
    table: &mut RawTable,
    labels: &mut Vec<String>,
    name: &str,
    label: &str,
    result: &RatioResult,
    extract: F,
) where
    F: Fn(&super::types::RatioGroupResult) -> Option<f64>,
{
    let values: Vec<RawValue> = result.groups.iter().map(|g| opt_num(extract(g))).collect();
    let idx = table.add_column(name, RawDataType::Numeric);
    table.columns[idx].values = values;
    labels.push(label.to_string());
}

/// Builds a tabular `statcraft_core::DataSet` from `RatioResult` for `/OUTFILE`.
///
/// Follows SPSS 27 `RATIO STATISTICS /OUTFILE` structure:
/// one row per `BY` group category (if present) plus the `Total` row.
pub fn build_ratio_outfile_dataset(
    result: &RatioResult,
    stats: &RatioRequestedStats,
) -> Result<DataSet, AlgoError> {
    let mut table = RawTable::empty();
    table.row_count = result.groups.len();
    let mut labels: Vec<String> = Vec::new();

    if let Some(ref g_var) = result.group_var {
        let idx = table.add_column(g_var, RawDataType::Text);
        table.columns[idx].values = result
            .groups
            .iter()
            .map(|g| RawValue::Text(g.group_label.clone()))
            .collect();
        labels.push(g_var.clone());
    }

    if stats.median {
        push_numeric_col(&mut table, &mut labels, "MEDIAN", "Median", result, |g| {
            g.median
        });
        if stats.ci {
            push_numeric_col(
                &mut table,
                &mut labels,
                "MED_LOW",
                "Median CI Lower",
                result,
                |g| g.median_ci.as_ref().map(|c| c.lower),
            );
            push_numeric_col(
                &mut table,
                &mut labels,
                "MED_HIGH",
                "Median CI Upper",
                result,
                |g| g.median_ci.as_ref().map(|c| c.upper),
            );
            push_numeric_col(
                &mut table,
                &mut labels,
                "MED_COV",
                "Median CI Actual Coverage (%)",
                result,
                |g| g.median_ci.as_ref().and_then(|c| c.actual_coverage_pct),
            );
        }
    }
    if stats.mean {
        push_numeric_col(&mut table, &mut labels, "MEAN", "Mean", result, |g| g.mean);
        if stats.ci {
            push_numeric_col(
                &mut table,
                &mut labels,
                "MN_LOW",
                "Mean CI Lower",
                result,
                |g| g.mean_ci.as_ref().map(|c| c.lower),
            );
            push_numeric_col(
                &mut table,
                &mut labels,
                "MN_HIGH",
                "Mean CI Upper",
                result,
                |g| g.mean_ci.as_ref().map(|c| c.upper),
            );
        }
    }
    if stats.weighted_mean {
        push_numeric_col(
            &mut table,
            &mut labels,
            "WGTMEAN",
            "Weighted Mean",
            result,
            |g| g.weighted_mean,
        );
        if stats.ci {
            push_numeric_col(
                &mut table,
                &mut labels,
                "WMN_LOW",
                "Weighted Mean CI Lower",
                result,
                |g| g.weighted_mean_ci.as_ref().map(|c| c.lower),
            );
            push_numeric_col(
                &mut table,
                &mut labels,
                "WMN_HIGH",
                "Weighted Mean CI Upper",
                result,
                |g| g.weighted_mean_ci.as_ref().map(|c| c.upper),
            );
        }
    }
    if stats.min {
        push_numeric_col(&mut table, &mut labels, "MIN", "Minimum", result, |g| g.min);
    }
    if stats.max {
        push_numeric_col(&mut table, &mut labels, "MAX", "Maximum", result, |g| g.max);
    }
    if stats.range {
        push_numeric_col(&mut table, &mut labels, "RANGE", "Range", result, |g| {
            g.range
        });
    }
    if stats.std_dev {
        push_numeric_col(
            &mut table,
            &mut labels,
            "STDDEV",
            "Std. Deviation",
            result,
            |g| g.std_dev,
        );
    }
    if stats.aad {
        push_numeric_col(
            &mut table,
            &mut labels,
            "AAD",
            "Average Absolute Deviation",
            result,
            |g| g.aad,
        );
    }
    if stats.cod {
        push_numeric_col(
            &mut table,
            &mut labels,
            "COD",
            "Coefficient of Dispersion",
            result,
            |g| g.cod,
        );
    }
    if stats.mdcov {
        push_numeric_col(
            &mut table,
            &mut labels,
            "MDCOV",
            "Median-Centered COV",
            result,
            |g| g.mdcov,
        );
    }
    if stats.mncov {
        push_numeric_col(
            &mut table,
            &mut labels,
            "MNCOV",
            "Mean-Centered COV",
            result,
            |g| g.mncov,
        );
    }
    if stats.prd {
        push_numeric_col(
            &mut table,
            &mut labels,
            "PRD",
            "Price-Related Differential",
            result,
            |g| g.prd,
        );
    }
    for (idx, g_pct) in stats.wcoc_percents.iter().enumerate() {
        let name = format!("WCOC_{}", idx + 1);
        let label = format!("Within {g_pct}% of Median");
        push_numeric_col(&mut table, &mut labels, &name, &label, result, |grp| {
            grp.wcoc
                .iter()
                .find(|(pct, _)| (pct - g_pct).abs() < 1e-9)
                .map(|(_, v)| *v)
        });
    }
    for (idx, &(lo, hi)) in stats.bcoc_intervals.iter().enumerate() {
        let name = format!("BCOC_{}", idx + 1);
        let label = format!("Between {lo} and {hi}");
        push_numeric_col(&mut table, &mut labels, &name, &label, result, |grp| {
            grp.bcoc
                .iter()
                .find(|(a, b, _)| (a - lo).abs() < 1e-9 && (b - hi).abs() < 1e-9)
                .map(|(_, _, v)| *v)
        });
    }

    if table.columns.is_empty() {
        return Err(AlgoError::InvalidInput(
            "OUTFILE requires at least one requested statistic".to_string(),
        ));
    }

    let mut ds = DataSet::from_raw_table(table).map_err(|e| {
        AlgoError::ComputationError(format!("Failed to build outfile dataset: {e}"))
    })?;

    for (var, label) in ds.dictionary.variables.iter_mut().zip(labels) {
        var.label = label;
    }

    Ok(ds)
}

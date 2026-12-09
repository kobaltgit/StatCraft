use crate::command::{CommandError, EngineCommand};
use serde_json::{json, Value};
use statcraft_algo::{
    compute_ratio_statistics, RatioGroupSort, RatioMissingMode, RatioOptions, RatioOutfileSpec,
    RatioRequestedStats,
};
use statcraft_core::{DataSet, DataType};

pub struct RatioCommand;

impl Default for RatioCommand {
    fn default() -> Self {
        Self::new()
    }
}

impl RatioCommand {
    pub fn new() -> Self {
        Self
    }

    fn format_stats_tokens(stats: &RatioRequestedStats, ci_level: f64) -> String {
        let mut parts = Vec::new();
        if stats.aad {
            parts.push("AAD".to_string());
        }
        if !stats.bcoc_intervals.is_empty() {
            let pairs: Vec<String> = stats
                .bcoc_intervals
                .iter()
                .map(|(lo, hi)| format!("({lo},{hi})"))
                .collect();
            if pairs.len() == 1 {
                parts.push(format!("BCOC{}", pairs[0]));
            } else {
                parts.push(format!("BCOC({})", pairs.join(" ")));
            }
        }
        if stats.ci {
            if (ci_level - 95.0).abs() < 1e-6 {
                parts.push("CIN(95)".to_string());
            } else {
                parts.push(format!("CIN({ci_level})"));
            }
        }
        if stats.cod {
            parts.push("COD".to_string());
        }
        if stats.max {
            parts.push("MAX".to_string());
        }
        if stats.mdcov {
            parts.push("MDCOV".to_string());
        }
        if stats.mean {
            parts.push("MEAN".to_string());
        }
        if stats.median {
            parts.push("MEDIAN".to_string());
        }
        if stats.min {
            parts.push("MIN".to_string());
        }
        if stats.mncov {
            parts.push("MNCOV".to_string());
        }
        if stats.prd {
            parts.push("PRD".to_string());
        }
        if stats.range {
            parts.push("RANGE".to_string());
        }
        if stats.std_dev {
            parts.push("STDDEV".to_string());
        }
        if !stats.wcoc_percents.is_empty() {
            let vals: Vec<String> = stats.wcoc_percents.iter().map(|v| format!("{v}")).collect();
            parts.push(format!("WCOC({})", vals.join(" ")));
        }
        if stats.weighted_mean {
            parts.push("WGTMEAN".to_string());
        }
        parts.join(" ")
    }

    pub fn to_sps(options: &RatioOptions) -> String {
        let mut sps = format!(
            "RATIO STATISTICS {} WITH {}",
            options.numerator, options.denominator
        );

        if let Some(ref g) = options.group_var {
            let trimmed = g.trim();
            if !trimmed.is_empty() {
                let sort_kw = match options.group_sort {
                    RatioGroupSort::Ascending => "ASCENDING",
                    RatioGroupSort::Descending => "DESCENDING",
                    RatioGroupSort::Nosort => "NOSORT",
                };
                sps.push_str(&format!(" BY {trimmed} ({sort_kw})"));
            }
        }

        let missing_kw = match options.missing {
            RatioMissingMode::Exclude => "EXCLUDE",
            RatioMissingMode::Include => "INCLUDE",
        };
        sps.push_str(&format!("\n  /MISSING={missing_kw}"));

        if let Some(ref outfile) = options.outfile {
            let target = outfile.target.trim();
            if !target.is_empty() {
                let stats_str = Self::format_stats_tokens(&outfile.stats, options.ci_level);
                if stats_str.is_empty() {
                    sps.push_str(&format!("\n  /OUTFILE('{target}') = MEDIAN"));
                } else {
                    sps.push_str(&format!("\n  /OUTFILE('{target}') = {stats_str}"));
                }
            }
        }

        if options.display_results {
            let print_str = Self::format_stats_tokens(&options.print_stats, options.ci_level);
            if !print_str.is_empty() {
                sps.push_str(&format!("\n  /PRINT = {print_str}"));
            }
        }

        sps.push('.');
        sps
    }
}

fn stats_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "median": { "type": "boolean" },
            "mean": { "type": "boolean" },
            "weighted_mean": { "type": "boolean" },
            "ci": { "type": "boolean" },
            "min": { "type": "boolean" },
            "max": { "type": "boolean" },
            "range": { "type": "boolean" },
            "std_dev": { "type": "boolean" },
            "aad": { "type": "boolean" },
            "cod": { "type": "boolean" },
            "mdcov": { "type": "boolean" },
            "mncov": { "type": "boolean" },
            "prd": { "type": "boolean" },
            "wcoc_percents": { "type": "array", "items": { "type": "number" } },
            "bcoc_intervals": {
                "type": "array",
                "items": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2 }
            }
        }
    })
}

impl EngineCommand for RatioCommand {
    fn id(&self) -> &'static str {
        "stat.ratio"
    }

    fn menu_path(&self) -> &'static str {
        "Analyze > Descriptive Statistics > Ratio"
    }

    fn default_shortcut(&self) -> &'static str {
        ""
    }

    fn specs(&self) -> Value {
        json!({
            "type": "object",
            "required": ["numerator", "denominator"],
            "properties": {
                "numerator": { "type": "string", "description": "Numerator scale variable" },
                "denominator": { "type": "string", "description": "Denominator scale variable" },
                "group_var": { "type": ["string", "null"], "description": "Optional grouping variable" },
                "group_sort": { "type": "string", "enum": ["Ascending", "Descending", "Nosort"] },
                "missing": { "type": "string", "enum": ["Exclude", "Include"] },
                "ci_level": { "type": "number", "minimum": 0.0, "maximum": 99.999 },
                "display_results": { "type": "boolean" },
                "print_stats": stats_schema(),
                "outfile": {
                    "type": ["object", "null"],
                    "properties": {
                        "target": { "type": "string" },
                        "stats": stats_schema()
                    }
                }
            }
        })
    }

    fn enabled(&self, dataset: Option<&DataSet>) -> bool {
        let Some(ds) = dataset else {
            return false;
        };
        if ds.row_count() == 0 {
            return false;
        }
        let numeric_count = ds
            .dictionary
            .variables
            .iter()
            .filter(|v| matches!(v.var_type, DataType::Numeric { .. }))
            .count();
        numeric_count >= 2
    }

    fn execute(&self, dataset: &mut Option<DataSet>, params: Value) -> Result<Value, CommandError> {
        let ds = dataset
            .as_ref()
            .ok_or_else(|| CommandError::Disabled("No dataset loaded".to_string()))?;

        let options: RatioOptions =
            serde_json::from_value(params.clone()).map_err(|e| CommandError::InvalidParams {
                id: self.id(),
                reason: format!("Invalid ratio options: {e}"),
            })?;

        let result = compute_ratio_statistics(ds, &options)
            .map_err(|e| CommandError::ExecutionFailed(e.to_string()))?;

        let mut val = serde_json::to_value(&result)
            .map_err(|e| CommandError::ExecutionFailed(format!("Serialization error: {e}")))?;

        if let Some(ref outfile) = options.outfile {
            if let Value::Object(ref mut map) = val {
                let out_json = serde_json::to_value(outfile).map_err(|e| {
                    CommandError::ExecutionFailed(format!("Outfile serialization error: {e}"))
                })?;
                map.insert("outfile".to_string(), out_json);
            }
        }

        // Preserve RatioOutfileSpec type usage for clarity
        let _: Option<&RatioOutfileSpec> = options.outfile.as_ref();
        Ok(val)
    }

    fn undo(&self, _dataset: &mut Option<DataSet>) -> Result<(), CommandError> {
        Ok(())
    }
}

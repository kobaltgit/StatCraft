use crate::syntax_parser::error::SyntaxError;
use crate::syntax_parser::parser::ParsedCommand;
use serde_json::{json, Value};
use statcraft_algo::{RatioGroupSort, RatioMissingMode, RatioRequestedStats};
use statcraft_core::DataSet;

fn strip_parens(s: &str) -> &str {
    s.trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim()
}

fn parse_stats_list(raw: &str) -> (RatioRequestedStats, Option<f64>) {
    let mut stats = RatioRequestedStats {
        median: false,
        mean: false,
        weighted_mean: false,
        ci: false,
        min: false,
        max: false,
        range: false,
        std_dev: false,
        aad: false,
        cod: false,
        mdcov: false,
        mncov: false,
        prd: false,
        wcoc_percents: Vec::new(),
        bcoc_intervals: Vec::new(),
    };
    let mut ci_level: Option<f64> = None;

    let upper = raw.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }

        // Read keyword
        let start = i;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
        }
        let kw = &upper[start..i];

        // Check if followed by (...)
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut paren_arg: Option<String> = None;
        if i < bytes.len() && bytes[i] == b'(' {
            let mut depth = 0usize;
            let arg_start = i + 1;
            while i < bytes.len() {
                if bytes[i] == b'(' {
                    depth += 1;
                } else if bytes[i] == b')' {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        paren_arg = Some(raw[arg_start..i].to_string());
                        i += 1;
                        break;
                    }
                }
                i += 1;
            }
        }

        match kw {
            "MEDIAN" => stats.median = true,
            "MEAN" => stats.mean = true,
            "WGTMEAN" => stats.weighted_mean = true,
            "MIN" => stats.min = true,
            "MAX" => stats.max = true,
            "RANGE" => stats.range = true,
            "STDDEV" => stats.std_dev = true,
            "AAD" => stats.aad = true,
            "COD" => stats.cod = true,
            "MDCOV" => stats.mdcov = true,
            "MNCOV" => stats.mncov = true,
            "PRD" => stats.prd = true,
            "CIN" => {
                stats.ci = true;
                if let Some(arg) = paren_arg {
                    if let Ok(v) = arg.trim().parse::<f64>() {
                        if (0.0..100.0).contains(&v) {
                            ci_level = Some(v);
                        }
                    }
                } else {
                    ci_level = Some(95.0);
                }
            }
            "WCOC" => {
                if let Some(arg) = paren_arg {
                    for tok in arg.split(|c: char| c.is_ascii_whitespace() || c == ',') {
                        if let Ok(v) = tok.trim().parse::<f64>() {
                            if v > 0.0 && v < 100.0 {
                                stats.wcoc_percents.push(v);
                            }
                        }
                    }
                }
            }
            "BCOC" => {
                if let Some(arg) = paren_arg {
                    let cleaned = arg.replace(['(', ')'], " ");
                    let nums: Vec<f64> = cleaned
                        .split(|c: char| c.is_ascii_whitespace() || c == ',')
                        .filter_map(|t| t.trim().parse::<f64>().ok())
                        .collect();
                    for &[a, b] in nums.as_chunks::<2>().0 {
                        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                        stats.bcoc_intervals.push((lo, hi));
                    }
                }
            }
            _ => {}
        }
    }

    (stats, ci_level)
}

pub fn map_ratio_statistics(
    cmd: &ParsedCommand,
    _dataset: Option<&DataSet>,
) -> Result<Option<(&'static str, Value)>, SyntaxError> {
    let pos_tokens =
        cmd.subcommand_tokens("POSITIONAL")
            .ok_or_else(|| SyntaxError::InvalidSubcommand {
                line: cmd.line_num,
                command: cmd.name.clone(),
                subcommand: "VARIABLES".to_string(),
                reason: "Numerator and denominator variables are required".to_string(),
            })?;

    let with_idx = pos_tokens
        .iter()
        .position(|t| t.eq_ignore_ascii_case("WITH"))
        .ok_or_else(|| SyntaxError::InvalidSubcommand {
            line: cmd.line_num,
            command: cmd.name.clone(),
            subcommand: "WITH".to_string(),
            reason: "Expected 'numerator WITH denominator'".to_string(),
        })?;

    if with_idx == 0 || with_idx + 1 >= pos_tokens.len() {
        return Err(SyntaxError::InvalidSubcommand {
            line: cmd.line_num,
            command: cmd.name.clone(),
            subcommand: "WITH".to_string(),
            reason: "Expected 'numerator WITH denominator'".to_string(),
        });
    }

    let numerator = pos_tokens[0].clone();
    let denominator = pos_tokens[with_idx + 1].clone();

    let mut group_var: Option<String> = None;
    let mut group_sort = RatioGroupSort::Ascending;

    if let Some(by_idx) = pos_tokens.iter().position(|t| t.eq_ignore_ascii_case("BY")) {
        if by_idx + 1 < pos_tokens.len() {
            group_var = Some(pos_tokens[by_idx + 1].clone());
            for tok in &pos_tokens[by_idx + 2..] {
                let kw = strip_parens(tok).to_ascii_uppercase();
                match kw.as_str() {
                    "ASCENDING" | "A" => group_sort = RatioGroupSort::Ascending,
                    "DESCENDING" | "D" => group_sort = RatioGroupSort::Descending,
                    "NOSORT" => group_sort = RatioGroupSort::Nosort,
                    _ => {}
                }
            }
        }
    }

    let missing = if cmd.has_token("MISSING", "INCLUDE") {
        RatioMissingMode::Include
    } else {
        RatioMissingMode::Exclude
    };

    let mut ci_level = 95.0;
    let display_results = cmd.has_subcommand("PRINT");
    let print_stats = if let Some(print_sub) = cmd.subcommands.iter().find(|s| s.name == "PRINT") {
        let (stats, ci) = parse_stats_list(&print_sub.raw_value);
        if let Some(c) = ci {
            ci_level = c;
        }
        stats
    } else {
        RatioRequestedStats {
            median: false,
            mean: false,
            weighted_mean: false,
            ci: false,
            min: false,
            max: false,
            range: false,
            std_dev: false,
            aad: false,
            cod: false,
            mdcov: false,
            mncov: false,
            prd: false,
            wcoc_percents: Vec::new(),
            bcoc_intervals: Vec::new(),
        }
    };

    let outfile = if let Some(out_sub) = cmd.subcommands.iter().find(|s| s.name == "OUTFILE") {
        let raw = out_sub.raw_value.trim();
        // Expected: ('target') = STATS...
        if let Some(open_p) = raw.find('(') {
            if let Some(close_p) = raw[open_p + 1..].find(')') {
                let target_raw = raw[open_p + 1..open_p + 1 + close_p].trim();
                let target = target_raw.trim_matches('\'').trim_matches('"').to_string();
                let after_paren = raw[open_p + 1 + close_p + 1..].trim();
                let stats_raw = after_paren.strip_prefix('=').unwrap_or(after_paren).trim();
                let (out_stats, out_ci) = parse_stats_list(stats_raw);
                if let Some(c) = out_ci {
                    ci_level = c;
                }
                if !target.is_empty() {
                    Some(json!({
                        "target": target,
                        "stats": out_stats,
                    }))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Ok(Some((
        "stat.ratio",
        json!({
            "numerator": numerator,
            "denominator": denominator,
            "group_var": group_var,
            "group_sort": group_sort,
            "missing": missing,
            "ci_level": ci_level,
            "display_results": display_results,
            "print_stats": print_stats,
            "outfile": outfile,
        }),
    )))
}

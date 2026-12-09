use super::model::{
    OutputItem, OutputItemKind, OutputNotes, OutputProcedure, OutputViewerState, SelectedTarget,
};
use super::tables_common::{
    adjust_widths_with_rows, format_fixed_4, render_data_row, render_header_row,
};
use crate::theme::Tokens;
use egui::{Align2, ScrollArea, Ui};
use statcraft_algo::{RatioConfidenceInterval, RatioGroupResult, RatioRequestedStats, RatioResult};
use statcraft_i18n::t;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RatioOutputItem {
    pub result: RatioResult,
}

impl OutputViewerState {
    pub fn add_ratio(&mut self, result: RatioResult, sps_log: String) {
        let proc_id = self.alloc_id();
        let log_id = self.alloc_id();
        let notes_id = self.alloc_id();
        let item_id = self.alloc_id();

        let total_n = result
            .groups
            .iter()
            .find(|g| g.is_total)
            .map(|g| g.valid_n)
            .unwrap_or(0);

        let notes = OutputNotes {
            dataset_name: self.active_dataset_name.clone(),
            timestamp: "Session".to_string(),
            active_cases: total_n,
            active_vars: if result.group_var.is_some() { 3 } else { 2 },
        };

        let proc = OutputProcedure {
            id: proc_id,
            title_key: "output-ratio-title",
            custom_title: None,
            dataset_name: Some(self.active_dataset_name.clone()),
            is_expanded: true,
            items: vec![
                OutputItem {
                    id: log_id,
                    title_key: "output-log",
                    custom_title: None,
                    kind: OutputItemKind::Log(sps_log),
                },
                OutputItem {
                    id: notes_id,
                    title_key: "output-notes",
                    custom_title: None,
                    kind: OutputItemKind::Notes(notes),
                },
                OutputItem {
                    id: item_id,
                    title_key: "output-ratio-table-title",
                    custom_title: None,
                    kind: OutputItemKind::Ratio(Box::new(RatioOutputItem { result })),
                },
            ],
        };

        let proc_idx = self.procedures.len();
        self.procedures.push(proc);
        self.selected_target = Some(SelectedTarget::Item {
            proc_idx,
            item_idx: 2,
        });
    }
}

fn fmt_opt(v: Option<f64>) -> String {
    v.map(format_fixed_4).unwrap_or_else(|| ".".to_string())
}

fn fmt_ci(ci: Option<&RatioConfidenceInterval>) -> (String, String) {
    match ci {
        Some(c) => (format_fixed_4(c.lower), format_fixed_4(c.upper)),
        None => (".".to_string(), ".".to_string()),
    }
}

fn build_stat_headers(stats: &RatioRequestedStats, ci_level: f64, has_group: bool) -> Vec<String> {
    let mut headers = Vec::new();
    headers.push(if has_group {
        t!("output-ratio-col-group")
    } else {
        t!("output-ratio-col-total")
    });
    if stats.median {
        headers.push(t!("output-ratio-col-median"));
        if stats.ci {
            headers.push(format!(
                "{} ({ci_level}%)",
                t!("output-ratio-col-med-ci-low")
            ));
            headers.push(format!(
                "{} ({ci_level}%)",
                t!("output-ratio-col-med-ci-high")
            ));
            headers.push(t!("output-ratio-col-med-cov"));
        }
    }
    if stats.mean {
        headers.push(t!("output-ratio-col-mean"));
        if stats.ci {
            headers.push(format!(
                "{} ({ci_level}%)",
                t!("output-ratio-col-mean-ci-low")
            ));
            headers.push(format!(
                "{} ({ci_level}%)",
                t!("output-ratio-col-mean-ci-high")
            ));
        }
    }
    if stats.weighted_mean {
        headers.push(t!("output-ratio-col-wgtmean"));
        if stats.ci {
            headers.push(format!(
                "{} ({ci_level}%)",
                t!("output-ratio-col-wmn-ci-low")
            ));
            headers.push(format!(
                "{} ({ci_level}%)",
                t!("output-ratio-col-wmn-ci-high")
            ));
        }
    }
    if stats.min {
        headers.push(t!("output-ratio-col-min"));
    }
    if stats.max {
        headers.push(t!("output-ratio-col-max"));
    }
    if stats.range {
        headers.push(t!("output-ratio-col-range"));
    }
    if stats.std_dev {
        headers.push(t!("output-ratio-col-stddev"));
    }
    if stats.aad {
        headers.push(t!("output-ratio-col-aad"));
    }
    if stats.cod {
        headers.push(t!("output-ratio-col-cod"));
    }
    if stats.mdcov {
        headers.push(t!("output-ratio-col-mdcov"));
    }
    if stats.mncov {
        headers.push(t!("output-ratio-col-mncov"));
    }
    if stats.prd {
        headers.push(t!("output-ratio-col-prd"));
    }
    for pct in &stats.wcoc_percents {
        headers.push(format!("{} {pct}%", t!("output-ratio-col-wcoc")));
    }
    for (lo, hi) in &stats.bcoc_intervals {
        headers.push(format!("{} [{lo}, {hi}]", t!("output-ratio-col-bcoc")));
    }
    headers
}

fn build_stat_row(grp: &RatioGroupResult, stats: &RatioRequestedStats) -> Vec<String> {
    let mut row = Vec::new();
    row.push(if grp.is_total {
        t!("output-ratio-col-total")
    } else {
        grp.group_label.clone()
    });
    if stats.median {
        row.push(fmt_opt(grp.median));
        if stats.ci {
            let (lo, hi) = fmt_ci(grp.median_ci.as_ref());
            row.push(lo);
            row.push(hi);
            row.push(fmt_opt(
                grp.median_ci.as_ref().and_then(|c| c.actual_coverage_pct),
            ));
        }
    }
    if stats.mean {
        row.push(fmt_opt(grp.mean));
        if stats.ci {
            let (lo, hi) = fmt_ci(grp.mean_ci.as_ref());
            row.push(lo);
            row.push(hi);
        }
    }
    if stats.weighted_mean {
        row.push(fmt_opt(grp.weighted_mean));
        if stats.ci {
            let (lo, hi) = fmt_ci(grp.weighted_mean_ci.as_ref());
            row.push(lo);
            row.push(hi);
        }
    }
    if stats.min {
        row.push(fmt_opt(grp.min));
    }
    if stats.max {
        row.push(fmt_opt(grp.max));
    }
    if stats.range {
        row.push(fmt_opt(grp.range));
    }
    if stats.std_dev {
        row.push(fmt_opt(grp.std_dev));
    }
    if stats.aad {
        row.push(fmt_opt(grp.aad));
    }
    if stats.cod {
        row.push(fmt_opt(grp.cod));
    }
    if stats.mdcov {
        row.push(fmt_opt(grp.mdcov));
    }
    if stats.mncov {
        row.push(fmt_opt(grp.mncov));
    }
    if stats.prd {
        row.push(fmt_opt(grp.prd));
    }
    for pct in &stats.wcoc_percents {
        let val = grp
            .wcoc
            .iter()
            .find(|(p, _)| (p - pct).abs() < 1e-9)
            .map(|(_, v)| *v);
        row.push(fmt_opt(val));
    }
    for &(lo, hi) in &stats.bcoc_intervals {
        let val = grp
            .bcoc
            .iter()
            .find(|(a, b, _)| (a - lo).abs() < 1e-9 && (b - hi).abs() < 1e-9)
            .map(|(_, _, v)| *v);
        row.push(fmt_opt(val));
    }
    row
}

pub fn render_spss_ratio(ui: &mut Ui, item: &RatioOutputItem) {
    let res = &item.result;

    // 1. Case Processing Summary
    ui.label(
        egui::RichText::new(t!("output-ratio-case-summary"))
            .strong()
            .color(Tokens::text_primary()),
    );
    ui.add_space(4.0);

    let mut cps_cols: Vec<(String, f32)> = vec![
        (t!("output-ratio-col-group"), 140.0),
        (t!("output-ratio-col-valid-n"), 75.0),
        (t!("output-ratio-col-excluded-n"), 85.0),
        (t!("output-ratio-col-total-n"), 75.0),
        (t!("output-ratio-col-pct"), 75.0),
    ];
    let cps_rows: Vec<Vec<String>> = res
        .case_summary
        .iter()
        .map(|r| {
            vec![
                if r.is_total {
                    t!("output-ratio-col-total")
                } else {
                    r.group_label.clone()
                },
                r.valid_count.to_string(),
                r.excluded_count.to_string(),
                r.total_count.to_string(),
                format!("{:.1}%", r.valid_pct),
            ]
        })
        .collect();
    adjust_widths_with_rows(ui, &mut cps_cols, &cps_rows);
    let cps_aligns = [
        Align2::LEFT_CENTER,
        Align2::RIGHT_CENTER,
        Align2::RIGHT_CENTER,
        Align2::RIGHT_CENTER,
        Align2::RIGHT_CENTER,
    ];

    ScrollArea::horizontal()
        .id_salt("ratio_cps_scroll")
        .show(ui, |ui| {
            ui.vertical(|ui| {
                render_header_row(ui, &cps_cols, 22.0);
                for (idx, row) in cps_rows.iter().enumerate() {
                    let is_total = res.case_summary.get(idx).is_some_and(|r| r.is_total);
                    let vals: Vec<(String, Align2)> = row
                        .iter()
                        .zip(cps_aligns.iter())
                        .map(|(s, a)| (s.clone(), *a))
                        .collect();
                    let bg = if is_total || idx % 2 == 0 {
                        Tokens::bg_row_even()
                    } else {
                        Tokens::bg_panel()
                    };
                    render_data_row(ui, &cps_cols, &vals, 20.0, bg);
                }
            });
        });

    if !res.display_results || !res.print_stats.any_selected() {
        return;
    }

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new(format!(
            "{} {} / {}",
            t!("output-ratio-stats-for"),
            res.numerator,
            res.denominator
        ))
        .strong()
        .color(Tokens::text_primary()),
    );
    ui.add_space(4.0);

    let headers = build_stat_headers(&res.print_stats, res.ci_level, res.group_var.is_some());
    let rows: Vec<Vec<String>> = res
        .groups
        .iter()
        .map(|g| build_stat_row(g, &res.print_stats))
        .collect();
    let mut stat_cols: Vec<(String, f32)> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| (h.clone(), if i == 0 { 130.0 } else { 95.0 }))
        .collect();
    adjust_widths_with_rows(ui, &mut stat_cols, &rows);

    ScrollArea::horizontal()
        .id_salt("ratio_stats_scroll")
        .show(ui, |ui| {
            ui.vertical(|ui| {
                render_header_row(ui, &stat_cols, 22.0);
                for (idx, row) in rows.iter().enumerate() {
                    let is_total = res.groups.get(idx).is_some_and(|g| g.is_total);
                    let vals: Vec<(String, Align2)> = row
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            let align = if i == 0 {
                                Align2::LEFT_CENTER
                            } else {
                                Align2::RIGHT_CENTER
                            };
                            (s.clone(), align)
                        })
                        .collect();
                    let bg = if is_total || idx % 2 == 0 {
                        Tokens::bg_row_even()
                    } else {
                        Tokens::bg_panel()
                    };
                    render_data_row(ui, &stat_cols, &vals, 20.0, bg);
                }
            });
        });
}

pub fn ratio_to_tsv(item: &RatioOutputItem) -> String {
    let res = &item.result;
    let mut out = String::new();
    out.push_str(&format!("{}\n", t!("output-ratio-case-summary")));
    out.push_str(&format!(
        "{}\t{}\t{}\t{}\t{}\n",
        t!("output-ratio-col-group"),
        t!("output-ratio-col-valid-n"),
        t!("output-ratio-col-excluded-n"),
        t!("output-ratio-col-total-n"),
        t!("output-ratio-col-pct")
    ));
    for r in &res.case_summary {
        let lbl = if r.is_total {
            t!("output-ratio-col-total")
        } else {
            r.group_label.clone()
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{:.1}%\n",
            lbl, r.valid_count, r.excluded_count, r.total_count, r.valid_pct
        ));
    }

    if res.display_results && res.print_stats.any_selected() {
        out.push('\n');
        out.push_str(&format!(
            "{} {} / {}\n",
            t!("output-ratio-stats-for"),
            res.numerator,
            res.denominator
        ));
        let headers = build_stat_headers(&res.print_stats, res.ci_level, res.group_var.is_some());
        out.push_str(&headers.join("\t"));
        out.push('\n');
        for g in &res.groups {
            let row = build_stat_row(g, &res.print_stats);
            out.push_str(&row.join("\t"));
            out.push('\n');
        }
    }

    out
}

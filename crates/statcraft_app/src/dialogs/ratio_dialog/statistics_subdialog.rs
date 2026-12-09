use super::state::RatioDialogState;
use crate::dialogs::common::{DialogShell, GroupBox, SubdialogAction, SubdialogActionBar};
use crate::theme::Tokens;
use egui::vec2;
use statcraft_i18n::t;

fn parse_bcoc_pair(low_str: &str, high_str: &str) -> Option<(f64, f64)> {
    let lo = low_str.trim().parse::<f64>().ok()?;
    let hi = high_str.trim().parse::<f64>().ok()?;
    if !lo.is_finite() || !hi.is_finite() {
        return None;
    }
    Some(if lo <= hi { (lo, hi) } else { (hi, lo) })
}

fn parse_wcoc_pct(pct_str: &str) -> Option<f64> {
    let v = pct_str.trim().parse::<f64>().ok()?;
    if v.is_finite() && v > 0.0 && v < 100.0 {
        Some(v)
    } else {
        None
    }
}

fn render_bcoc_box(ui: &mut egui::Ui, state: &mut RatioDialogState) {
    GroupBox::new(t!("dialog-ratio-bcoc-title")).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                vec2(105.0, 20.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(t!("dialog-ratio-bcoc-min"));
                },
            );
            ui.add(egui::TextEdit::singleline(&mut state.bcoc_low_input).desired_width(145.0));
        });
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                vec2(105.0, 20.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(t!("dialog-ratio-bcoc-max"));
                },
            );
            ui.add(egui::TextEdit::singleline(&mut state.bcoc_high_input).desired_width(145.0));
        });
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let parsed = parse_bcoc_pair(&state.bcoc_low_input, &state.bcoc_high_input);
            let has_sel = state
                .selected_bcoc_idx
                .is_some_and(|i| i < state.stats.bcoc_intervals.len());

            ui.vertical(|ui| {
                ui.add_space(18.0);
                if ui
                    .add_enabled(
                        parsed.is_some(),
                        egui::Button::new(t!("action-add")).min_size(vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    if let Some((lo, hi)) = parsed {
                        state.stats.bcoc_intervals.push((lo, hi));
                        state.bcoc_low_input.clear();
                        state.bcoc_high_input.clear();
                        state.selected_bcoc_idx = None;
                    }
                }
                ui.add_space(3.0);
                if ui
                    .add_enabled(
                        has_sel && parsed.is_some(),
                        egui::Button::new(t!("action-change")).min_size(vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    if let (Some(idx), Some(pair)) = (state.selected_bcoc_idx, parsed) {
                        if let Some(slot) = state.stats.bcoc_intervals.get_mut(idx) {
                            *slot = pair;
                        }
                    }
                }
                ui.add_space(3.0);
                if ui
                    .add_enabled(
                        has_sel,
                        egui::Button::new(t!("action-remove")).min_size(vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    if let Some(idx) = state.selected_bcoc_idx {
                        if idx < state.stats.bcoc_intervals.len() {
                            state.stats.bcoc_intervals.remove(idx);
                            state.selected_bcoc_idx = None;
                        }
                    }
                }
            });

            ui.add_space(6.0);

            ui.vertical(|ui| {
                ui.label(t!("dialog-ratio-bcoc-pairs"));
                egui::Frame::none()
                    .fill(Tokens::bg_panel())
                    .stroke(egui::Stroke::new(1.0_f32, Tokens::border()))
                    .rounding(2.0)
                    .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(162.0, 82.0));
                        ui.set_max_size(vec2(162.0, 82.0));
                        egui::ScrollArea::vertical()
                            .id_salt("ratio_bcoc_list")
                            .max_height(82.0)
                            .show(ui, |ui| {
                                for (idx, (lo, hi)) in state.stats.bcoc_intervals.iter().enumerate()
                                {
                                    let is_sel = state.selected_bcoc_idx == Some(idx);
                                    if ui
                                        .selectable_label(is_sel, format!("{lo} - {hi}"))
                                        .clicked()
                                    {
                                        state.selected_bcoc_idx = Some(idx);
                                        state.bcoc_low_input = format!("{lo}");
                                        state.bcoc_high_input = format!("{hi}");
                                    }
                                }
                            });
                    });
            });
        });
    });
}

fn render_wcoc_box(ui: &mut egui::Ui, state: &mut RatioDialogState) {
    GroupBox::new(t!("dialog-ratio-wcoc-title")).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                vec2(125.0, 20.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(t!("dialog-ratio-wcoc-pct"));
                },
            );
            ui.add(egui::TextEdit::singleline(&mut state.wcoc_input).desired_width(125.0));
        });
        ui.add_space(29.0);

        ui.horizontal(|ui| {
            let parsed = parse_wcoc_pct(&state.wcoc_input);
            let has_sel = state
                .selected_wcoc_idx
                .is_some_and(|i| i < state.stats.wcoc_percents.len());

            ui.vertical(|ui| {
                ui.add_space(18.0);
                if ui
                    .add_enabled(
                        parsed.is_some(),
                        egui::Button::new(t!("action-add")).min_size(vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    if let Some(v) = parsed {
                        if !state
                            .stats
                            .wcoc_percents
                            .iter()
                            .any(|x| (x - v).abs() < 1e-9)
                        {
                            state.stats.wcoc_percents.push(v);
                        }
                        state.wcoc_input.clear();
                        state.selected_wcoc_idx = None;
                    }
                }
                ui.add_space(3.0);
                if ui
                    .add_enabled(
                        has_sel && parsed.is_some(),
                        egui::Button::new(t!("action-change")).min_size(vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    if let (Some(idx), Some(v)) = (state.selected_wcoc_idx, parsed) {
                        if let Some(slot) = state.stats.wcoc_percents.get_mut(idx) {
                            *slot = v;
                        }
                    }
                }
                ui.add_space(3.0);
                if ui
                    .add_enabled(
                        has_sel,
                        egui::Button::new(t!("action-remove")).min_size(vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    if let Some(idx) = state.selected_wcoc_idx {
                        if idx < state.stats.wcoc_percents.len() {
                            state.stats.wcoc_percents.remove(idx);
                            state.selected_wcoc_idx = None;
                        }
                    }
                }
            });

            ui.add_space(6.0);

            ui.vertical(|ui| {
                ui.label(t!("dialog-ratio-wcoc-list"));
                egui::Frame::none()
                    .fill(Tokens::bg_panel())
                    .stroke(egui::Stroke::new(1.0_f32, Tokens::border()))
                    .rounding(2.0)
                    .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(162.0, 82.0));
                        ui.set_max_size(vec2(162.0, 82.0));
                        egui::ScrollArea::vertical()
                            .id_salt("ratio_wcoc_list")
                            .max_height(82.0)
                            .show(ui, |ui| {
                                for (idx, pct) in state.stats.wcoc_percents.iter().enumerate() {
                                    let is_sel = state.selected_wcoc_idx == Some(idx);
                                    if ui.selectable_label(is_sel, format!("{pct}")).clicked() {
                                        state.selected_wcoc_idx = Some(idx);
                                        state.wcoc_input = format!("{pct}");
                                    }
                                }
                            });
                    });
            });
        });
    });
}

pub fn render_statistics_subdialog(ctx: &egui::Context, state: &mut RatioDialogState) {
    let mut sub_open = true;
    DialogShell::compute(t!("dialog-ratio-statistics-title")).show(ctx, &mut sub_open, |ui| {
        ui.horizontal(|ui| {
            // Left: Central Tendency
            ui.allocate_ui_with_layout(
                vec2(205.0, 146.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    GroupBox::new(t!("dialog-ratio-central-tendency")).show(ui, |ui| {
                        ui.checkbox(&mut state.stats.median, t!("dialog-ratio-stat-median"));
                        ui.checkbox(&mut state.stats.mean, t!("dialog-ratio-stat-mean"));
                        ui.checkbox(
                            &mut state.stats.weighted_mean,
                            t!("dialog-ratio-stat-weighted-mean"),
                        );
                        ui.separator();
                        ui.checkbox(&mut state.stats.ci, t!("dialog-ratio-stat-ci"));
                        ui.add_enabled_ui(state.stats.ci, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_space(18.0);
                                ui.label(t!("dialog-ratio-ci-level"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut state.ci_level_str)
                                        .desired_width(48.0),
                                );
                                ui.label("%");
                            });
                        });
                    });
                },
            );

            ui.add_space(8.0);

            // Right: Dispersion (2 columns)
            ui.allocate_ui_with_layout(
                vec2(385.0, 146.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    GroupBox::new(t!("dialog-ratio-dispersion")).show(ui, |ui| {
                        ui.columns(2, |cols| {
                            cols[0].checkbox(&mut state.stats.aad, t!("dialog-ratio-stat-aad"));
                            cols[0].checkbox(&mut state.stats.cod, t!("dialog-ratio-stat-cod"));
                            cols[0].checkbox(&mut state.stats.prd, t!("dialog-ratio-stat-prd"));
                            cols[0].checkbox(&mut state.stats.mdcov, t!("dialog-ratio-stat-mdcov"));
                            cols[0].checkbox(&mut state.stats.mncov, t!("dialog-ratio-stat-mncov"));

                            cols[1]
                                .checkbox(&mut state.stats.std_dev, t!("dialog-ratio-stat-stddev"));
                            cols[1].checkbox(&mut state.stats.range, t!("dialog-ratio-stat-range"));
                            cols[1].checkbox(&mut state.stats.min, t!("dialog-ratio-stat-min"));
                            cols[1].checkbox(&mut state.stats.max, t!("dialog-ratio-stat-max"));
                        });
                        ui.add_space(8.0);
                    });
                },
            );
        });

        ui.add_space(8.0);

        // Concentration Index
        GroupBox::new(t!("dialog-ratio-concentration")).show(ui, |ui| {
            ui.columns(2, |cols| {
                render_bcoc_box(&mut cols[0], state);
                render_wcoc_box(&mut cols[1], state);
            });
        });

        ui.add_space(8.0);
        let sub_action = SubdialogActionBar::new(true).show(ui);
        match sub_action {
            SubdialogAction::Continue | SubdialogAction::Cancel => {
                state.show_statistics = false;
            }
            SubdialogAction::Help | SubdialogAction::None => {}
        }
    });
    if !sub_open {
        state.show_statistics = false;
    }
}

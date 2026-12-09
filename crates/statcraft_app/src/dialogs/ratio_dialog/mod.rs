pub mod state;
pub mod statistics_subdialog;

pub use state::{RatioDialogAction, RatioDialogState, RatioOutfileMode};

use super::common::{
    format_var_display, render_variable_list_panel, ActionBarAction, DialogActionBar, DialogShell,
    GroupBox, ListEvent, SubdialogSidebar, TransferButton, VariableListItem,
};
use crate::theme::Tokens;
use egui::vec2;
use statcraft_algo::RatioGroupSort;
use statcraft_core::DataSet;
use statcraft_i18n::t;

fn render_single_var_slot(
    ui: &mut egui::Ui,
    id_salt: &str,
    var_name: Option<&str>,
    is_selected: &mut bool,
    ds: &DataSet,
) {
    let display = var_name.map(|name| {
        let label = ds
            .dictionary
            .find_index(name)
            .and_then(|i| ds.dictionary.get(i))
            .map(|m| m.label.as_str())
            .unwrap_or("");
        format_var_display(name, label)
    });

    egui::Frame::none()
        .fill(Tokens::bg_panel())
        .stroke(egui::Stroke::new(1.0_f32, Tokens::border()))
        .rounding(2.0)
        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
        .show(ui, |ui| {
            ui.set_min_size(vec2(184.0, 18.0));
            ui.set_max_size(vec2(184.0, 18.0));
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if let Some(text) = display {
                    let color = if *is_selected {
                        Tokens::accent()
                    } else {
                        Tokens::text_primary()
                    };
                    let resp = ui
                        .add(
                            egui::Label::new(egui::RichText::new(&text).color(color))
                                .truncate()
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text(&text);
                    if resp.clicked() {
                        *is_selected = !*is_selected;
                    }
                }
            });
        });
    let _ = id_salt;
}

pub fn render_ratio_dialog(
    ctx: &egui::Context,
    dataset: Option<&DataSet>,
    state: &mut RatioDialogState,
) -> RatioDialogAction {
    if !state.is_open {
        return RatioDialogAction::None;
    }

    let ds = match dataset {
        Some(d) => d,
        None => {
            state.is_open = false;
            return RatioDialogAction::None;
        }
    };

    if state.show_statistics {
        statistics_subdialog::render_statistics_subdialog(ctx, state);
    }

    let available_vars: Vec<(usize, String, String, statcraft_core::Measure, bool)> = (0..ds
        .col_count())
        .filter_map(|col_idx| {
            ds.dictionary.get(col_idx).and_then(|meta| {
                let used = state.numerator.as_deref() == Some(meta.name.as_str())
                    || state.denominator.as_deref() == Some(meta.name.as_str())
                    || state.group_var.as_deref() == Some(meta.name.as_str());
                if !used {
                    Some((
                        col_idx,
                        meta.name.clone(),
                        meta.label.clone(),
                        meta.measure,
                        meta.var_type.is_numeric(),
                    ))
                } else {
                    None
                }
            })
        })
        .collect();

    let mut action = RatioDialogAction::None;
    let mut close_dialog = false;
    let mut main_open = true;

    DialogShell::standard(t!("dialog-ratio-title")).show(ctx, &mut main_open, |ui| {
        let ok_enabled = state.numerator.is_some() && state.denominator.is_some();

        ui.horizontal(|ui| {
            let source_items: Vec<VariableListItem> = available_vars
                .iter()
                .enumerate()
                .map(|(idx, (_, name, label, measure, _))| VariableListItem {
                    name,
                    display_text: format_var_display(name, label),
                    measure: *measure,
                    is_selected: state.source_selected == Some(idx),
                })
                .collect();

            let src_event = render_variable_list_panel(
                ui,
                t!("dialog-variables-source"),
                vec2(190.0, 224.0),
                "ratio_source_vars",
                &source_items,
            );

            match src_event {
                ListEvent::Clicked(idx) => {
                    state.source_selected = Some(idx);
                    state.target_num_selected = false;
                    state.target_denom_selected = false;
                    state.target_group_selected = false;
                }
                ListEvent::DoubleClicked(idx) => {
                    if let Some((_, name, _, _, is_num)) = available_vars.get(idx) {
                        if *is_num && state.numerator.is_none() {
                            state.numerator = Some(name.clone());
                        } else if *is_num && state.denominator.is_none() {
                            state.denominator = Some(name.clone());
                        } else if state.group_var.is_none() {
                            state.group_var = Some(name.clone());
                        }
                        state.source_selected = None;
                    }
                }
                ListEvent::None => {}
            }

            ui.add_space(6.0);

            let selected_is_numeric = state
                .source_selected
                .and_then(|i| available_vars.get(i))
                .map(|v| v.4)
                .unwrap_or(false);

            ui.allocate_ui_with_layout(
                vec2(236.0, 224.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    // Numerator slot
                    ui.label(t!("dialog-ratio-numerator"));
                    ui.horizontal(|ui| {
                        let to_num = selected_is_numeric && state.numerator.is_none();
                        let from_num = state.target_num_selected && state.numerator.is_some();
                        let btn = if from_num {
                            TransferButton::to_source(true)
                        } else {
                            TransferButton::to_target(to_num)
                        };
                        if btn.show(ui).clicked() {
                            if from_num {
                                state.numerator = None;
                                state.target_num_selected = false;
                            } else if let Some(idx) = state.source_selected {
                                if let Some((_, name, _, _, true)) = available_vars.get(idx) {
                                    state.numerator = Some(name.clone());
                                    state.source_selected = None;
                                }
                            }
                        }
                        render_single_var_slot(
                            ui,
                            "ratio_num_slot",
                            state.numerator.as_deref(),
                            &mut state.target_num_selected,
                            ds,
                        );
                    });

                    ui.add_space(6.0);

                    // Denominator slot
                    ui.label(t!("dialog-ratio-denominator"));
                    ui.horizontal(|ui| {
                        let to_den = selected_is_numeric && state.denominator.is_none();
                        let from_den = state.target_denom_selected && state.denominator.is_some();
                        let btn = if from_den {
                            TransferButton::to_source(true)
                        } else {
                            TransferButton::to_target(to_den)
                        };
                        if btn.show(ui).clicked() {
                            if from_den {
                                state.denominator = None;
                                state.target_denom_selected = false;
                            } else if let Some(idx) = state.source_selected {
                                if let Some((_, name, _, _, true)) = available_vars.get(idx) {
                                    state.denominator = Some(name.clone());
                                    state.source_selected = None;
                                }
                            }
                        }
                        render_single_var_slot(
                            ui,
                            "ratio_den_slot",
                            state.denominator.as_deref(),
                            &mut state.target_denom_selected,
                            ds,
                        );
                    });

                    ui.add_space(6.0);

                    // Group variable slot
                    ui.label(t!("dialog-ratio-group-var"));
                    ui.horizontal(|ui| {
                        let to_grp = state.source_selected.is_some() && state.group_var.is_none();
                        let from_grp = state.target_group_selected && state.group_var.is_some();
                        let btn = if from_grp {
                            TransferButton::to_source(true)
                        } else {
                            TransferButton::to_target(to_grp)
                        };
                        if btn.show(ui).clicked() {
                            if from_grp {
                                state.group_var = None;
                                state.target_group_selected = false;
                            } else if let Some(idx) = state.source_selected {
                                if let Some((_, name, _, _, _)) = available_vars.get(idx) {
                                    state.group_var = Some(name.clone());
                                    state.source_selected = None;
                                }
                            }
                        }
                        render_single_var_slot(
                            ui,
                            "ratio_grp_slot",
                            state.group_var.as_deref(),
                            &mut state.target_group_selected,
                            ds,
                        );
                    });

                    ui.add_space(4.0);
                    ui.add_enabled_ui(state.group_var.is_some(), |ui| {
                        ui.indent("ratio_sort_indent", |ui| {
                            ui.radio_value(
                                &mut state.group_sort,
                                RatioGroupSort::Ascending,
                                t!("dialog-ratio-sort-ascending"),
                            );
                            ui.radio_value(
                                &mut state.group_sort,
                                RatioGroupSort::Descending,
                                t!("dialog-ratio-sort-descending"),
                            );
                            ui.radio_value(
                                &mut state.group_sort,
                                RatioGroupSort::Nosort,
                                t!("dialog-ratio-sort-nosort"),
                            );
                        });
                    });

                    ui.add_space(4.0);
                    ui.checkbox(
                        &mut state.display_results,
                        t!("dialog-ratio-display-results"),
                    );
                },
            );

            ui.add_space(6.0);

            ui.allocate_ui_with_layout(
                vec2(SubdialogSidebar::BUTTON_WIDTH, 224.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    if SubdialogSidebar::button(ui, t!("dialog-btn-statistics"), true).clicked() {
                        state.show_statistics = true;
                    }
                },
            );
        });

        ui.add_space(4.0);

        // Save results (/OUTFILE)
        GroupBox::new(t!("dialog-ratio-save-results-group")).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut state.save_results, t!("dialog-ratio-save-results"));
                ui.add_enabled_ui(state.save_results, |ui| {
                    ui.radio_value(
                        &mut state.outfile_mode,
                        RatioOutfileMode::Dataset,
                        t!("dialog-ratio-outfile-dataset"),
                    );
                    ui.radio_value(
                        &mut state.outfile_mode,
                        RatioOutfileMode::File,
                        t!("dialog-ratio-outfile-file"),
                    );
                });
            });
            if state.save_results {
                ui.horizontal(|ui| match state.outfile_mode {
                    RatioOutfileMode::Dataset => {
                        ui.label(t!("dialog-ratio-outfile-name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut state.outfile_dataset_name)
                                .desired_width(180.0),
                        );
                    }
                    RatioOutfileMode::File => {
                        ui.label(t!("dialog-ratio-outfile-path"));
                        ui.add(
                            egui::TextEdit::singleline(&mut state.outfile_file_path)
                                .desired_width(240.0),
                        );
                        if ui.button(t!("action-browse")).clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("CSV", &["csv"])
                                .add_filter("StatCraft Container", &["stc"])
                                .save_file()
                            {
                                state.outfile_file_path = path.display().to_string();
                            }
                        }
                    }
                });
            }
        });

        ui.add_space(8.0);
        let bar_action = DialogActionBar::new(ok_enabled).show(ui);
        match bar_action {
            ActionBarAction::Ok => {
                if let Some(opts) = state.to_options() {
                    action = RatioDialogAction::Run(opts);
                    close_dialog = true;
                }
            }
            ActionBarAction::Paste => {
                if let Some(opts) = state.to_options() {
                    action = RatioDialogAction::Paste(opts);
                    close_dialog = true;
                }
            }
            ActionBarAction::Reset => {
                state.reset();
            }
            ActionBarAction::Cancel => {
                close_dialog = true;
            }
            ActionBarAction::Help | ActionBarAction::None => {}
        }
    });

    if !main_open || close_dialog {
        state.is_open = false;
        state.show_statistics = false;
    }

    action
}

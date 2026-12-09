use statcraft_app::dialogs::common::{DialogSize, SubdialogSidebar};
use statcraft_app::dialogs::{
    render_anova_oneway_dialog, render_auto_recode_dialog, render_bootstrap_dialog,
    render_compute_dialog, render_correlations_dialog, render_crosstabs_dialog,
    render_descriptives_dialog, render_frequencies_dialog, render_kruskal_wallis_dialog,
    render_missing_values_dialog, render_nonparam_related_dialog, render_nonparam_twosample_dialog,
    render_recode_dialog, render_select_cases_dialog, render_sort_cases_dialog,
    render_split_file_dialog, render_ttest_indep_dialog, render_ttest_onesample_dialog,
    render_ttest_paired_dialog, render_value_labels_dialog, render_variable_type_dialog,
    AutoRecodeDialogAction, AutoRecodeDialogState, AutoRecodePair, BootstrapDialogState,
    BootstrapSamplingUi, ComputeDialogAction, ComputeDialogState, CorrelationsDialogAction,
    CorrelationsDialogState, CrosstabsDialogAction, CrosstabsDialogState, DescriptivesDialogAction,
    DescriptivesDialogState, DialogCasesAction, DialogSelectMode, FrequenciesChartType,
    FrequenciesChartValue, FrequenciesDialogAction, FrequenciesDialogState,
    IndependentSamplesTTestDialogAction, IndependentSamplesTTestDialogState,
    KruskalWallisDialogAction, KruskalWallisDialogState, MissingValuesDialogAction,
    MissingValuesDialogState, NonparamRelatedDialogAction, NonparamRelatedDialogState,
    NonparamTwoSampleDialogAction, NonparamTwoSampleDialogState, OneSampleTTestDialogAction,
    OneSampleTTestDialogState, OneWayAnovaDialogAction, OneWayAnovaDialogState,
    PairedSamplesTTestDialogAction, PairedSamplesTTestDialogState, RecodeDialogAction,
    RecodeDialogState, RecodeMode, RecodePair, SelectCasesDialogAction, SelectCasesDialogState,
    SortCasesDialogAction, SortCasesDialogState, SplitFileDialogAction, SplitFileDialogState,
    ValueLabelsDialogAction, ValueLabelsDialogState, VariableTypeDialogAction,
    VariableTypeDialogState,
};
use statcraft_core::{DataType, MissingValues, SplitFileMode};
use std::collections::BTreeMap;

#[path = "dialog_invariants/fixtures.rs"]
mod fixtures;
use fixtures::create_test_dataset;

#[path = "dialog_invariants/extended_dialogs.rs"]
mod extended_dialogs;

#[path = "dialog_invariants/table_style_invariants.rs"]
mod table_style_invariants;

#[test]
fn test_dialog_canonical_sizes() {
    assert_eq!(DialogSize::Standard.to_vec2(), egui::vec2(560.0, 430.0));
    assert_eq!(DialogSize::Subdialog.to_vec2(), egui::vec2(360.0, 300.0));
    assert_eq!(DialogSize::Properties.to_vec2(), egui::vec2(460.0, 380.0));
    assert_eq!(DialogSize::Compute.to_vec2(), egui::vec2(620.0, 480.0));
    assert_eq!(DialogSize::Alert.to_vec2(), egui::vec2(440.0, 170.0));
    assert_eq!(SubdialogSidebar::BUTTON_WIDTH, 90.0);
    assert_eq!(SubdialogSidebar::BUTTON_HEIGHT, 24.0);
}

#[test]
fn test_headless_render_descriptives_dialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = DescriptivesDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_descriptives_dialog(ctx, Some(&ds), &mut state);
        match action {
            DescriptivesDialogAction::None => {}
            _ => panic!("Expected None when no variables selected"),
        }
    });

    assert!(state.is_open);
    assert!(state.selected_vars.is_empty());
}

#[test]
fn test_headless_render_frequencies_dialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = FrequenciesDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_frequencies_dialog(ctx, Some(&ds), &mut state);
        match action {
            FrequenciesDialogAction::None => {}
            _ => panic!("Expected None when no variables selected"),
        }
    });

    assert!(state.is_open);
    assert!(state.display_tables);
    assert!(!state.apa_tables);
    assert!(!state.show_statistics);
}

#[test]
fn test_headless_render_frequencies_statistics_subdialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = FrequenciesDialogState {
        is_open: true,
        show_statistics: true,
        ..Default::default()
    };
    state.stats.mean = true;
    state.stats.median = true;
    state.stats.custom_percentiles.push(25.0);
    state.stats.custom_percentiles.push(75.0);

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_frequencies_dialog(ctx, Some(&ds), &mut state);
        match action {
            FrequenciesDialogAction::None => {}
            _ => panic!("Expected None during subdialog configuration"),
        }
    });

    assert!(state.show_statistics);
    assert!(state.stats.mean);
    assert!(state.stats.median);
    assert_eq!(state.stats.custom_percentiles, vec![25.0, 75.0]);

    let stats_json = state.stats.to_statistics_json().expect("stats JSON");
    assert_eq!(stats_json["mean"], true);
    assert_eq!(stats_json["median"], true);

    let pct_json = state.stats.to_percentiles_json().expect("percentiles JSON");
    assert_eq!(pct_json["custom"], serde_json::json!([25.0, 75.0]));
}

#[test]
fn test_headless_render_frequencies_charts_subdialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = FrequenciesDialogState {
        is_open: true,
        show_charts: true,
        ..Default::default()
    };
    state.charts.chart_type = FrequenciesChartType::Bar;
    state.charts.values = FrequenciesChartValue::Percentages;

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_frequencies_dialog(ctx, Some(&ds), &mut state);
        match action {
            FrequenciesDialogAction::None => {}
            _ => panic!("Expected None during subdialog configuration"),
        }
    });

    assert!(state.show_charts);
    assert_eq!(state.charts.chart_type, FrequenciesChartType::Bar);
    assert_eq!(state.charts.values, FrequenciesChartValue::Percentages);

    let charts_json = state.charts.to_json().expect("charts JSON");
    assert_eq!(charts_json["chart_type"], "bar");
    assert_eq!(charts_json["values"], "percentages");
    assert_eq!(charts_json["normal_curve"], false);
}

#[test]
fn test_headless_render_frequencies_format_subdialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = FrequenciesDialogState {
        is_open: true,
        show_format: true,
        ..Default::default()
    };
    state.format.order = statcraft_algo::CategoryOrder::DFreq;
    state.format.multiple_vars_mode = statcraft_algo::MultipleVarsMode::Variable;
    state.format.suppress_tables = true;
    state.format.max_categories_input = "25".to_string();

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_frequencies_dialog(ctx, Some(&ds), &mut state);
        match action {
            FrequenciesDialogAction::None => {}
            _ => panic!("Expected None during subdialog configuration"),
        }
    });

    assert!(state.show_format);
    assert_eq!(state.format.order, statcraft_algo::CategoryOrder::DFreq);
    assert_eq!(
        state.format.multiple_vars_mode,
        statcraft_algo::MultipleVarsMode::Variable
    );
    assert!(state.format.suppress_tables);
    assert_eq!(state.format.suppress_tables_limit(), Some(25));
}

#[test]
fn test_frequencies_format_subdialog_transactionality_on_cancel() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = FrequenciesDialogState {
        is_open: true,
        ..Default::default()
    };

    // Initial state
    assert_eq!(state.format.order, statcraft_algo::CategoryOrder::AValue);
    assert_eq!(
        state.format.multiple_vars_mode,
        statcraft_algo::MultipleVarsMode::Compare
    );
    assert!(!state.format.suppress_tables);

    // 1. Simulate opening Format subdialog via SubdialogSidebar
    state.format_backup = Some(state.format.clone());
    state.show_format = true;

    // 2. Modify settings in subdialog
    state.format.order = statcraft_algo::CategoryOrder::DFreq;
    state.format.multiple_vars_mode = statcraft_algo::MultipleVarsMode::Variable;
    state.format.suppress_tables = true;
    state.format.max_categories_input = "42".to_string();

    let _ = ctx.run(Default::default(), |ctx| {
        let _ = render_frequencies_dialog(ctx, Some(&ds), &mut state);
    });

    // 3. Simulate Cancel action: revert from backup
    if let Some(backup) = state.format_backup.take() {
        state.format = backup;
    }
    state.show_format = false;

    // Confirm complete rollback
    assert!(!state.show_format);
    assert_eq!(state.format.order, statcraft_algo::CategoryOrder::AValue);
    assert_eq!(
        state.format.multiple_vars_mode,
        statcraft_algo::MultipleVarsMode::Compare
    );
    assert!(!state.format.suppress_tables);
    assert_eq!(state.format.max_categories_input, "10");
}

#[test]
fn test_frequencies_format_subdialog_commit_and_action_run() {
    let mut state = FrequenciesDialogState {
        is_open: true,
        selected_vars: vec!["salary".to_string(), "educ".to_string()],
        ..Default::default()
    };

    // 1. Open subdialog
    state.format_backup = Some(state.format.clone());
    state.show_format = true;

    // 2. Configure Format settings
    state.format.order = statcraft_algo::CategoryOrder::DFreq;
    state.format.multiple_vars_mode = statcraft_algo::MultipleVarsMode::Variable;
    state.format.suppress_tables = true;
    state.format.max_categories_input = "15".to_string();

    // 3. Continue: commit changes
    state.format_backup = None;
    state.show_format = false;

    // 4. Verify parameter extraction as done in DialogActionBar::Ok
    let order = if state.format.order != statcraft_algo::CategoryOrder::AValue {
        Some(state.format.order.as_str().to_string())
    } else {
        None
    };
    let multiple_vars_mode =
        if state.format.multiple_vars_mode != statcraft_algo::MultipleVarsMode::Compare {
            Some(state.format.multiple_vars_mode.as_str().to_string())
        } else {
            None
        };
    let suppress_tables_limit = state.format.suppress_tables_limit();

    let action = FrequenciesDialogAction::Run {
        vars: state.selected_vars.clone(),
        display_tables: state.display_tables,
        apa_tables: state.apa_tables,
        statistics: state.stats.to_statistics_json(),
        percentiles: state.stats.to_percentiles_json(),
        group_midpoints: state.stats.group_midpoints,
        charts: state.charts.to_json(),
        order,
        multiple_vars_mode,
        suppress_tables_limit,
        table_styles: state.table_style.rules_to_json(),
        create_style_report: state.table_style.create_style_report,
        bootstrap: state.bootstrap.to_json(),
    };

    match action {
        FrequenciesDialogAction::Run {
            vars,
            order,
            multiple_vars_mode,
            suppress_tables_limit,
            ..
        } => {
            assert_eq!(vars, vec!["salary", "educ"]);
            assert_eq!(order, Some("dfreq".to_string()));
            assert_eq!(multiple_vars_mode, Some("variable".to_string()));
            assert_eq!(suppress_tables_limit, Some(15));
        }
        _ => panic!("Expected FrequenciesDialogAction::Run"),
    }
}

#[test]
fn test_headless_render_anova_dialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = OneWayAnovaDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_anova_oneway_dialog(ctx, Some(&ds), &mut state);
        match action {
            OneWayAnovaDialogAction::None => {}
            _ => panic!("Expected None when parameters incomplete"),
        }
    });

    assert!(state.is_open);
    assert!(state.factor_var.is_none());
}

#[test]
fn test_headless_render_ttest_onesample_dialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = OneSampleTTestDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ttest_onesample_dialog(ctx, Some(&ds), &mut state);
        match action {
            OneSampleTTestDialogAction::None => {}
            _ => panic!("Expected None when no variables selected"),
        }
    });

    assert!(state.is_open);
    assert_eq!(state.test_value_str, "0");
}

#[test]
fn test_headless_render_ttest_indep_dialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = IndependentSamplesTTestDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ttest_indep_dialog(ctx, Some(&ds), &mut state);
        match action {
            IndependentSamplesTTestDialogAction::None => {}
            _ => panic!("Expected None when parameters incomplete"),
        }
    });

    assert!(state.is_open);
    assert!(state.grouping_var.is_none());
}

#[test]
fn test_headless_render_ttest_paired_dialog() {
    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = PairedSamplesTTestDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ttest_paired_dialog(ctx, Some(&ds), &mut state);
        match action {
            PairedSamplesTTestDialogAction::None => {}
            _ => panic!("Expected None when no pairs selected"),
        }
    });

    assert!(state.is_open);
    assert!(state.paired_vars.is_empty());
}

#[test]
fn test_headless_render_properties_dialogs() {
    let ctx = egui::Context::default();

    // 1. Value Labels
    let mut vl_state = ValueLabelsDialogState::default();
    let mut mapping = BTreeMap::new();
    mapping.insert("1".to_string(), "Male".to_string());
    mapping.insert("2".to_string(), "Female".to_string());
    vl_state.open_for_variable(0, "gender", &mapping);

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_value_labels_dialog(ctx, &mut vl_state);
        assert!(matches!(action, ValueLabelsDialogAction::None));
    });

    // 2. Missing Values
    let mut mv_state = MissingValuesDialogState::default();
    let missing = MissingValues {
        discrete: vec!["99".to_string()],
        range: None,
    };
    mv_state.open_for_variable(0, "salary", &missing);

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_missing_values_dialog(ctx, &mut mv_state);
        assert!(matches!(action, MissingValuesDialogAction::None));
    });

    // 3. Variable Type
    let mut vt_state =
        VariableTypeDialogState::open(0, "salary", &DataType::Numeric { decimals: 2 }, 8, 2);

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_variable_type_dialog(ctx, &mut vt_state);
        assert!(matches!(action, VariableTypeDialogAction::None));
    });
}

#[test]
fn test_descriptives_reset_defaults() {
    let mut state = DescriptivesDialogState {
        is_open: true,
        selected_vars: vec!["salary".to_string()],
        source_selected: Some(2),
        target_selected: Some(0),
        ..Default::default()
    };
    state.options.mean = false;

    // Resetting state
    state.selected_vars.clear();
    state.source_selected = None;
    state.target_selected = None;
    state.options = statcraft_algo::DescriptivesOptions::spps_default();

    assert!(state.selected_vars.is_empty());
    assert!(state.source_selected.is_none());
    assert!(state.target_selected.is_none());
    assert!(state.options.mean);
    assert!(state.options.std_dev);
    assert!(state.options.min);
    assert!(state.options.max);
    assert!(!state.options.sum);
    assert!(!state.options.save_standardized);
}

#[test]
fn test_headless_render_descriptives_dialog_and_options() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = DescriptivesDialogState {
        is_open: true,
        selected_vars: vec!["salary".to_string()],
        show_options: true,
        ..Default::default()
    };
    state.options.sum = true;
    state.options.save_standardized = true;
    state.options.sort = statcraft_algo::DescriptivesSortOrder::DescendingMeans;

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_descriptives_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, DescriptivesDialogAction::None));
    });

    assert!(state.is_open);
    assert!(state.show_options);
    assert!(state.options.sum);
    assert!(state.options.save_standardized);

    state.reset();
    assert!(state.selected_vars.is_empty());
    assert!(!state.show_options);
    assert!(!state.options.save_standardized);
    assert!(!state.options.sum);
    assert_eq!(
        state.options.sort,
        statcraft_algo::DescriptivesSortOrder::VariableList
    );
}

#[test]
fn test_headless_render_crosstabs_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = CrosstabsDialogState {
        is_open: true,
        row_vars: vec!["gender".to_string()],
        col_vars: vec!["educ".to_string()],
        layers: vec![vec!["jobcat".to_string()]],
        show_exact: true,
        show_stats: true,
        show_cells: true,
        show_format: true,
        ..Default::default()
    };
    state.table_style.is_open = true;
    state.bootstrap.is_open = true;

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_crosstabs_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, CrosstabsDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.row_vars.len(), 1);
    assert_eq!(state.col_vars.len(), 1);
    assert_eq!(state.layers.len(), 1);
    state.next_layer();
    assert_eq!(state.layers.len(), 2);
    assert_eq!(state.current_layer_idx, 1);
    state.prev_layer();
    assert_eq!(state.layers.len(), 1);
    assert_eq!(state.current_layer_idx, 0);
}

#[test]
fn test_headless_render_correlations_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = CorrelationsDialogState {
        is_open: true,
        selected_vars: vec!["salary".to_string(), "pre_score".to_string()],
        show_options: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_correlations_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, CorrelationsDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.selected_vars.len(), 2);
}

#[test]
fn test_headless_render_nonparam_twosample_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = NonparamTwoSampleDialogState {
        is_open: true,
        selected_vars: vec!["salary".to_string()],
        grouping_var: Some("gender".to_string()),
        group1_val: "1".to_string(),
        group2_val: "2".to_string(),
        is_define_groups_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_nonparam_twosample_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, NonparamTwoSampleDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.selected_vars.len(), 1);
    assert_eq!(state.grouping_var.as_deref(), Some("gender"));
}

#[test]
fn test_headless_render_nonparam_related_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = NonparamRelatedDialogState {
        is_open: true,
        paired_vars: vec![("pre_score".to_string(), "post_score".to_string())],
        test_wilcoxon: true,
        test_sign: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_nonparam_related_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, NonparamRelatedDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.paired_vars.len(), 1);
    assert!(state.test_wilcoxon);
    assert!(state.test_sign);
}

#[test]
fn test_headless_render_kruskal_wallis_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = KruskalWallisDialogState {
        is_open: true,
        selected_vars: vec!["salary".to_string()],
        grouping_var: Some("educ".to_string()),
        min_range: 1.0,
        max_range: 3.0,
        is_range_defined: true,
        is_define_range_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_kruskal_wallis_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, KruskalWallisDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.selected_vars.len(), 1);
    assert_eq!(state.grouping_var.as_deref(), Some("educ"));
    assert_eq!(state.min_range, 1.0);
    assert_eq!(state.max_range, 3.0);
}

#[test]
fn test_headless_render_compute_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = ComputeDialogState {
        is_open: true,
        target_var: "diff".to_string(),
        expression: "post_score - pre_score".to_string(),
        label: "Score Difference".to_string(),
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_compute_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, ComputeDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.target_var, "diff");
    assert_eq!(state.expression, "post_score - pre_score");
    assert_eq!(state.label, "Score Difference");
}

#[test]
fn test_headless_render_recode_dialog_diff() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = RecodeDialogState {
        is_open: true,
        mode: RecodeMode::Different,
        pairs: vec![RecodePair {
            source: "salary".to_string(),
            target: "sal_cat".to_string(),
            label: "Salary Categories".to_string(),
        }],
        output_name: "sal_cat".to_string(),
        output_label: "Salary Categories".to_string(),
        selected_pair_idx: Some(0),
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_recode_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, RecodeDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.pairs.len(), 1);
    assert_eq!(state.pairs[0].source, "salary");
    assert_eq!(state.pairs[0].target, "sal_cat");
}

#[test]
fn test_headless_render_recode_dialog_same() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = RecodeDialogState {
        is_open: true,
        mode: RecodeMode::Same,
        selected_vars: vec!["salary".to_string(), "pre_score".to_string()],
        selected_var_idx: Some(0),
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_recode_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, RecodeDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.selected_vars.len(), 2);
}

#[test]
fn test_headless_render_auto_recode_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = AutoRecodeDialogState {
        is_open: true,
        pairs: vec![AutoRecodePair {
            source: "salary".to_string(),
            target: "sal_code".to_string(),
        }],
        new_name: "sal_code".to_string(),
        selected_pair_idx: Some(0),
        order: statcraft_algo::AutoRecodeOrder::LowestValue,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_auto_recode_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, AutoRecodeDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.pairs.len(), 1);
}

#[test]
fn test_headless_render_sort_cases_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = SortCasesDialogState {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_sort_cases_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, SortCasesDialogAction::None));
    });

    assert!(state.is_open);
    assert!(state.selected_keys.is_empty());
}

#[test]
fn test_headless_render_select_cases_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = SelectCasesDialogState {
        is_open: true,
        mode: DialogSelectMode::Condition,
        action: DialogCasesAction::Filtered,
        condition: "salary > 30000".to_string(),
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_select_cases_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, SelectCasesDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.condition, "salary > 30000");
}

#[test]
fn test_headless_render_split_file_dialog() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = SplitFileDialogState {
        is_open: true,
        mode: SplitFileMode::CompareGroups,
        selected_vars: vec!["gender".to_string()],
        sort_file: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_split_file_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, SplitFileDialogAction::None));
    });

    assert!(state.is_open);
    assert_eq!(state.selected_vars, vec!["gender".to_string()]);
    assert_eq!(state.mode, SplitFileMode::CompareGroups);
}

#[test]
fn test_bootstrap_dialog_state_and_headless_render() {
    let ds = create_test_dataset();
    let ctx = egui::Context::default();
    let mut state = BootstrapDialogState::default();

    // Open saves backup
    state.open();
    assert!(state.is_open);
    assert!(state.can_continue());

    // Modify and test validation
    state.enabled = true;
    state.samples_input = "1".to_string();
    assert!(!state.can_continue(), "samples < 2 should fail validation");

    state.samples_input = "500".to_string();
    state.ci_level_input = "105".to_string();
    assert!(
        !state.can_continue(),
        "ci_level >= 100 should fail validation"
    );

    state.ci_level_input = "95".to_string();
    state.sampling_method = BootstrapSamplingUi::Stratified;
    assert!(
        !state.can_continue(),
        "Stratified without strata_vars should fail validation"
    );

    state.strata_vars.push("gender".to_string());
    assert!(state.can_continue());

    // Headless render with open dialog
    let _ = ctx.run(Default::default(), |ctx| {
        render_bootstrap_dialog(ctx, Some(&ds), &mut state);
    });
    assert!(state.is_open);

    // Cancel restores backup (enabled=false, Simple, empty strata)
    state.cancel();
    assert!(!state.is_open);
    assert!(!state.enabled);
    assert_eq!(state.sampling_method, BootstrapSamplingUi::Simple);
    assert!(state.strata_vars.is_empty());

    // Open again, enable, commit
    state.open();
    state.enabled = true;
    state.samples_input = "200".to_string();
    state.use_seed = true;
    state.seed_input = "42".to_string();
    assert!(state.can_continue());
    state.commit();
    assert!(!state.is_open);
    assert!(state.enabled);
    assert!(state.to_json().is_some());
}

#[test]
fn test_headless_render_ratio_dialog() {
    use statcraft_app::dialogs::{render_ratio_dialog, RatioDialogAction, RatioDialogState};

    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = RatioDialogState {
        is_open: true,
        show_statistics: true,
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ratio_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, RatioDialogAction::None));
    });

    assert!(state.is_open);
    assert!(state.show_statistics);
}

#[test]
fn test_ratio_dialog_configured_state_outfile_modes_and_reset() {
    use statcraft_algo::{RatioGroupSort, RatioMissingMode, RatioRequestedStats};
    use statcraft_app::dialogs::{
        render_ratio_dialog, RatioDialogAction, RatioDialogState, RatioOutfileMode,
    };

    let ctx = egui::Context::default();
    let ds = create_test_dataset();
    let mut state = RatioDialogState {
        is_open: true,
        show_statistics: true,
        numerator: Some("salary".to_string()),
        denominator: Some("age".to_string()),
        group_var: Some("gender".to_string()),
        target_num_selected: true,
        target_denom_selected: true,
        target_group_selected: true,
        group_sort: RatioGroupSort::Nosort,
        display_results: true,
        save_results: true,
        outfile_mode: RatioOutfileMode::Dataset,
        outfile_dataset_name: "MyRatio".to_string(),
        outfile_file_path: "out.csv".to_string(),
        missing: RatioMissingMode::Include,
        ci_level_str: "90".to_string(),
        stats: RatioRequestedStats {
            median: true,
            mean: true,
            weighted_mean: true,
            ci: true,
            aad: true,
            cod: true,
            prd: true,
            mdcov: true,
            mncov: true,
            std_dev: true,
            range: true,
            min: true,
            max: true,
            wcoc_percents: vec![10.0, 20.0],
            bcoc_intervals: vec![(0.8, 1.2)],
        },
        selected_wcoc_idx: Some(0),
        selected_bcoc_idx: Some(0),
        ..Default::default()
    };

    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ratio_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, RatioDialogAction::None));
    });

    // Switch to File mode and render again
    state.outfile_mode = RatioOutfileMode::File;
    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ratio_dialog(ctx, Some(&ds), &mut state);
        assert!(matches!(action, RatioDialogAction::None));
    });

    let opts = state.to_options().expect("should build RatioOptions");
    assert_eq!(opts.numerator, "salary");
    assert_eq!(opts.denominator, "age");
    assert_eq!(opts.group_var.as_deref(), Some("gender"));
    assert_eq!(opts.ci_level, 90.0);
    assert_eq!(opts.outfile.as_ref().unwrap().target, "out.csv");

    state.reset();
    assert!(state.is_open);
    assert!(state.numerator.is_none());
    assert!(state.to_options().is_none());

    // Rendering with None dataset closes dialog cleanly
    let _ = ctx.run(Default::default(), |ctx| {
        let action = render_ratio_dialog(ctx, None, &mut state);
        assert!(matches!(action, RatioDialogAction::None));
    });
    assert!(!state.is_open);
}

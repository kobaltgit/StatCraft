use statcraft_algo::{compute_ratio_statistics, RatioOptions, RatioRequestedStats};
use statcraft_app::views::output_view::{
    extract_item_tsv, ratio_to_tsv, render_output_view, OutputViewerState,
};
use statcraft_core::{DataSet, RawDataType, RawTable, RawValue};

#[test]
fn test_output_viewer_ratio_render_and_tsv() {
    let mut table = RawTable::empty();
    table.row_count = 4;
    let c0 = table.add_column("num", RawDataType::Numeric);
    table.columns[c0].values = vec![
        RawValue::Number(100.0),
        RawValue::Number(120.0),
        RawValue::Number(140.0),
        RawValue::Number(160.0),
    ];
    let c1 = table.add_column("den", RawDataType::Numeric);
    table.columns[c1].values = vec![RawValue::Number(100.0); 4];
    let c2 = table.add_column("grp", RawDataType::Text);
    table.columns[c2].values = vec![
        RawValue::Text("A".into()),
        RawValue::Text("A".into()),
        RawValue::Text("B".into()),
        RawValue::Text("B".into()),
    ];
    let ds = DataSet::from_raw_table(table).unwrap();

    let opts = RatioOptions {
        numerator: "num".into(),
        denominator: "den".into(),
        group_var: Some("grp".into()),
        print_stats: RatioRequestedStats {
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
            wcoc_percents: vec![10.0],
            bcoc_intervals: vec![(0.9, 1.3)],
        },
        ..Default::default()
    };
    let res = compute_ratio_statistics(&ds, &opts).unwrap();
    let item = statcraft_app::views::output_view::RatioOutputItem {
        result: res.clone(),
    };
    let tsv = ratio_to_tsv(&item);
    assert!(tsv.contains("num / den"));
    assert!(tsv.contains("A"));
    assert!(tsv.contains("B"));
    assert!(tsv.contains(&statcraft_i18n::t!("output-ratio-col-prd")));
    assert!(tsv.contains(&statcraft_i18n::t!("output-ratio-col-mdcov")));
    assert!(tsv.contains(&statcraft_i18n::t!("output-ratio-col-mncov")));

    let mut state = OutputViewerState::new();
    state.add_ratio(res, "RATIO STATISTICS num WITH den BY grp.".to_string());
    assert_eq!(state.procedures.len(), 1);
    assert_eq!(state.procedures[0].title_key, "output-ratio-title");
    assert!(!extract_item_tsv(&state.procedures[0].items[2].kind)
        .expect("ratio tsv")
        .is_empty());

    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            render_output_view(ui, &mut state);
        });
    });
}

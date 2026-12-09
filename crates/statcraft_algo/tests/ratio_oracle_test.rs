use statcraft_algo::{
    build_ratio_outfile_dataset, compute_ratio_statistics, RatioGroupSort, RatioMissingMode,
    RatioOptions, RatioRequestedStats,
};
use statcraft_core::{DataSet, MissingValues, RawDataType, RawTable, RawValue};

fn build_test_dataset() -> DataSet {
    let mut table = RawTable::empty();
    table.row_count = 10;
    let c0 = table.add_column("num", RawDataType::Numeric);
    table.columns[c0].values = vec![
        RawValue::Number(300.0),
        RawValue::Number(260.0),
        RawValue::Number(140.0),
        RawValue::Number(320.0),
        RawValue::Number(120.0),
        RawValue::Number(100.0),
        RawValue::Number(240.0),
        RawValue::Number(90.0),
        RawValue::Number(220.0),
        RawValue::Number(80.0),
    ];
    let c1 = table.add_column("den", RawDataType::Numeric);
    table.columns[c1].values = vec![
        RawValue::Number(200.0),
        RawValue::Number(200.0),
        RawValue::Number(100.0),
        RawValue::Number(200.0),
        RawValue::Number(100.0),
        RawValue::Number(100.0),
        RawValue::Number(200.0),
        RawValue::Number(100.0),
        RawValue::Number(200.0),
        RawValue::Number(100.0),
    ];
    let c2 = table.add_column("grp", RawDataType::Text);
    table.columns[c2].values = vec![
        RawValue::Text("B".into()),
        RawValue::Text("B".into()),
        RawValue::Text("B".into()),
        RawValue::Text("B".into()),
        RawValue::Text("B".into()),
        RawValue::Text("A".into()),
        RawValue::Text("A".into()),
        RawValue::Text("A".into()),
        RawValue::Text("A".into()),
        RawValue::Text("A".into()),
    ];
    let c3 = table.add_column("wt", RawDataType::Numeric);
    table.columns[c3].values = vec![RawValue::Number(1.0); 10];

    DataSet::from_raw_table(table).unwrap()
}

fn all_stats() -> RatioRequestedStats {
    RatioRequestedStats {
        median: true,
        mean: true,
        weighted_mean: true,
        ci: true,
        min: true,
        max: true,
        range: true,
        std_dev: true,
        aad: true,
        cod: true,
        mdcov: true,
        mncov: true,
        prd: true,
        wcoc_percents: vec![10.0],
        bcoc_intervals: vec![(0.95, 1.35)],
    }
}

#[test]
fn test_ratio_oracle_grouped_statistics_and_ci() {
    let ds = build_test_dataset();
    let opts = RatioOptions {
        numerator: "num".into(),
        denominator: "den".into(),
        group_var: Some("grp".into()),
        group_sort: RatioGroupSort::Ascending,
        missing: RatioMissingMode::Exclude,
        ci_level: 95.0,
        display_results: true,
        print_stats: all_stats(),
        outfile: None,
    };

    let res = compute_ratio_statistics(&ds, &opts).expect("ratio computation should succeed");
    assert_eq!(res.groups.len(), 3);
    assert_eq!(res.groups[0].group_label, "A");
    assert_eq!(res.groups[1].group_label, "B");
    assert_eq!(res.groups[2].group_label, "Total");
    assert!(res.groups[2].is_total);

    let g_a = &res.groups[0];
    assert_eq!(g_a.valid_n, 5);
    assert!((g_a.median.unwrap() - 1.0).abs() < 1e-6);
    assert!((g_a.mean.unwrap() - 1.0).abs() < 1e-6);
    assert!((g_a.weighted_mean.unwrap() - (730.0 / 700.0)).abs() < 1e-6);
    assert!((g_a.min.unwrap() - 0.8).abs() < 1e-6);
    assert!((g_a.max.unwrap() - 1.2).abs() < 1e-6);
    assert!((g_a.range.unwrap() - 0.4).abs() < 1e-6);
    let expected_sd_a = (0.1_f64 / 4.0).sqrt();
    assert!((g_a.std_dev.unwrap() - expected_sd_a).abs() < 1e-6);
    // AAD = (0.2 + 0.1 + 0 + 0.1 + 0.2) / 5 = 0.12
    assert!((g_a.aad.unwrap() - 0.12).abs() < 1e-6);
    assert!((g_a.cod.unwrap() - 12.0).abs() < 1e-6);
    assert!((g_a.mdcov.unwrap() - 100.0 * expected_sd_a).abs() < 1e-6);
    assert!((g_a.mncov.unwrap() - 100.0 * expected_sd_a).abs() < 1e-6);
    assert!((g_a.prd.unwrap() - (1.0 / (730.0 / 700.0))).abs() < 1e-6);
    // WCOC(10%): [0.9, 1.1] -> 0.9, 1.0, 1.1 -> 3/5 = 60%
    assert!((g_a.wcoc[0].1 - 60.0).abs() < 1e-6);
    // BCOC(0.95, 1.35): 1.0, 1.1, 1.2 -> 3/5 = 60%
    assert!((g_a.bcoc[0].2 - 60.0).abs() < 1e-6);

    // Mean CI for n=5, df=4, t_{0.975, 4} = 2.776445105
    let mean_ci_a = g_a.mean_ci.as_ref().unwrap();
    let expected_margin = 2.776445105197836 * expected_sd_a / 5.0_f64.sqrt();
    assert!((mean_ci_a.lower - (1.0 - expected_margin)).abs() < 1e-6);
    assert!((mean_ci_a.upper - (1.0 + expected_margin)).abs() < 1e-6);

    // Median CI for n=5: 2 * 0.5^5 = 0.0625 -> coverage 93.75% (widest [0.8, 1.2])
    let med_ci_a = g_a.median_ci.as_ref().unwrap();
    assert!((med_ci_a.lower - 0.8).abs() < 1e-6);
    assert!((med_ci_a.upper - 1.2).abs() < 1e-6);
    assert!((med_ci_a.actual_coverage_pct.unwrap() - 93.75).abs() < 1e-6);

    // Total group: n=10, sorted [0.8, 0.9, 1.0, 1.1, 1.2, 1.2, 1.3, 1.4, 1.5, 1.6]
    // median = (1.2 + 1.2) / 2 = 1.2, mean = 12.0 / 10 = 1.2
    // wmean = (730 + 1140) / (700 + 800) = 1870 / 1500 = 1.24666667
    let tot = &res.groups[2];
    assert_eq!(tot.valid_n, 10);
    assert!((tot.median.unwrap() - 1.2).abs() < 1e-6);
    assert!((tot.mean.unwrap() - 1.2).abs() < 1e-6);
    assert!((tot.weighted_mean.unwrap() - (1870.0 / 1500.0)).abs() < 1e-6);

    // Median CI for n=10: r=2 gives 2*(1+10)/1024 = 22/1024 = 0.021484375 -> 97.8515625%
    // r-1 = 1 -> 0.9, n-r = 8 -> 1.5
    let tot_med_ci = tot.median_ci.as_ref().unwrap();
    assert!((tot_med_ci.lower - 0.9).abs() < 1e-6);
    assert!((tot_med_ci.upper - 1.5).abs() < 1e-6);
    assert!((tot_med_ci.actual_coverage_pct.unwrap() - 97.8515625).abs() < 1e-6);
}

#[test]
fn test_ratio_sort_orders() {
    let ds = build_test_dataset();
    let mut opts = RatioOptions {
        numerator: "num".into(),
        denominator: "den".into(),
        group_var: Some("grp".into()),
        group_sort: RatioGroupSort::Descending,
        ..Default::default()
    };
    let desc = compute_ratio_statistics(&ds, &opts).unwrap();
    assert_eq!(desc.groups[0].group_label, "B");
    assert_eq!(desc.groups[1].group_label, "A");

    opts.group_sort = RatioGroupSort::Nosort;
    let nosort = compute_ratio_statistics(&ds, &opts).unwrap();
    assert_eq!(nosort.groups[0].group_label, "B");
    assert_eq!(nosort.groups[1].group_label, "A");
}

#[test]
fn test_ratio_weight_rounding_and_missing_modes() {
    let mut table = RawTable::empty();
    table.row_count = 5;
    let c0 = table.add_column("num", RawDataType::Numeric);
    table.columns[c0].values = vec![
        RawValue::Number(100.0),
        RawValue::Number(200.0),
        RawValue::Number(300.0),
        RawValue::Number(999.0),
        RawValue::Number(-5.0),
    ];
    let c1 = table.add_column("den", RawDataType::Numeric);
    table.columns[c1].values = vec![RawValue::Number(100.0); 5];
    let c2 = table.add_column("wt", RawDataType::Numeric);
    table.columns[c2].values = vec![
        RawValue::Number(0.4),
        RawValue::Number(0.5),
        RawValue::Number(2.4),
        RawValue::Number(1.0),
        RawValue::Number(1.0),
    ];

    let mut ds = DataSet::from_raw_table(table).unwrap();
    ds.dictionary.variables[0].missing = MissingValues {
        discrete: vec!["999".to_string()],
        range: None,
    };
    ds.set_weight_variable(Some("wt".into())).unwrap();

    let opts_excl = RatioOptions {
        numerator: "num".into(),
        denominator: "den".into(),
        missing: RatioMissingMode::Exclude,
        print_stats: RatioRequestedStats {
            mean: true,
            median: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let res_excl = compute_ratio_statistics(&ds, &opts_excl).unwrap();
    assert_eq!(res_excl.groups[0].valid_n, 3);
    // ratios: [2.0, 3.0, 3.0] -> mean = 8/3, median = 3.0
    assert!((res_excl.groups[0].mean.unwrap() - (8.0 / 3.0)).abs() < 1e-6);
    assert!((res_excl.groups[0].median.unwrap() - 3.0).abs() < 1e-6);

    let opts_incl = RatioOptions {
        missing: RatioMissingMode::Include,
        ..opts_excl
    };
    let res_incl = compute_ratio_statistics(&ds, &opts_incl).unwrap();
    assert_eq!(res_incl.groups[0].valid_n, 4);
}

#[test]
fn test_ratio_outfile_dataset_structure() {
    let ds = build_test_dataset();
    let stats = all_stats();
    let opts = RatioOptions {
        numerator: "num".into(),
        denominator: "den".into(),
        group_var: Some("grp".into()),
        print_stats: stats.clone(),
        ..Default::default()
    };
    let res = compute_ratio_statistics(&ds, &opts).unwrap();
    let out_ds = build_ratio_outfile_dataset(&res, &stats).unwrap();

    assert_eq!(out_ds.row_count(), 3); // A, B, Total
    assert!(out_ds.dictionary.find_index("grp").is_some());
    assert!(out_ds.dictionary.find_index("MEDIAN").is_some());
    assert!(out_ds.dictionary.find_index("MED_LOW").is_some());
    assert!(out_ds.dictionary.find_index("MED_HIGH").is_some());
    assert!(out_ds.dictionary.find_index("MED_COV").is_some());
    assert!(out_ds.dictionary.find_index("WCOC_1").is_some());
    assert!(out_ds.dictionary.find_index("BCOC_1").is_some());
}

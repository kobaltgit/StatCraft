use statcraft_core::{DataSet, RawDataType, RawTable, RawValue};
use statcraft_syntax::commands::RatioCommand;
use statcraft_syntax::syntax_parser::mappers::map_stat_command;
use statcraft_syntax::syntax_parser::{SyntaxLexer, SyntaxParser};
use statcraft_syntax::{CommandBus, EngineCommand};

fn make_test_ds() -> DataSet {
    let mut table = RawTable::empty();
    table.row_count = 3;
    let c0 = table.add_column("appraise", RawDataType::Numeric);
    table.columns[c0].values = vec![
        RawValue::Number(100.0),
        RawValue::Number(120.0),
        RawValue::Number(140.0),
    ];
    let c1 = table.add_column("price", RawDataType::Numeric);
    table.columns[c1].values = vec![
        RawValue::Number(100.0),
        RawValue::Number(100.0),
        RawValue::Number(100.0),
    ];
    let c2 = table.add_column("county", RawDataType::Text);
    table.columns[c2].values = vec![
        RawValue::Text("North".into()),
        RawValue::Text("North".into()),
        RawValue::Text("South".into()),
    ];
    DataSet::from_raw_table(table).unwrap()
}

#[test]
fn test_ratio_syntax_roundtrip_print_and_outfile() {
    let sps = "RATIO STATISTICS appraise WITH price BY county (DESCENDING)\n  /MISSING=INCLUDE\n  /OUTFILE('ratio_summary') = MEDIAN CIN(90) PRD\n  /PRINT = AAD BCOC((0.8,1.2) (1.3,1.5)) CIN(90) COD MEAN MEDIAN WCOC(15 30).";

    let ds = make_test_ds();
    let blocks = SyntaxLexer::split_commands(sps).expect("lex should succeed");
    assert_eq!(blocks.len(), 1);
    let parsed = SyntaxParser::parse_command(&blocks[0]).expect("parse should succeed");
    let mapped = map_stat_command(&parsed, Some(&ds))
        .expect("map should succeed")
        .expect("should map to stat.ratio");
    assert_eq!(mapped.0, "stat.ratio");

    let params = mapped.1;
    assert_eq!(params["numerator"], "appraise");
    assert_eq!(params["denominator"], "price");
    assert_eq!(params["group_var"], "county");
    assert_eq!(params["group_sort"], "Descending");
    assert_eq!(params["missing"], "Include");
    assert_eq!(params["ci_level"], 90.0);
    assert_eq!(params["display_results"], true);
    assert_eq!(params["outfile"]["target"], "ratio_summary");
    assert_eq!(params["outfile"]["stats"]["median"], true);
    assert_eq!(params["outfile"]["stats"]["prd"], true);
    assert_eq!(params["print_stats"]["aad"], true);
    assert_eq!(params["print_stats"]["cod"], true);
    assert_eq!(params["print_stats"]["wcoc_percents"][0], 15.0);
    assert_eq!(params["print_stats"]["wcoc_percents"][1], 30.0);
    assert_eq!(params["print_stats"]["bcoc_intervals"][0][0], 0.8);
    assert_eq!(params["print_stats"]["bcoc_intervals"][1][1], 1.5);

    let mut bus = CommandBus::with_defaults();
    let mut ds_opt = Some(ds);
    let res = bus
        .execute("stat.ratio", &mut ds_opt, params.clone())
        .expect("CommandBus execution should succeed");
    assert_eq!(res["numerator"], "appraise");
    assert_eq!(res["outfile"]["target"], "ratio_summary");

    // Verify to_sps produces valid re-parseable syntax
    let opts: statcraft_algo::RatioOptions = serde_json::from_value(params).unwrap();
    let regen = RatioCommand::to_sps(&opts);
    let re_blocks = SyntaxLexer::split_commands(&regen).expect("relex should succeed");
    let reparsed = SyntaxParser::parse_command(&re_blocks[0]).expect("reparse should succeed");
    let remapped = map_stat_command(&reparsed, ds_opt.as_ref())
        .expect("remap should succeed")
        .expect("should map");
    assert_eq!(remapped.0, "stat.ratio");
}

#[test]
fn test_ratio_command_enabled_requires_two_numeric_vars() {
    let cmd = RatioCommand::new();
    assert!(!cmd.enabled(None));

    let mut table = RawTable::empty();
    table.row_count = 2;
    let c0 = table.add_column("x", RawDataType::Numeric);
    table.columns[c0].values = vec![RawValue::Number(1.0), RawValue::Number(2.0)];
    let c1 = table.add_column("g", RawDataType::Text);
    table.columns[c1].values = vec![RawValue::Text("A".into()), RawValue::Text("B".into())];
    let ds_one_num = DataSet::from_raw_table(table).unwrap();
    assert!(!cmd.enabled(Some(&ds_one_num)));

    let ds_two_num = make_test_ds();
    assert!(cmd.enabled(Some(&ds_two_num)));
    assert_eq!(cmd.id(), "stat.ratio");
    assert!(cmd.specs().is_object());
}

#[test]
fn test_ratio_syntax_all_keywords_and_error_paths() {
    let ds = make_test_ds();
    let sps = "RATIO STATISTICS appraise WITH price BY county (NOSORT)\n  /MISSING=EXCLUDE\n  /OUTFILE('out.csv') = MIN MAX RANGE STDDEV MDCOV MNCOV WGTMEAN WCOC(10) BCOC((0.5,1.5))\n  /PRINT = MIN MAX RANGE STDDEV MDCOV MNCOV WGTMEAN PRD.";
    let blocks = SyntaxLexer::split_commands(sps).expect("lex");
    let parsed = SyntaxParser::parse_command(&blocks[0]).expect("parse");
    let mapped = map_stat_command(&parsed, Some(&ds))
        .expect("map")
        .expect("stat.ratio");
    assert_eq!(mapped.1["group_sort"], "Nosort");
    assert_eq!(mapped.1["missing"], "Exclude");
    assert_eq!(mapped.1["print_stats"]["min"], true);
    assert_eq!(mapped.1["print_stats"]["max"], true);
    assert_eq!(mapped.1["print_stats"]["range"], true);
    assert_eq!(mapped.1["print_stats"]["std_dev"], true);
    assert_eq!(mapped.1["print_stats"]["mdcov"], true);
    assert_eq!(mapped.1["print_stats"]["mncov"], true);
    assert_eq!(mapped.1["print_stats"]["weighted_mean"], true);

    let opts: statcraft_algo::RatioOptions = serde_json::from_value(mapped.1.clone()).unwrap();
    let regen = RatioCommand::to_sps(&opts);
    assert!(regen.contains("NOSORT"));
    assert!(regen.contains("/OUTFILE('out.csv')"));

    // CommandBus error paths
    let mut bus = CommandBus::with_defaults();
    let mut no_ds: Option<DataSet> = None;
    assert!(bus
        .execute("stat.ratio", &mut no_ds, mapped.1.clone())
        .is_err());

    let mut ds_opt = Some(ds);
    assert!(bus
        .execute(
            "stat.ratio",
            &mut ds_opt,
            serde_json::json!({"numerator": "missing_var", "denominator": "price"})
        )
        .is_err());
}

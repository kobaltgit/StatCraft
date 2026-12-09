use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RatioGroupSort {
    #[default]
    Ascending,
    Descending,
    Nosort,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RatioMissingMode {
    #[default]
    Exclude,
    Include,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioRequestedStats {
    pub median: bool,
    pub mean: bool,
    pub weighted_mean: bool,
    pub ci: bool,
    pub min: bool,
    pub max: bool,
    pub range: bool,
    pub std_dev: bool,
    pub aad: bool,
    pub cod: bool,
    pub mdcov: bool,
    pub mncov: bool,
    pub prd: bool,
    pub wcoc_percents: Vec<f64>,
    pub bcoc_intervals: Vec<(f64, f64)>,
}

impl Default for RatioRequestedStats {
    fn default() -> Self {
        Self {
            median: false,
            mean: false,
            weighted_mean: false,
            ci: false,
            min: false,
            max: false,
            range: false,
            std_dev: false,
            aad: false,
            cod: true,
            mdcov: true,
            mncov: false,
            prd: true,
            wcoc_percents: Vec::new(),
            bcoc_intervals: Vec::new(),
        }
    }
}

impl RatioRequestedStats {
    pub fn any_selected(&self) -> bool {
        self.median
            || self.mean
            || self.weighted_mean
            || self.ci
            || self.min
            || self.max
            || self.range
            || self.std_dev
            || self.aad
            || self.cod
            || self.mdcov
            || self.mncov
            || self.prd
            || !self.wcoc_percents.is_empty()
            || !self.bcoc_intervals.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioOutfileSpec {
    pub target: String,
    pub stats: RatioRequestedStats,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioOptions {
    pub numerator: String,
    pub denominator: String,
    pub group_var: Option<String>,
    pub group_sort: RatioGroupSort,
    pub missing: RatioMissingMode,
    pub ci_level: f64,
    pub display_results: bool,
    pub print_stats: RatioRequestedStats,
    pub outfile: Option<RatioOutfileSpec>,
}

impl Default for RatioOptions {
    fn default() -> Self {
        Self {
            numerator: String::new(),
            denominator: String::new(),
            group_var: None,
            group_sort: RatioGroupSort::Ascending,
            missing: RatioMissingMode::Exclude,
            ci_level: 95.0,
            display_results: true,
            print_stats: RatioRequestedStats::default(),
            outfile: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioConfidenceInterval {
    pub lower: f64,
    pub upper: f64,
    pub actual_coverage_pct: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioCaseSummaryRow {
    pub group_label: String,
    pub is_total: bool,
    pub valid_count: usize,
    pub excluded_count: usize,
    pub total_count: usize,
    pub valid_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioGroupResult {
    pub group_label: String,
    pub is_total: bool,
    pub valid_n: usize,
    pub median: Option<f64>,
    pub median_ci: Option<RatioConfidenceInterval>,
    pub mean: Option<f64>,
    pub mean_ci: Option<RatioConfidenceInterval>,
    pub weighted_mean: Option<f64>,
    pub weighted_mean_ci: Option<RatioConfidenceInterval>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub range: Option<f64>,
    pub std_dev: Option<f64>,
    pub aad: Option<f64>,
    pub cod: Option<f64>,
    pub mdcov: Option<f64>,
    pub mncov: Option<f64>,
    pub prd: Option<f64>,
    pub wcoc: Vec<(f64, f64)>,
    pub bcoc: Vec<(f64, f64, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatioResult {
    pub numerator: String,
    pub denominator: String,
    pub group_var: Option<String>,
    pub ci_level: f64,
    pub display_results: bool,
    pub print_stats: RatioRequestedStats,
    pub case_summary: Vec<RatioCaseSummaryRow>,
    pub groups: Vec<RatioGroupResult>,
}

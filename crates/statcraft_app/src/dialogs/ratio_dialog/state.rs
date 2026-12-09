use statcraft_algo::{
    RatioGroupSort, RatioMissingMode, RatioOptions, RatioOutfileSpec, RatioRequestedStats,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RatioOutfileMode {
    #[default]
    Dataset,
    File,
}

#[derive(Debug, Clone)]
pub struct RatioDialogState {
    pub is_open: bool,
    pub show_statistics: bool,

    pub source_selected: Option<usize>,
    pub numerator: Option<String>,
    pub denominator: Option<String>,
    pub group_var: Option<String>,
    pub target_num_selected: bool,
    pub target_denom_selected: bool,
    pub target_group_selected: bool,

    pub group_sort: RatioGroupSort,
    pub display_results: bool,

    pub save_results: bool,
    pub outfile_mode: RatioOutfileMode,
    pub outfile_dataset_name: String,
    pub outfile_file_path: String,

    pub missing: RatioMissingMode,
    pub ci_level_str: String,
    pub stats: RatioRequestedStats,

    pub wcoc_input: String,
    pub bcoc_low_input: String,
    pub bcoc_high_input: String,
    pub selected_wcoc_idx: Option<usize>,
    pub selected_bcoc_idx: Option<usize>,
}

impl Default for RatioDialogState {
    fn default() -> Self {
        Self {
            is_open: false,
            show_statistics: false,
            source_selected: None,
            numerator: None,
            denominator: None,
            group_var: None,
            target_num_selected: false,
            target_denom_selected: false,
            target_group_selected: false,
            group_sort: RatioGroupSort::Ascending,
            display_results: true,
            save_results: false,
            outfile_mode: RatioOutfileMode::Dataset,
            outfile_dataset_name: "RatioStats".to_string(),
            outfile_file_path: String::new(),
            missing: RatioMissingMode::Exclude,
            ci_level_str: "95".to_string(),
            stats: RatioRequestedStats::default(),
            wcoc_input: String::new(),
            bcoc_low_input: String::new(),
            bcoc_high_input: String::new(),
            selected_wcoc_idx: None,
            selected_bcoc_idx: None,
        }
    }
}

impl RatioDialogState {
    pub fn reset(&mut self) {
        let was_open = self.is_open;
        *self = Self::default();
        self.is_open = was_open;
    }

    pub fn to_options(&self) -> Option<RatioOptions> {
        let numerator = self.numerator.clone()?;
        let denominator = self.denominator.clone()?;
        let ci_level = self
            .ci_level_str
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| (0.0..100.0).contains(v))
            .unwrap_or(95.0);

        let outfile = if self.save_results {
            let target = match self.outfile_mode {
                RatioOutfileMode::Dataset => self.outfile_dataset_name.trim().to_string(),
                RatioOutfileMode::File => self.outfile_file_path.trim().to_string(),
            };
            if target.is_empty() {
                None
            } else {
                Some(RatioOutfileSpec {
                    target,
                    stats: self.stats.clone(),
                })
            }
        } else {
            None
        };

        Some(RatioOptions {
            numerator,
            denominator,
            group_var: self.group_var.clone(),
            group_sort: self.group_sort,
            missing: self.missing,
            ci_level,
            display_results: self.display_results,
            print_stats: self.stats.clone(),
            outfile,
        })
    }
}

pub enum RatioDialogAction {
    None,
    Run(RatioOptions),
    Paste(RatioOptions),
}

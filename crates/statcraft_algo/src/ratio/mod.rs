pub mod ci;
pub mod engine;
pub mod outfile;
pub mod stats;
pub mod types;

pub use engine::compute_ratio_statistics;
pub use outfile::build_ratio_outfile_dataset;
pub use types::{
    RatioCaseSummaryRow, RatioConfidenceInterval, RatioGroupResult, RatioGroupSort,
    RatioMissingMode, RatioOptions, RatioOutfileSpec, RatioRequestedStats, RatioResult,
};

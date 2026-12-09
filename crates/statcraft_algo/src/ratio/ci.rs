use super::types::RatioConfidenceInterval;
use crate::ttest_onesample::{regularized_incomplete_beta, student_t_inv_cdf};

/// Computes the nonparametric binomial confidence interval for the median.
///
/// Uses the incomplete beta function `I_{0.5}(n - r + 1, r)` which equals
/// `P(Binomial(n, 0.5) <= r - 1)`, finding the largest `r >= 1` such that
/// `2 * P(Binomial(n, 0.5) <= r - 1) <= alpha`.
pub(super) fn median_confidence_interval(
    sorted_ratios: &[f64],
    ci_level: f64,
) -> Option<RatioConfidenceInterval> {
    let n = sorted_ratios.len();
    if n < 2 || !ci_level.is_finite() || !(0.0..100.0).contains(&ci_level) {
        return None;
    }

    let alpha = 1.0 - ci_level / 100.0;
    let half_alpha = alpha * 0.5;
    let max_r = n / 2;
    if max_r == 0 {
        return None;
    }

    let mut best_r: Option<usize> = None;
    let mut best_tail = 0.5;

    for r in 1..=max_r {
        // I_{0.5}(n - r + 1, r) = P(Binomial(n, 0.5) <= r - 1)
        // Wait: in incomplete beta, I_p(k, n - k + 1) = P(Binomial(n, p) >= k).
        // By symmetry for p = 0.5: P(Binomial(n, 0.5) <= r - 1) = P(Binomial(n, 0.5) >= n - r + 1)
        // = I_{0.5}(n - r + 1, r).
        let tail = regularized_incomplete_beta(0.5, (n - r + 1) as f64, r as f64);
        if tail <= half_alpha + 1e-12 {
            best_r = Some(r);
            best_tail = tail;
        } else {
            break;
        }
    }

    let (r, tail) = match best_r {
        Some(r) => (r, best_tail),
        None => {
            // Even r = 1 does not reach requested confidence level; return widest bounds with actual coverage.
            let tail = regularized_incomplete_beta(0.5, n as f64, 1.0);
            (1, tail)
        }
    };

    let lower_idx = r.saturating_sub(1);
    let upper_idx = n.saturating_sub(r);
    let lower = *sorted_ratios.get(lower_idx)?;
    let upper = *sorted_ratios.get(upper_idx)?;
    let coverage = ((1.0 - 2.0 * tail).clamp(0.0, 1.0)) * 100.0;

    Some(RatioConfidenceInterval {
        lower,
        upper,
        actual_coverage_pct: Some(coverage),
    })
}

/// Computes the t-distribution confidence interval for the unweighted mean of ratios.
pub(super) fn mean_confidence_interval(
    mean: f64,
    std_dev: f64,
    n: usize,
    ci_level: f64,
) -> Option<RatioConfidenceInterval> {
    if n < 2 || !mean.is_finite() || !std_dev.is_finite() || !(0.0..100.0).contains(&ci_level) {
        return None;
    }
    let alpha = 1.0 - ci_level / 100.0;
    let p = 1.0 - alpha * 0.5;
    let t_crit = student_t_inv_cdf(p, (n - 1) as f64);
    if !t_crit.is_finite() {
        return None;
    }
    let se = std_dev / (n as f64).sqrt();
    let margin = t_crit * se;
    Some(RatioConfidenceInterval {
        lower: mean - margin,
        upper: mean + margin,
        actual_coverage_pct: None,
    })
}

/// Computes the Delta-method confidence interval for the weighted mean ratio `R_hat = sum(N_i) / sum(D_i)`.
///
/// Variance approximation (SPSS Algorithms p. 1037):
/// `Var(R_hat) = (1 / (W * (W - 1) * D_bar^2)) * sum(w_i * (N_i - R_hat * D_i)^2)`
pub(super) fn weighted_mean_confidence_interval(
    cases: &[(f64, f64, usize)],
    weighted_mean: f64,
    total_weight: usize,
    mean_denom: f64,
    ci_level: f64,
) -> Option<RatioConfidenceInterval> {
    if total_weight < 2
        || !weighted_mean.is_finite()
        || !mean_denom.is_finite()
        || mean_denom <= 0.0
        || !(0.0..100.0).contains(&ci_level)
    {
        return None;
    }

    let w_f = total_weight as f64;
    let sum_sq_resid: f64 = cases
        .iter()
        .map(|&(num, denom, w)| {
            let diff = num - weighted_mean * denom;
            (w as f64) * diff * diff
        })
        .sum();

    let var_r = sum_sq_resid / (w_f * (w_f - 1.0) * mean_denom * mean_denom);
    if !var_r.is_finite() || var_r < 0.0 {
        return None;
    }

    let alpha = 1.0 - ci_level / 100.0;
    let p = 1.0 - alpha * 0.5;
    let t_crit = student_t_inv_cdf(p, (total_weight - 1) as f64);
    if !t_crit.is_finite() {
        return None;
    }

    let se = var_r.sqrt();
    let margin = t_crit * se;
    Some(RatioConfidenceInterval {
        lower: weighted_mean - margin,
        upper: weighted_mean + margin,
        actual_coverage_pct: None,
    })
}

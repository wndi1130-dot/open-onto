//! Only forecasts made before their first resolution are scored.
use crate::model::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Bin {
    pub n: usize,
    pub mean_probability: Option<f64>,
    pub observed_rate: Option<f64>,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct ActorStats {
    pub n: usize,
    pub brier: Option<f64>,
    pub base_rate: Option<f64>,
    pub reliability: Option<f64>,
    pub resolution: Option<f64>,
    pub uncertainty: Option<f64>,
    pub bins: [Bin; 10],
    /// Raw Brier minus the score of the bin means. Zero for constant p per bin.
    pub binning_residual: Option<f64>,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Calibration {
    pub n: usize,
    pub brier: Option<f64>,
    pub base_rate: Option<f64>,
    pub baseline_brier: Option<f64>,
    pub reliability: Option<f64>,
    pub resolution: Option<f64>,
    pub uncertainty: Option<f64>,
    pub bins: [Bin; 10],
    pub binning_residual: Option<f64>,
    pub by_actor: BTreeMap<String, ActorStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expectations: Option<ActorStats>,
}

fn parse_binary_outcome(raw: &str) -> Option<bool> {
    match raw.trim().to_lowercase().as_str() {
        "correct" | "true" | "confirmed" | "hit" => Some(true),
        "wrong" | "false" | "refuted" | "miss" => Some(false),
        _ => None,
    }
}

fn resolved(s: &State) -> Vec<(&Actor, f64, bool)> {
    s.forecasts
        .iter()
        .filter_map(|(t, actor, f)| {
            if !(0.0..=1.).contains(&f.p)
                || f.falsify_if.trim().is_empty()
                || f.horizon
                    .as_ref()
                    .is_some_and(|d| d.to_end_ts().is_none_or(|end| end <= *t))
            {
                return None;
            }
            // L6: check whether a decisive binary verdict already existed at/before forecast time;
            // skip non-binary outcomes like "partial" rather than dropping later decisive verdicts.
            let earliest_decisive = s
                .verdicts
                .iter()
                .filter_map(|(at, _, v)| {
                    if v.target != f.target {
                        return None;
                    }
                    let y = parse_binary_outcome(v.outcome.as_deref()?)?;
                    Some((*at, y))
                })
                .min_by_key(|(at, _)| *at)?;
            if earliest_decisive.0 <= *t {
                return None;
            }
            Some((actor, f.p, earliest_decisive.1))
        })
        .collect()
}

fn resolved_expects(s: &State) -> Vec<(f64, bool)> {
    s.expects
        .values()
        .filter_map(|(reg_at, _, ex)| {
            if !(0.0..=1.0).contains(&ex.p) {
                return None;
            }
            let (res_at, _, res) = s.resolutions.get(&ex.id)?;
            if res_at < reg_at {
                return None;
            }
            Some((ex.p, res.outcome))
        })
        .collect()
}

pub fn pair_forecasts(s: &State) -> Vec<(f64, bool)> {
    resolved(s).into_iter().map(|(_, p, y)| (p, y)).collect()
}
pub fn brier(pairs: &[(f64, bool)]) -> Option<f64> {
    if pairs.is_empty() || pairs.iter().any(|(p, _)| !(0.0..=1.).contains(p)) {
        return None;
    }
    Some(
        pairs
            .iter()
            .map(|(p, y)| (p - f64::from(*y)).powi(2))
            .sum::<f64>()
            / pairs.len() as f64,
    )
}

fn summarize(pairs: &[(f64, bool)]) -> ActorStats {
    let n = pairs.len();
    let mut counts = [(0usize, 0., 0.); 10];
    let mut positives = 0.;
    for &(p, y) in pairs {
        let b = &mut counts[((10. * p) as usize).min(9)];
        b.0 += 1;
        b.1 += p;
        b.2 += f64::from(y);
        positives += f64::from(y);
    }
    let base_rate = (n != 0).then_some(positives / n as f64);
    let bins = counts.map(|(count, p, y)| Bin {
        n: count,
        mean_probability: (count != 0).then_some(p / count as f64),
        observed_rate: (count != 0).then_some(y / count as f64),
    });
    let mut rel = 0.;
    let mut res = 0.;
    for bin in &bins {
        if let (Some(p), Some(y), Some(mean)) = (bin.mean_probability, bin.observed_rate, base_rate)
        {
            let weight = bin.n as f64 / n as f64;
            rel += weight * (p - y).powi(2);
            res += weight * (y - mean).powi(2);
        }
    }
    let uncertainty = base_rate.map(|r| r * (1. - r));
    let brier = brier(pairs);
    ActorStats {
        n,
        brier,
        base_rate,
        bins,
        reliability: base_rate.map(|_| rel),
        resolution: base_rate.map(|_| res),
        uncertainty,
        binning_residual: brier.zip(uncertainty).map(|(bs, u)| bs - (rel - res + u)),
    }
}
pub fn calibration(s: &State) -> Calibration {
    let mut pairs = Vec::new();
    let mut by_actor = BTreeMap::<String, Vec<_>>::new();
    for (actor, p, y) in resolved(s) {
        let key = match actor {
            Actor::Human => "human",
            Actor::Model { .. } | Actor::Agent { .. } => "agent",
            Actor::Engine => "engine",
        };
        by_actor.entry(key.into()).or_default().push((p, y));
        pairs.push((p, y));
    }
    let score = summarize(&pairs);
    let exp_pairs = resolved_expects(s);
    let expectations = (!exp_pairs.is_empty()).then(|| summarize(&exp_pairs));
    Calibration {
        n: score.n,
        brier: score.brier,
        base_rate: score.base_rate,
        baseline_brier: score.uncertainty,
        reliability: score.reliability,
        resolution: score.resolution,
        uncertainty: score.uncertainty,
        bins: score.bins,
        binning_residual: score.binning_residual,
        by_actor: by_actor
            .into_iter()
            .map(|(k, v)| (k, summarize(&v)))
            .collect(),
        expectations,
    }
}

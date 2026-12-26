//! Counterfactual 2D parameter-sweep regime boundary (`sim manifold`), 1D Tornado
//! sensitivity (`sim tornado`), and hypothesis-separation / calibrated EIG signpost ranking.
//!
//! Anti-fake-precision discipline:
//! - Overlapping rank intervals emit `CellRegime::Contested` corridors (never razor-sharp mirages).
//! - Signposts ALWAYS rank by deterministic hypothesis separation; Lindley EIG & Chernoff min-KL
//!   are computed ONLY when explicit likelihood rows sum to `1 +/- 1e-6` (ZERO dollar EVSI).

use std::collections::BTreeMap;

use crate::model::*;
use crate::score;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum CellRegime {
    Winner { option: ItemId, name: String },
    Contested { options: Vec<ItemId> },
    Infeasible,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AxisSpec {
    pub option: ItemId,
    pub criterion: ItemId,
    pub lo: f64,
    pub hi: f64,
    pub steps: usize,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FlipBracket {
    pub x_lo: f64,
    pub x_hi: f64,
    pub y_lo: f64,
    pub y_hi: f64,
    pub from: CellRegime,
    pub to: CellRegime,
    pub multi_boundary: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ManifoldResult {
    pub inquiry: InquiryId,
    pub x_axis: AxisSpec,
    pub y_axis: AxisSpec,
    pub grid: Vec<Vec<CellRegime>>,
    pub flip_brackets: Vec<FlipBracket>,
    pub contested_cells: usize,
    pub total_cells: usize,
}

fn classify(ranks: &[RankRange]) -> CellRegime {
    let feasible: Vec<&RankRange> = ranks
        .iter()
        .filter(|r| r.disqualified_by.is_empty())
        .collect();
    if feasible.is_empty() {
        return CellRegime::Infeasible;
    }
    let first_capable: Vec<&RankRange> = feasible
        .iter()
        .copied()
        .filter(|r| r.best_rank == 1)
        .collect();
    if first_capable.len() == 1 {
        let w = first_capable[0];
        CellRegime::Winner {
            option: w.option.clone(),
            name: w.option_text.clone(),
        }
    } else {
        CellRegime::Contested {
            options: first_capable
                .into_iter()
                .map(|r| r.option.clone())
                .collect(),
        }
    }
}

fn make_override(ax: &AxisSpec, val: f64, unit: Option<String>) -> Cell {
    Cell {
        option: ax.option.clone(),
        criterion: ax.criterion.clone(),
        value: CellValue::Measure {
            lo: val,
            hi: val,
            unit,
        },
        statement: None,
    }
}

/// 2D parameter sweep reusing `score::rank`, capped at 41x41 cells with 8-step bisection
/// along adjacent regime flips.
pub fn sweep_manifold_2d(
    s: &State,
    inquiry: &InquiryId,
    x_in: &AxisSpec,
    y_in: &AxisSpec,
) -> Result<ManifoldResult, String> {
    if !s.inquiries.contains_key(inquiry) {
        return Err("unknown inquiry".into());
    }
    if !x_in.lo.is_finite()
        || !x_in.hi.is_finite()
        || x_in.lo >= x_in.hi
        || !y_in.lo.is_finite()
        || !y_in.hi.is_finite()
        || y_in.lo >= y_in.hi
    {
        return Err("axis bounds must be finite with lo < hi".into());
    }
    let mut x = x_in.clone();
    let mut y = y_in.clone();
    x.steps = x.steps.clamp(2, 41);
    y.steps = y.steps.clamp(2, 41);

    let ux = s.criteria.get(&x.criterion).and_then(|c| c.unit.clone());
    let uy = s.criteria.get(&y.criterion).and_then(|c| c.unit.clone());

    let eval_pt = |xv: f64, yv: f64| -> CellRegime {
        let ov = vec![
            make_override(&x, xv, ux.clone()),
            make_override(&y, yv, uy.clone()),
        ];
        classify(&score::rank(s, inquiry, &ov))
    };

    let xs: Vec<f64> = (0..x.steps)
        .map(|i| x.lo + (x.hi - x.lo) * (i as f64) / ((x.steps - 1) as f64))
        .collect();
    let ys: Vec<f64> = (0..y.steps)
        .map(|j| y.lo + (y.hi - y.lo) * (j as f64) / ((y.steps - 1) as f64))
        .collect();

    let mut grid = Vec::with_capacity(y.steps);
    let mut contested_cells = 0usize;
    for &yv in &ys {
        let mut row = Vec::with_capacity(x.steps);
        for &xv in &xs {
            let reg = eval_pt(xv, yv);
            if matches!(reg, CellRegime::Contested { .. }) {
                contested_cells += 1;
            }
            row.push(reg);
        }
        grid.push(row);
    }

    let mut flip_brackets = Vec::new();
    // 8-step bisection along horizontal and vertical adjacent transitions
    for j in 0..y.steps {
        for i in 0..x.steps {
            if i + 1 < x.steps && grid[j][i] != grid[j][i + 1] {
                let (mut a, mut b) = (xs[i], xs[i + 1]);
                let (r_a, r_b) = (grid[j][i].clone(), grid[j][i + 1].clone());
                let mut multi = false;
                for _ in 0..8 {
                    let mid = 0.5 * (a + b);
                    let rm = eval_pt(mid, ys[j]);
                    if rm == r_a {
                        a = mid;
                    } else if rm == r_b {
                        b = mid;
                    } else {
                        multi = true;
                        break;
                    }
                }
                flip_brackets.push(FlipBracket {
                    x_lo: a,
                    x_hi: b,
                    y_lo: ys[j],
                    y_hi: ys[j],
                    from: r_a,
                    to: r_b,
                    multi_boundary: multi,
                });
            }
            if j + 1 < y.steps && grid[j][i] != grid[j + 1][i] {
                let (mut a, mut b) = (ys[j], ys[j + 1]);
                let (r_a, r_b) = (grid[j][i].clone(), grid[j + 1][i].clone());
                let mut multi = false;
                for _ in 0..8 {
                    let mid = 0.5 * (a + b);
                    let rm = eval_pt(xs[i], mid);
                    if rm == r_a {
                        a = mid;
                    } else if rm == r_b {
                        b = mid;
                    } else {
                        multi = true;
                        break;
                    }
                }
                flip_brackets.push(FlipBracket {
                    x_lo: xs[i],
                    x_hi: xs[i],
                    y_lo: a,
                    y_hi: b,
                    from: r_a,
                    to: r_b,
                    multi_boundary: multi,
                });
            }
        }
    }

    Ok(ManifoldResult {
        inquiry: inquiry.clone(),
        total_cells: x.steps * y.steps,
        x_axis: x,
        y_axis: y,
        grid,
        flip_brackets,
        contested_cells,
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TornadoEntry {
    pub option: ItemId,
    pub criterion: ItemId,
    pub label: String,
    pub lo_regime: CellRegime,
    pub hi_regime: CellRegime,
    pub flips_winner: bool,
    pub flip_point: Option<f64>,
}

/// 1D Tornado sensitivity across every uncertain (`lo < hi`) cell in an inquiry.
pub fn tornado_1d(s: &State, inquiry: &InquiryId) -> Vec<TornadoEntry> {
    let mut out = Vec::new();
    for ((opt, crit), cell) in &s.cells {
        let Some(opt_item) = s.items.get(opt) else {
            continue;
        };
        if &opt_item.inquiry != inquiry {
            continue;
        }
        let CellValue::Measure { lo, hi, unit } = &cell.value else {
            continue;
        };
        if !lo.is_finite() || !hi.is_finite() || lo >= hi {
            continue;
        }
        let eval_at = |v: f64| {
            let ov = vec![Cell {
                option: opt.clone(),
                criterion: crit.clone(),
                value: CellValue::Measure {
                    lo: v,
                    hi: v,
                    unit: unit.clone(),
                },
                statement: cell.statement.clone(),
            }];
            classify(&score::rank(s, inquiry, &ov))
        };
        let r_lo = eval_at(*lo);
        let r_hi = eval_at(*hi);
        let flips = r_lo != r_hi;
        let flip_point = if flips {
            let (mut a, mut b) = (*lo, *hi);
            for _ in 0..10 {
                let mid = 0.5 * (a + b);
                if eval_at(mid) == r_lo {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            Some(0.5 * (a + b))
        } else {
            None
        };
        let crit_name = s
            .items
            .get(crit)
            .map(|i| i.text.as_str())
            .unwrap_or(crit.as_str());
        out.push(TornadoEntry {
            option: opt.clone(),
            criterion: crit.clone(),
            label: format!("{} · {}", opt_item.text, crit_name),
            lo_regime: r_lo,
            hi_regime: r_hi,
            flips_winner: flips,
            flip_point,
        });
    }
    out.sort_by(|a, b| {
        b.flips_winner
            .cmp(&a.flips_winner)
            .then(a.label.cmp(&b.label))
    });
    out
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SignpostRank {
    pub test_id: ItemId,
    pub test_text: String,
    pub separated_hypotheses: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eig_nats: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chernoff_info: Option<f64>,
    pub assumed_likelihood: bool,
    pub note: String,
}

fn entropy(ps: &[f64]) -> f64 {
    ps.iter()
        .filter(|&&p| p > 1e-15)
        .map(|&p| -p * p.ln())
        .sum()
}

/// Rank `test`-role items by hypothesis separation + optional Lindley EIG & Chernoff min-KL
/// when explicit `likelihood:<option_id>:<outcome>` fields are present and sum to `1 +/- 1e-6`.
pub fn rank_signposts(s: &State, inquiry: &InquiryId) -> Result<Vec<SignpostRank>, String> {
    if !s.inquiries.contains_key(inquiry) {
        return Err("unknown inquiry".into());
    }
    let lens = crate::lens::for_inquiry(s, inquiry);
    let options: Vec<&Item> = s
        .items
        .values()
        .filter(|it| {
            &it.inquiry == inquiry
                && lens.role_of(&it.slot) == SlotRole::Option
                && s.item_states.get(&it.id) != Some(&ItemState::Dropped)
        })
        .collect();
    let tests: Vec<&Item> = s
        .items
        .values()
        .filter(|it| {
            &it.inquiry == inquiry
                && lens.role_of(&it.slot) == SlotRole::Test
                && s.item_states.get(&it.id) != Some(&ItemState::Dropped)
        })
        .collect();

    let mut out = Vec::new();
    for test in tests {
        // Parse explicit `likelihood:<option_id>:<outcome>` fields
        let mut rows: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
        for ((item_id, key), val) in &s.item_fields {
            if item_id != &test.id {
                continue;
            }
            if let Some(rest) = key.strip_prefix("likelihood:")
                && let Some((opt_id, outcome)) = rest.split_once(':')
                && let FieldValue::Measure { lo, hi, .. } = val
            {
                let p = 0.5 * (*lo + *hi);
                rows.entry(opt_id.to_owned())
                    .or_default()
                    .insert(outcome.to_owned(), p);
            }
        }

        if rows.len() >= 2 {
            // Validate every likelihood row sums to 1 +/- 1e-6 (never silently normalize!).
            for (opt_id, dist) in &rows {
                let sum: f64 = dist.values().sum();
                if (sum - 1.0).abs() > 1e-6 || dist.values().any(|&p| !p.is_finite() || p < 0.0) {
                    return Err(format!(
                        "likelihood row for test {} option {opt_id} must sum to 1.0 (got {sum:.6})",
                        test.id
                    ));
                }
            }
            let h_count = rows.len();
            let prior = vec![1.0 / h_count as f64; h_count];
            let outcomes: Vec<String> = rows
                .values()
                .flat_map(|m| m.keys().cloned())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            let mut expected_post_h = 0.0;
            for o in &outcomes {
                let mut po = 0.0;
                let mut post = Vec::with_capacity(h_count);
                for (i, dist) in rows.values().enumerate() {
                    let like = dist.get(o).copied().unwrap_or(0.0);
                    po += prior[i] * like;
                    post.push(prior[i] * like);
                }
                if po > 1e-15 {
                    for p in &mut post {
                        *p /= po;
                    }
                    expected_post_h += po * entropy(&post);
                }
            }
            let eig = (entropy(&prior) - expected_post_h).max(0.0);
            // Chernoff information between first two hypotheses via 101-point grid search over lambda in [0,1]
            let mut chernoff = None;
            if rows.len() == 2 {
                let mut it = rows.values();
                if let (Some(d0), Some(d1)) = (it.next(), it.next()) {
                    let mut min_sum = f64::INFINITY;
                    for k in 0..=100 {
                        let lam = k as f64 / 100.0;
                        let s_val: f64 = outcomes
                            .iter()
                            .map(|o| {
                                let p0 = d0.get(o).copied().unwrap_or(0.0);
                                let p1 = d1.get(o).copied().unwrap_or(0.0);
                                if p0 <= 0.0 || p1 <= 0.0 {
                                    0.0
                                } else {
                                    p0.powf(lam) * p1.powf(1.0 - lam)
                                }
                            })
                            .sum();
                        if s_val < min_sum {
                            min_sum = s_val;
                        }
                    }
                    // Perfectly separating tests (min_sum == 0) achieve maximal finite Chernoff info (~34.54 nats)
                    chernoff = Some(-min_sum.max(1e-15).ln());
                }
            }
            out.push(SignpostRank {
                test_id: test.id.clone(),
                test_text: test.text.clone(),
                separated_hypotheses: rows.len(),
                eig_nats: Some(eig),
                chernoff_info: chernoff,
                assumed_likelihood: true,
                note:
                    "Uniform prior EIG (nats); dollar EVSI suppressed without calibrated utilities."
                        .into(),
            });
        } else {
            // Deterministic hypothesis separation count from linked statements/mentions
            let test_lower = test.text.to_ascii_lowercase();
            let sep = options
                .iter()
                .filter(|opt| {
                    let o_words: Vec<&str> = opt
                        .text
                        .split_whitespace()
                        .filter(|w| w.chars().count() >= 3)
                        .collect();
                    o_words
                        .iter()
                        .any(|w| test_lower.contains(&w.to_ascii_lowercase()))
                        || !test.statements.is_empty()
                })
                .count();
            out.push(SignpostRank {
                test_id: test.id.clone(),
                test_text: test.text.clone(),
                separated_hypotheses: sep,
                eig_nats: None,
                chernoff_info: None,
                assumed_likelihood: false,
                note: "Ranked by hypothesis separation count (no likelihood table provided)."
                    .into(),
            });
        }
    }

    out.sort_by(|a, b| {
        b.eig_nats
            .unwrap_or(-1.0)
            .total_cmp(&a.eig_nats.unwrap_or(-1.0))
            .then(b.separated_hypotheses.cmp(&a.separated_hypotheses))
            .then(a.test_id.cmp(&b.test_id))
    });
    Ok(out)
}

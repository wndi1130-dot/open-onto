//! Deterministic evidence-locked option ranking with interval sensitivity.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Cell, CellValue, Criterion, Direction, InquiryId, ItemId, ItemState, RankRange, State,
};

const EPS: f64 = 1e-12;

fn option_ids(state: &State, inquiry: &InquiryId) -> Vec<ItemId> {
    state
        .items
        .values()
        .filter(|it| {
            it.inquiry == *inquiry
                && it.slot == "option"
                && state.item_states.get(&it.id) != Some(&ItemState::Dropped)
        })
        .map(|it| it.id.clone())
        .collect()
}

fn criteria_for(state: &State, inquiry: &InquiryId) -> Vec<(ItemId, Criterion)> {
    state
        .criteria
        .values()
        .filter(|c| {
            state
                .items
                .get(&c.item)
                .is_some_and(|it| it.inquiry == *inquiry)
        })
        .map(|c| (c.item.clone(), c.clone()))
        .collect()
}

fn merged_cells<'a>(
    state: &'a State,
    overrides: &'a [Cell],
) -> BTreeMap<(ItemId, ItemId), &'a Cell> {
    let mut m: BTreeMap<(ItemId, ItemId), &'a Cell> = BTreeMap::new();
    for ((o, c), cell) in &state.cells {
        m.insert((o.clone(), c.clone()), cell);
    }
    for cell in overrides {
        m.insert((cell.option.clone(), cell.criterion.clone()), cell);
    }
    m
}

pub fn numeric(v: &CellValue, crit: &Criterion) -> Option<(f64, f64, bool)> {
    use crate::units::{Interval, convert, parse_unit};
    match v {
        CellValue::Number { v } => Some((*v, *v, false)),
        CellValue::Rating { v } => Some((f64::from(*v), f64::from(*v), true)),
        CellValue::Measure { lo, hi, unit } => {
            let target = crit.unit.as_deref().unwrap_or("");
            let from = parse_unit(unit.as_deref().unwrap_or(target)).ok()?;
            let v = convert(
                Interval::new(*lo, *hi).ok()?,
                &from,
                &parse_unit(target).ok()?,
            )
            .ok()?;
            Some((v.lo, v.hi, false))
        }
        _ => None,
    }
}

fn violates(dir: &Direction, v: f64) -> bool {
    match dir {
        Direction::AtLeast { limit } => v + EPS < *limit,
        Direction::AtMost { limit } => v - EPS > *limit,
        Direction::HigherBetter | Direction::LowerBetter => false,
    }
}

fn is_scored(c: &Criterion) -> bool {
    c.weight > 0.0
        && matches!(
            c.direction,
            Direction::HigherBetter | Direction::LowerBetter
        )
}

fn is_constraint(c: &Criterion) -> bool {
    matches!(
        c.direction,
        Direction::AtLeast { .. } | Direction::AtMost { .. }
    )
}

fn normalize(dir: Direction, v: f64, is_rating: bool, min_v: f64, max_v: f64) -> f64 {
    let base = if is_rating {
        ((v - 1.0) / 4.0).clamp(0.0, 1.0)
    } else if (max_v - min_v).abs() < EPS {
        1.0
    } else {
        (v - min_v) / (max_v - min_v)
    };
    match dir {
        Direction::LowerBetter => 1.0 - base,
        _ => base,
    }
}

/// Rank the `option` items of an inquiry, treating missing/unknown cells as `[0, weight]`
/// intervals so scores stay evidence-locked under uncertainty.
pub fn rank(state: &State, inquiry: &InquiryId, overrides: &[Cell]) -> Vec<RankRange> {
    rank_with_weights(state, inquiry, overrides, &BTreeMap::new())
}

/// Rank options with both cell overrides and optional criterion weight overrides.
pub fn rank_with_weights(
    state: &State,
    inquiry: &InquiryId,
    overrides: &[Cell],
    weight_overrides: &BTreeMap<ItemId, f64>,
) -> Vec<RankRange> {
    let options = option_ids(state, inquiry);
    let mut criteria = criteria_for(state, inquiry);
    for (cid, crit) in &mut criteria {
        if let Some(&w) = weight_overrides.get(cid)
            && w.is_finite()
            && w >= 0.0
        {
            crit.weight = w;
        }
    }
    let computed = crate::sim::resolved_cells(state, overrides);
    let mut cells = merged_cells(state, overrides);
    for cell in &computed {
        cells.insert((cell.option.clone(), cell.criterion.clone()), cell);
    }

    let total_options = options.len();

    // Precompute per-criterion min/max over all numeric observations (all options).
    let mut bounds: BTreeMap<ItemId, (f64, f64)> = BTreeMap::new();
    for (cid, crit) in &criteria {
        if !is_scored(crit) {
            continue;
        }
        let mut mn = f64::INFINITY;
        let mut mx = f64::NEG_INFINITY;
        let mut any = false;
        for oid in &options {
            if let Some(cell) = cells.get(&(oid.clone(), cid.clone()))
                && let Some((lo, hi, is_rating)) = numeric(&cell.value, crit)
                && !is_rating
            {
                any = true;
                mn = mn.min(lo);
                mx = mx.max(hi);
            }
        }
        if any {
            bounds.insert(cid.clone(), (mn, mx));
        }
    }

    type PartialOption = (ItemId, String, f64, f64, Vec<ItemId>, Vec<ItemId>, bool);
    let mut partials: Vec<PartialOption> = Vec::new();
    let active_weight_raw: f64 = criteria
        .iter()
        .filter(|(_, c)| is_scored(c))
        .map(|(_, c)| c.weight)
        .sum();
    let active_weight = if active_weight_raw > 0.0 {
        active_weight_raw
    } else {
        1.0
    };

    for oid in &options {
        let text = state
            .items
            .get(oid)
            .map(|it| it.text.clone())
            .unwrap_or_default();

        let mut disqualified: Vec<ItemId> = Vec::new();
        let mut unknown: BTreeSet<ItemId> = BTreeSet::new();
        let mut has_unknown_constraint = false;
        let mut min_score = 0.0_f64;
        let mut max_score = 0.0_f64;

        // Hard constraints: missing/unknown/text on a constraint CANNOT silently pass as guaranteed!
        for (cid, crit) in criteria.iter().filter(|(_, c)| is_constraint(c)) {
            match cells
                .get(&(oid.clone(), cid.clone()))
                .and_then(|c| numeric(&c.value, crit))
            {
                Some((lo, hi, _)) => {
                    let (a, b) = (violates(&crit.direction, lo), violates(&crit.direction, hi));
                    if a && b {
                        disqualified.push(cid.clone());
                    } else if a || b {
                        unknown.insert(cid.clone());
                        has_unknown_constraint = true;
                    }
                }
                None => {
                    unknown.insert(cid.clone());
                    has_unknown_constraint = true;
                }
            }
        }
        disqualified.sort();

        // Scored criteria: Unknown, missing, AND unparsed Text cells become [0, weight] uncertainty.
        if disqualified.is_empty() {
            for (cid, crit) in criteria.iter().filter(|(_, c)| is_scored(c)) {
                match cells.get(&(oid.clone(), cid.clone())) {
                    Some(cell) => match &cell.value {
                        CellValue::Unknown | CellValue::Text { .. } => {
                            unknown.insert(cid.clone());
                            max_score += crit.weight;
                        }
                        v => {
                            if let Some((lo, hi, is_rating)) = numeric(v, crit) {
                                let (mn, mx) = bounds.get(cid).copied().unwrap_or((lo, hi));
                                let a = normalize(crit.direction, lo, is_rating, mn, mx);
                                let b = normalize(crit.direction, hi, is_rating, mn, mx);
                                min_score += crit.weight * a.min(b);
                                max_score += crit.weight * a.max(b);
                            } else {
                                unknown.insert(cid.clone());
                                max_score += crit.weight;
                            }
                        }
                    },
                    None => {
                        unknown.insert(cid.clone());
                        max_score += crit.weight;
                    }
                }
            }
        } else {
            min_score = 0.0;
            max_score = 0.0;
        }

        min_score /= active_weight;
        max_score /= active_weight;

        partials.push((
            oid.clone(),
            text,
            min_score,
            max_score,
            disqualified,
            unknown.into_iter().collect(),
            has_unknown_constraint,
        ));
    }

    let qualified: Vec<&PartialOption> = partials.iter().filter(|p| p.4.is_empty()).collect();
    let qualified_count = qualified.len();

    // Precompute which scored numeric criteria have at least one non-numeric/missing cell across
    // ALL non-dropped `options` (including disqualified options, because `bounds` spans all `options`!).
    let mut numeric_has_unknown: BTreeSet<ItemId> = BTreeSet::new();
    for (cid, crit) in &criteria {
        if is_scored(crit)
            && bounds.contains_key(cid)
            && options.iter().any(|oid| {
                cells
                    .get(&(oid.clone(), cid.clone()))
                    .and_then(|c| numeric(&c.value, crit))
                    .is_none()
            })
        {
            numeric_has_unknown.insert(cid.clone());
        }
    }

    // Exact pairwise score difference bounds `score(b) - score(a)` across all realizations of
    // unknown cells, including multi-criterion normalization scale shifts on numeric criteria.
    // Returns `(min_diff, max_diff, strictly_positive_always, strictly_negative_always)`.
    let pairwise_diff = |a: &ItemId, b: &ItemId| -> (f64, f64, bool, bool) {
        let mut min_d = 0.0_f64;
        let mut max_d = 0.0_f64;
        let mut any_strict_pos = false;
        let mut any_strict_neg = false;
        let mut all_non_neg = true;
        let mut all_non_pos = true;

        for (cid, crit) in criteria.iter().filter(|(_, c)| is_scored(c)) {
            let ca = cells
                .get(&(a.clone(), cid.clone()))
                .and_then(|c| numeric(&c.value, crit));
            let cb = cells
                .get(&(b.clone(), cid.clone()))
                .and_then(|c| numeric(&c.value, crit));
            let w = crit.weight;
            let (lo, hi, spos, sneg) = match (ca, cb) {
                (Some((va, ha, ra)), Some((vb, hb, rb))) if va != ha || vb != hb => {
                    let (mn, mx) = bounds.get(cid).copied().unwrap_or((va.min(vb), ha.max(hb)));
                    let a = normalize(crit.direction, va, ra, mn, mx);
                    let b = normalize(crit.direction, ha, ra, mn, mx);
                    let c = normalize(crit.direction, vb, rb, mn, mx);
                    let d = normalize(crit.direction, hb, rb, mn, mx);
                    let lo = c.min(d) - a.max(b);
                    let hi = c.max(d) - a.min(b);
                    (lo, hi, lo > EPS, hi < -EPS)
                }
                (Some((va, _, ra)), Some((vb, _, rb))) => {
                    let (mn, mx) = bounds.get(cid).copied().unwrap_or((va.min(vb), va.max(vb)));
                    let na = normalize(crit.direction, va, ra, mn, mx);
                    let nb = normalize(crit.direction, vb, rb, mn, mx);
                    let d = nb - na;
                    if !ra && !rb && numeric_has_unknown.contains(cid) {
                        // Unknown on a numeric criterion can arbitrarily compress |nb - na| toward 0,
                        // but never flips its sign!
                        if d > EPS {
                            (0.0, d, true, false)
                        } else if d < -EPS {
                            (d, 0.0, false, true)
                        } else {
                            (0.0, 0.0, false, false)
                        }
                    } else {
                        (d, d, d > EPS, d < -EPS)
                    }
                }
                (Some((va, _, true)), None) => {
                    // Fixed 1..=5 rating scale: A is fixed, B is in [0, 1].
                    let na = normalize(crit.direction, va, true, 1.0, 5.0);
                    (-na, 1.0 - na, false, false)
                }
                (None, Some((vb, _, true))) => {
                    let nb = normalize(crit.direction, vb, true, 1.0, 5.0);
                    (nb - 1.0, nb, false, false)
                }
                _ => (-1.0, 1.0, false, false),
            };
            min_d += w * lo;
            max_d += w * hi;
            if spos {
                any_strict_pos = true;
            }
            if sneg {
                any_strict_neg = true;
            }
            if lo < -EPS {
                all_non_neg = false;
            }
            if hi > EPS {
                all_non_pos = false;
            }
        }
        let strictly_pos_always = min_d > EPS || (min_d >= -EPS && all_non_neg && any_strict_pos);
        let strictly_neg_always = max_d < -EPS || (max_d <= EPS && all_non_pos && any_strict_neg);
        (min_d, max_d, strictly_pos_always, strictly_neg_always)
    };

    let mut ranges: Vec<RankRange> = Vec::with_capacity(total_options);
    for p in &partials {
        let (oid, text, min_score, max_score, disq, unk, has_unk_con) = p;
        let (best, mut worst) = if disq.is_empty() {
            // A rival `o` forces `oid` down in `best_rank` ONLY if `o` is guaranteed qualified
            // (no unknown hard constraints) AND `o` strictly beats `oid` across all realizations!
            let best = 1 + qualified
                .iter()
                .filter(|o| {
                    if o.0 == *oid || o.6 {
                        return false;
                    }
                    let (_, _, b_always_beats_a, _) = pairwise_diff(oid, &o.0);
                    b_always_beats_a
                })
                .count();
            // A rival `o` can push `oid` down in `worst_rank` if `o` is not provably strictly worse.
            let worst = 1 + qualified
                .iter()
                .filter(|o| {
                    if o.0 == *oid {
                        return false;
                    }
                    let (_, _, _, b_always_loses_to_a) = pairwise_diff(oid, &o.0);
                    !b_always_loses_to_a
                })
                .count();
            (best, worst.max(best))
        } else {
            (qualified_count + 1, total_options)
        };
        // If an option has an unmeasured hard constraint, it might be disqualified once measured.
        if *has_unk_con && disq.is_empty() {
            worst = total_options;
        }
        ranges.push(RankRange {
            option: oid.clone(),
            option_text: text.clone(),
            min_score: *min_score,
            max_score: *max_score,
            best_rank: best,
            worst_rank: worst,
            disqualified_by: disq.clone(),
            unknown_criteria: unk.clone(),
        });
    }

    ranges.sort_by(|a, b| {
        let aq = a.disqualified_by.is_empty();
        let bq = b.disqualified_by.is_empty();
        bq.cmp(&aq)
            .then_with(|| {
                let asum = a.min_score + a.max_score;
                let bsum = b.min_score + b.max_score;
                bsum.partial_cmp(&asum).unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| {
                b.min_score
                    .partial_cmp(&a.min_score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.option.0.cmp(&b.option.0))
    });

    ranges
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ProfileDiagnostic {
    pub kind: &'static str,
    pub title: String,
    pub option: Option<ItemId>,
    pub criteria: Vec<ItemId>,
    pub normalized_spread: Option<f64>,
}

/// A relative spread retains small differences that would be stretched to
/// [0,1] by ranking's local min/max. This diagnostic never changes rank.
pub fn profile_diagnostics(s: &State, inquiry: &InquiryId) -> Vec<ProfileDiagnostic> {
    let options = option_ids(s, inquiry);
    let mut out = Vec::new();
    if options.len() < 2 {
        return out;
    }
    let computed = crate::sim::resolved_cells(s, &[]);
    let cells = merged_cells(s, &computed);
    let mut totals = vec![0.; options.len()];
    let mut wins = vec![Vec::new(); options.len()];
    for (id, c) in criteria_for(s, inquiry)
        .into_iter()
        .filter(|(_, c)| is_scored(c))
    {
        let observed: Vec<_> = options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| {
                let v = &cells.get(&(o.clone(), id.clone()))?.value;
                let (lo, hi, rating) = numeric(v, &c)?;
                Some((i, lo, hi, rating))
            })
            .collect();
        if observed.len() < 2 {
            continue;
        }
        let min = observed.iter().map(|t| t.1).fold(f64::INFINITY, f64::min);
        let max = observed
            .iter()
            .map(|t| t.2)
            .fold(f64::NEG_INFINITY, f64::max);
        let scale = if observed.iter().all(|t| t.3) {
            4.
        } else {
            min.abs().max(max.abs()).max(1.)
        };
        let spread = (max - min) / scale;
        if spread < 0.1 && observed.len() == options.len() {
            out.push(ProfileDiagnostic {
                kind: "CriterionParityConvergence",
                title: s.items[&id].text.clone(),
                option: None,
                criteria: vec![id.clone()],
                normalized_spread: Some(spread),
            });
        }
        let mut scores = Vec::new();
        for (i, lo, hi, rating) in observed {
            let score = normalize(c.direction, lo * 0.5 + hi * 0.5, rating, min, max);
            totals[i] += score;
            scores.push((i, score));
        }
        let best = scores.iter().map(|t| t.1).fold(f64::NEG_INFINITY, f64::max);
        if scores.iter().any(|t| t.1 + EPS < best) {
            for (i, v) in scores {
                if v + EPS >= best {
                    wins[i].push(id.clone());
                }
            }
        }
    }
    let mean = totals.iter().sum::<f64>() / options.len() as f64;
    for (i, option) in options.into_iter().enumerate() {
        if totals[i] + EPS < mean && (1..=2).contains(&wins[i].len()) {
            out.push(ProfileDiagnostic {
                kind: "DivergentProfile",
                title: s.items[&option].text.clone(),
                option: Some(option),
                criteria: std::mem::take(&mut wins[i]),
                normalized_spread: None,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{InquiryOpen, Item};

    fn base_state() -> (State, InquiryId) {
        let mut s = State::default();
        let iq = InquiryId("iq1".into());
        s.inquiries.insert(
            iq.clone(),
            InquiryOpen {
                id: iq.clone(),
                title: "t".into(),
                question: "q".into(),
                lens: "decide".into(),
            },
        );
        for (id, text) in [("o1", "Alpha"), ("o2", "Beta"), ("o3", "Gamma")] {
            s.items.insert(
                ItemId(id.into()),
                Item {
                    id: ItemId(id.into()),
                    inquiry: iq.clone(),
                    slot: "option".into(),
                    text: text.into(),
                    parent: None,
                    statements: vec![],
                },
            );
        }
        (s, iq)
    }

    fn crit(s: &mut State, id: &str, dir: Direction, weight: f64) {
        let iq = s
            .inquiries
            .keys()
            .next()
            .cloned()
            .unwrap_or_else(|| InquiryId("iq1".into()));
        s.items.insert(
            ItemId(id.into()),
            Item {
                id: ItemId(id.into()),
                inquiry: iq,
                slot: "criterion".into(),
                text: id.into(),
                parent: None,
                statements: vec![],
            },
        );
        s.criteria.insert(
            ItemId(id.into()),
            Criterion {
                item: ItemId(id.into()),
                weight,
                direction: dir,
                unit: None,
            },
        );
    }

    fn num_cell(o: &str, c: &str, v: f64) -> Cell {
        Cell {
            option: ItemId(o.into()),
            criterion: ItemId(c.into()),
            value: CellValue::Number { v },
            statement: None,
        }
    }

    #[test]
    fn unknown_interval_gives_full_range() {
        let (mut s, iq) = base_state();
        crit(&mut s, "c", Direction::HigherBetter, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c".into())),
            num_cell("o1", "c", 10.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c".into())),
            num_cell("o2", "c", 5.0),
        );
        // o3 has no cell -> Unknown interval [0,1]
        let r = rank(&s, &iq, &[]);
        let o3 = r.iter().find(|x| x.option.0 == "o3").unwrap();
        assert_eq!(o3.min_score, 0.0);
        assert_eq!(o3.max_score, 1.0);
        assert_eq!(o3.best_rank, 1);
        assert_eq!(o3.worst_rank, 3);
        assert_eq!(o3.unknown_criteria, vec![ItemId("c".into())]);
        assert_eq!(r.len(), 3);
    }

    #[test]
    fn hard_constraint_disqualifies() {
        let (mut s, iq) = base_state();
        crit(&mut s, "c", Direction::HigherBetter, 1.0);
        crit(&mut s, "lim", Direction::AtMost { limit: 100.0 }, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c".into())),
            num_cell("o1", "c", 10.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c".into())),
            num_cell("o2", "c", 5.0),
        );
        s.cells.insert(
            (ItemId("o1".into()), ItemId("lim".into())),
            num_cell("o1", "lim", 50.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("lim".into())),
            num_cell("o2", "lim", 200.0),
        );
        let r = rank(&s, &iq, &[]);
        let o2 = r.iter().find(|x| x.option.0 == "o2").unwrap();
        assert_eq!(o2.disqualified_by, vec![ItemId("lim".into())]);
        assert_eq!(r.last().unwrap().option.0, "o2");
        // o1 and o3 are qualified (2), so disqualified o2 ranks 3..=3.
        assert_eq!(o2.best_rank, 3);
        assert_eq!(o2.worst_rank, 3);
    }

    #[test]
    fn override_flips_rank() {
        let (mut s, iq) = base_state();
        crit(&mut s, "c", Direction::HigherBetter, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c".into())),
            num_cell("o1", "c", 10.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c".into())),
            num_cell("o2", "c", 5.0),
        );
        s.cells.insert(
            (ItemId("o3".into()), ItemId("c".into())),
            num_cell("o3", "c", 1.0),
        );
        let before = rank(&s, &iq, &[]);
        assert_eq!(before[0].option.0, "o1");
        assert_eq!(before[1].option.0, "o2");

        let ov = vec![num_cell("o2", "c", 20.0)];
        let after = rank(&s, &iq, &ov);
        assert_eq!(after[0].option.0, "o2");
        assert_eq!(after[1].option.0, "o1");
    }

    #[test]
    fn lower_better_and_rating() {
        let (mut s, iq) = base_state();
        crit(&mut s, "c", Direction::LowerBetter, 1.0);
        s.item_states
            .insert(ItemId("o3".into()), ItemState::Dropped);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c".into())),
            num_cell("o1", "c", 10.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c".into())),
            num_cell("o2", "c", 1.0),
        );
        let r = rank(&s, &iq, &[]);
        assert_eq!(r[0].option.0, "o2");
        assert_eq!(r[1].option.0, "o1");
        let o2 = r.iter().find(|x| x.option.0 == "o2").unwrap();
        assert!((o2.min_score - 1.0).abs() < 1e-9);
    }

    #[test]
    fn weight_override_flips_rank() {
        let (mut s, iq) = base_state();
        s.item_states
            .insert(ItemId("o3".into()), ItemState::Dropped);
        crit(&mut s, "speed", Direction::HigherBetter, 1.0);
        crit(&mut s, "cost", Direction::LowerBetter, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("speed".into())),
            num_cell("o1", "speed", 100.0),
        );
        s.cells.insert(
            (ItemId("o1".into()), ItemId("cost".into())),
            num_cell("o1", "cost", 90.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("speed".into())),
            num_cell("o2", "speed", 20.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("cost".into())),
            num_cell("o2", "cost", 10.0),
        );
        let mut weights = BTreeMap::new();
        weights.insert(ItemId("cost".into()), 5.0);
        let r = rank_with_weights(&s, &iq, &[], &weights);
        assert_eq!(r[0].option.0, "o2");
    }

    #[test]
    fn dropped_options_excluded() {
        let (mut s, iq) = base_state();
        crit(&mut s, "c", Direction::HigherBetter, 1.0);
        s.item_states
            .insert(ItemId("o3".into()), ItemState::Dropped);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c".into())),
            num_cell("o1", "c", 3.0),
        );
        let r = rank(&s, &iq, &[]);
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|x| x.option.0 != "o3"));
    }

    #[test]
    fn text_cells_treated_as_unknown_on_scored_criterion() {
        let (mut s, iq) = base_state();
        crit(&mut s, "c", Direction::HigherBetter, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c".into())),
            Cell {
                option: ItemId("o1".into()),
                criterion: ItemId("c".into()),
                value: CellValue::Text { v: "$500".into() },
                statement: None,
            },
        );
        let r = rank(&s, &iq, &[]);
        let o1 = r.iter().find(|x| x.option.0 == "o1").unwrap();
        assert_eq!(o1.min_score, 0.0);
        assert_eq!(o1.max_score, 1.0);
        assert_eq!(o1.unknown_criteria, vec![ItemId("c".into())]);
    }

    #[test]
    fn normalization_scale_shift_and_unknown_constraint_widen_rank_honestly() {
        // Opus 5.6 B3 counterexample: o1=(10,5), o2=(5,10), o3=(unknown,0).
        // If o3's unknown is 100, o1 drops to rank 3 — worst_rank must NOT falsely claim 1!
        let (mut s, iq) = base_state();
        crit(&mut s, "c1", Direction::HigherBetter, 1.0);
        crit(&mut s, "c2", Direction::HigherBetter, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c1".into())),
            num_cell("o1", "c1", 10.0),
        );
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c2".into())),
            num_cell("o1", "c2", 5.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c1".into())),
            num_cell("o2", "c1", 5.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c2".into())),
            num_cell("o2", "c2", 10.0),
        );
        s.cells.insert(
            (ItemId("o3".into()), ItemId("c2".into())),
            num_cell("o3", "c2", 0.0),
        );
        let r = rank(&s, &iq, &[]);
        let o1 = r.iter().find(|x| x.option.0 == "o1").unwrap();
        assert_eq!(o1.best_rank, 1);
        assert_eq!(
            o1.worst_rank, 3,
            "o1 can fall to rank 3 if o3.c1 is very large"
        );

        // Unknown hard constraint widens worst_rank to total_options and surfaces in unknown_criteria.
        crit(&mut s, "cap", Direction::AtMost { limit: 100.0 }, 1.0);
        let r2 = rank(&s, &iq, &[]);
        let o2 = r2.iter().find(|x| x.option.0 == "o2").unwrap();
        assert!(o2.unknown_criteria.contains(&ItemId("cap".into())));
        assert_eq!(o2.worst_rank, 3);
    }

    #[test]
    fn multi_criterion_unknowns_and_unknown_leader_constraint_counterexamples() {
        // Counterexample 1 (Opus 5.6 Turn 2): weights 1:1:10, P=(10,10,95), Q=(5,5,100), R=(unk,unk,0).
        // If R's two unknowns are 1000, Q beats P -> P must NOT claim 1..=1!
        let (mut s, iq) = base_state();
        crit(&mut s, "c1", Direction::HigherBetter, 1.0);
        crit(&mut s, "c2", Direction::HigherBetter, 1.0);
        crit(&mut s, "c3", Direction::HigherBetter, 10.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c1".into())),
            num_cell("o1", "c1", 10.0),
        );
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c2".into())),
            num_cell("o1", "c2", 10.0),
        );
        s.cells.insert(
            (ItemId("o1".into()), ItemId("c3".into())),
            num_cell("o1", "c3", 95.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c1".into())),
            num_cell("o2", "c1", 5.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c2".into())),
            num_cell("o2", "c2", 5.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("c3".into())),
            num_cell("o2", "c3", 100.0),
        );
        s.cells.insert(
            (ItemId("o3".into()), ItemId("c3".into())),
            num_cell("o3", "c3", 0.0),
        );
        let r = rank(&s, &iq, &[]);
        let p = r.iter().find(|x| x.option.0 == "o1").unwrap();
        assert!(
            p.worst_rank >= 2,
            "P must not claim 1..=1 when R has two unknowns: {p:?}"
        );

        // Counterexample 2 (Opus 5.6 Turn 2): P leads Q on score, but P has an unknown hard constraint.
        // If P fails its constraint, Q becomes rank 1 -> Q.best_rank MUST be 1!
        let (mut s2, iq2) = base_state();
        s2.item_states
            .insert(ItemId("o3".into()), ItemState::Dropped);
        crit(&mut s2, "score", Direction::HigherBetter, 1.0);
        crit(&mut s2, "limit", Direction::AtMost { limit: 50.0 }, 1.0);
        s2.cells.insert(
            (ItemId("o1".into()), ItemId("score".into())),
            num_cell("o1", "score", 100.0),
        );
        s2.cells.insert(
            (ItemId("o2".into()), ItemId("score".into())),
            num_cell("o2", "score", 50.0),
        );
        // o2 passes limit; o1 limit is Unknown!
        s2.cells.insert(
            (ItemId("o2".into()), ItemId("limit".into())),
            num_cell("o2", "limit", 10.0),
        );
        let r2 = rank(&s2, &iq2, &[]);
        let q = r2.iter().find(|x| x.option.0 == "o2").unwrap();
        assert_eq!(
            q.best_rank, 1,
            "Q must have best_rank=1 when leader P has unknown constraint: {q:?}"
        );

        // Counterexample 3 (Opus 5.6 Turn 3): R is disqualified by a hard constraint AND has
        // unknown numeric cells on c1/c2 — since `bounds` spans all options, P must STILL widen!
        crit(&mut s, "hard_cap", Direction::AtMost { limit: 10.0 }, 1.0);
        s.cells.insert(
            (ItemId("o1".into()), ItemId("hard_cap".into())),
            num_cell("o1", "hard_cap", 5.0),
        );
        s.cells.insert(
            (ItemId("o2".into()), ItemId("hard_cap".into())),
            num_cell("o2", "hard_cap", 5.0),
        );
        s.cells.insert(
            (ItemId("o3".into()), ItemId("hard_cap".into())),
            num_cell("o3", "hard_cap", 999.0),
        );
        let r3 = rank(&s, &iq, &[]);
        let p3 = r3.iter().find(|x| x.option.0 == "o1").unwrap();
        assert!(
            p3.worst_rank >= 2,
            "P must still widen when disqualified R has unknown numeric cells: {p3:?}"
        );
    }
}

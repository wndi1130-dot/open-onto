//! Read-only projections. No attribution vocabulary is used to turn an
//! observer's basis into an equivalence. Only an identical currency is redundant.
use crate::{
    model::{Measurement, MeasurementId, PeriodVia, State},
    quantity::{Index, Reading, Slot, only_source},
    quotient::name_key,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub fn basis(raw: &str, unit: &str) -> String {
    let code = unit.split('/').next().unwrap_or_default();
    let key = name_key(raw);
    if !crate::units::currency_shape(code) {
        return key;
    }
    key.split_whitespace()
        .filter(|t| !t.eq_ignore_ascii_case(code))
        .collect::<Vec<_>>()
        .join(" ")
}

/// These markers are protected parts of the comparison key. All other words
/// stay in the strict key too. There is no list of trusted speakers or postures.
pub fn reality(raw: &str) -> BTreeSet<String> {
    let key = name_key(raw);
    let mut locked: BTreeSet<_> = key
        .split_whitespace()
        .filter(|w| {
            matches!(
                *w,
                "f" | "e"
                    | "forecast"
                    | "forecasts"
                    | "forecasted"
                    | "target"
                    | "targets"
                    | "targeted"
                    | "guidance"
                    | "guided"
                    | "estimate"
                    | "estimates"
                    | "estimated"
                    | "project"
                    | "projected"
                    | "projection"
                    | "projections"
                    | "preliminary"
                    | "budget"
                    | "budgets"
                    | "budgeted"
                    | "design"
                    | "designed"
                    | "consensus"
                    | "hypothetical"
                    | "planned"
            ) || (w.len() >= 2
                && matches!(w.as_bytes().last(), Some(b'e' | b'f'))
                && w.as_bytes()[w.len() - 2].is_ascii_digit())
        })
        .map(str::to_owned)
        .collect();
    if format!(" {key} ").contains(" pro forma ") {
        locked.insert("pro forma".into());
    }
    locked
}

pub fn printed<'a>(basis: &str, passages: impl IntoIterator<Item = &'a str>) -> bool {
    printed_cached(basis, passages, &mut BTreeMap::new())
}

pub(crate) fn printed_cached<'a>(
    basis: &str,
    passages: impl IntoIterator<Item = &'a str>,
    keys: &mut BTreeMap<&'a str, String>,
) -> bool {
    let wanted = name_key(basis);
    let mut missing: BTreeSet<_> = wanted.split_whitespace().collect();
    for text in passages {
        if missing.is_empty() {
            return true;
        }
        for token in keys
            .entry(text)
            .or_insert_with(|| name_key(text))
            .split_whitespace()
        {
            missing.remove(token);
        }
    }
    missing.is_empty()
}

pub(crate) fn header(m: &Measurement) -> bool {
    matches!(
        m.period_note.as_ref().map(|n| n.via),
        Some(PeriodVia::DocHeader { .. })
    )
}

pub const DOC_ASSUMPTION: &str = "the document reporting period applies to both readings";
pub const ROUNDING_ASSUMPTION: &str =
    "rounding_dependent: trailing zeros indicate the printed precision";

/// More than one independent premise is counted but cannot reach a writer.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssumptionStats {
    pub multi_assumption_suppressed: usize,
    pub rounding_dependent: usize,
    pub doc_header_only: usize,
    pub reality_separated: usize,
    pub ambiguous: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub a: MeasurementId,
    pub b: MeasurementId,
    pub basis: [String; 2],
    pub assumption_cost: u8,
    pub assumptions: [String; 1],
    pub unprinted: bool,
}

pub(crate) fn basis_premise(a: &str, b: &str, printed_a: bool, printed_b: bool) -> String {
    let note = match (printed_a, printed_b) {
        (false, true) => Some(a),
        (true, false) => Some(b),
        _ => None,
    };
    match note {
        Some(n) => format!(
            "basis: {a} vs {b}. Unprinted basis note '{n}' does not change accounting scope"
        ),
        None if !printed_a && !printed_b => {
            format!("basis: {a} vs {b}. These unprinted notes describe the same scope")
        }
        None => format!("basis: {a} vs {b}"),
    }
}

pub(crate) fn candidates(
    s: &State,
    index: &Index<'_>,
    stats: &mut AssumptionStats,
) -> Vec<Candidate> {
    // The relaxed search key omits exactly one coordinate. Dimension, per,
    // kind, deductions and calendar still participate in every lookup.
    let mut families = BTreeMap::<Slot, Vec<(&Slot, &[Reading<'_>])>>::new();
    for (slot, rs) in &index.slots {
        if slot.period.is_empty() {
            continue;
        }
        let mut key = slot.clone();
        key.basis.clear();
        families.entry(key).or_default().push((slot, rs));
    }
    let mut out = Vec::new();
    for group in families.values() {
        for (i, &(left, ls)) in group.iter().enumerate() {
            for &(right, rs) in &group[i + 1..] {
                if reality(&left.basis) != reality(&right.basis) {
                    stats.reality_separated += 1;
                    continue;
                }
                let pair = ls
                    .iter()
                    .flat_map(|a| rs.iter().map(move |b| (a, b)))
                    .find(|(a, b)| {
                        let src =
                            |m: &Measurement| s.statements.get(&m.statement).and_then(only_source);
                        matches!((src(a.m),src(b.m)),(Some(x),Some(y)) if x!=y)
                            && matches!((a.exact,b.exact),(Some(x),Some(y)) if x.meet(y)==Ok(None))
                    });
                let Some((a, b)) = pair else {
                    continue;
                };
                if header(a.m) && header(b.m)
                    || !matches!((a.coarse,b.coarse),(Some(x),Some(y)) if x.meet(y)==Ok(None))
                {
                    stats.multi_assumption_suppressed += 1;
                    continue;
                }
                let shown = |m: &Measurement, k: &Slot| {
                    m.basis
                        .clone()
                        .filter(|t| !t.is_empty())
                        .unwrap_or_else(|| {
                            if k.basis.is_empty() {
                                "(unstated)".into()
                            } else {
                                k.basis.clone()
                            }
                        })
                };
                let (x, y) = (shown(a.m, left), shown(b.m, right));
                let (pa, pb) = (
                    index.quotient.basis_printed(a.m),
                    index.quotient.basis_printed(b.m),
                );
                out.push(Candidate {
                    a: a.m.id.clone(),
                    b: b.m.id.clone(),
                    assumption_cost: 1,
                    assumptions: [basis_premise(&x, &y, pa, pb)],
                    basis: [x, y],
                    unprinted: !pa || !pb,
                });
            }
        }
    }
    out
}

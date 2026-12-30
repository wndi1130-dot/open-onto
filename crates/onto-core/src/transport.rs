//! Single-edge unit transport. A comparable basis nominates a candidate only.
//! Its support must be independently identified by the quoted partition.
use crate::{
    facet,
    model::{MeasurementId, QuantityKind, Stance, State, StatementId},
    quantity::{Index, Slot},
    rat::{BoxQ, Checked, Rat, Stop},
    units::dim_product,
};
use std::collections::BTreeSet;

pub(crate) fn refinement(
    s: &State,
    index: &Index<'_>,
    src: &Slot,
    dst: &Slot,
    cited: bool,
) -> Checked<Option<String>> {
    if src.period.is_empty()
        || src.period != dst.period
        || src.arm != dst.arm
        || src.cohort != dst.cohort
        || src.net_of != dst.net_of
        || src.per != dst.per
        || (src.kind != dst.kind
            && !(src.kind == "flow"
                && dst.kind == "stock"
                && index.slots.get(dst).is_some_and(|rs| {
                    rs.iter().all(|r| {
                        crate::balance::extensive(index.quotient.effective_unit(r.m))
                            && (matches!(r.role, crate::role::Role::Aggregate(_))
                                || crate::balance::aggregate(&r.m.metric))
                    })
                })))
    {
        return Err(Stop::Unlicensed);
    }
    if src.basis == dst.basis {
        return Ok(None);
    }
    let a: BTreeSet<_> = src.basis.split_whitespace().collect();
    let b: BTreeSet<_> = dst.basis.split_whitespace().collect();
    if !cited
        || a.len() <= b.len()
        || !b.is_subset(&a)
        || facet::reality(&src.basis) != facet::reality(&dst.basis)
        || crate::induced::stage_veto(s, index, src, &dst.basis)
        || crate::induced::stage_veto(s, index, dst, &src.basis)
    {
        return Err(Stop::Unlicensed);
    }
    Ok(Some(format!(
        "basis '{}' read as refinement of '{}' on the cited support",
        src.basis, dst.basis
    )))
}

pub(crate) struct Rate {
    pub fine: BoxQ,
    pub coarse: BoxQ,
    /// Un-inverted verbatim/stated rate interval so `reported_levels()` can divide
    /// by the exact stated midpoint instead of taking the midpoint of `[1/u, 1/l]`.
    pub raw_fine: BoxQ,
    pub measurement: Option<MeasurementId>,
    pub statement: StatementId,
    pub inverse: bool,
}

fn directed(rate: BoxQ, inverse: bool) -> Checked<BoxQ> {
    if !rate.valid() || rate.lo.n <= 0 {
        return Err(Stop::Unlicensed);
    }
    if inverse {
        BoxQ::point(Rat::ONE).div(rate)
    } else {
        Ok(rate)
    }
}

fn entity_root(raw: &str) -> String {
    let trimmed = raw.trim();
    let base = trimmed
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once('('))
        .filter(|(head, tag)| {
            let t = tag.trim();
            !head.trim().is_empty()
                && (2..=8).contains(&t.len())
                && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        .map_or(trimmed, |(head, _)| head.trim());
    crate::horizon::normalized(base)
}

fn same_owner_root(s: &State, a: &crate::model::EntityId, b: &crate::model::EntityId) -> bool {
    if a == b {
        return true;
    }
    let ra = entity_root(crate::causal::name(s, a));
    let rb = entity_root(crate::causal::name(s, b));
    ra.len() >= 3 && ra == rb
}

/// Rates must be printed ratios, in this window and guard, attached to one
/// of the two participating entities. Only an equation licenses inversion.
pub(crate) fn rate(s: &State, index: &Index<'_>, src: &Slot, dst: &Slot) -> Checked<Rate> {
    let endpoint_sources: BTreeSet<_> = [src, dst]
        .into_iter()
        .filter_map(|slot| index.slots.get(slot))
        .flatten()
        .filter_map(|reading| s.statements.get(&reading.m.statement))
        .filter_map(crate::quantity::only_source)
        .collect();
    let mut chosen: Option<Rate> = None;
    for (k, rs) in &index.slots {
        let direct_entity = same_owner_root(s, &k.entity, &src.entity)
            || same_owner_root(s, &k.entity, &dst.entity)
            || s.links.values().any(|link| {
                link.family == crate::model::LinkFamily::PartOf
                    && same_owner_root(s, index.quotient.entity(&link.src), &k.entity)
                    && same_owner_root(s, index.quotient.entity(&link.dst), &dst.entity)
            });
        let basis_ok = matches!(k.basis.as_str(), "" | "official" | "official treasury")
            || k.basis == src.basis
            || k.basis == dst.basis
            || (!dst.basis.is_empty()
                && k.basis
                    .strip_prefix(dst.basis.as_str())
                    .is_some_and(|t| t.starts_with(' ')))
            || (!src.basis.is_empty()
                && k.basis
                    .strip_prefix(src.basis.as_str())
                    .is_some_and(|t| t.starts_with(' ')));
        if k.period != src.period
            || k.period.is_empty()
            || k.arm != src.arm
            || k.cohort != src.cohort
            || !k.net_of.is_empty()
            || k.record.is_some()
            || !basis_ok
            || facet::reality(&k.basis) != facet::reality(&src.basis)
        {
            continue;
        }
        let inverse = if dim_product(&k.dim, &src.dim).as_ref() == Some(&dst.dim) {
            false
        } else if dim_product(&k.dim, &dst.dim).as_ref() == Some(&src.dim) {
            true
        } else {
            continue;
        };
        for r in rs {
            let unit = index.quotient.effective_unit(r.m);
            if !unit.contains('/') {
                continue;
            }
            let st = s.statements.get(&r.m.statement).ok_or(Stop::Missing)?;
            let dst_root = entity_root(crate::causal::name(s, &dst.entity));
            let mentions_dst = dst_root.len() >= 3 && {
                let needle = format!(" {dst_root} ");
                format!(" {} ", crate::horizon::normalized(&st.text)).contains(&needle)
                    || st.evidence.iter().any(|e| {
                        e.stance == Stance::Supports
                            && format!(" {} ", crate::horizon::normalized(&e.quote))
                                .contains(&needle)
                    })
            };
            if !direct_entity
                && !mentions_dst
                && crate::quantity::only_source(st).is_none_or(|id| !endpoint_sources.contains(id))
            {
                continue;
            }
            let mut quoted = false;
            let mut reversible = false;
            for e in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
                for clause in e.quote.split([';', '\n']) {
                    if !clause.contains(&r.m.raw) || !clause.contains(unit) {
                        continue;
                    }
                    quoted = true;
                    reversible |= clause.split_once('=').is_some_and(|(left, right)| {
                        !left.ends_with(['>', '<', '!'])
                            && !right.starts_with('>')
                            && !right.contains('=')
                            && right.trim_start().starts_with(&r.m.raw)
                    });
                }
            }
            if !quoted
                || (!reversible && (inverse || !matches!(r.m.kind, QuantityKind::Intensive { .. })))
            {
                continue;
            }
            let raw_fine = r.exact.ok_or(Stop::Missing)?;
            let candidate = Rate {
                fine: directed(raw_fine, inverse)?,
                coarse: directed(r.coarse.ok_or(Stop::Missing)?, inverse)?,
                raw_fine,
                measurement: Some(r.m.id.clone()),
                statement: r.m.statement.clone(),
                inverse,
            };
            if let Some(prior) = &chosen {
                if prior.fine != candidate.fine || prior.coarse != candidate.coarse {
                    return Err(Stop::Ambiguous);
                }
            } else {
                chosen = Some(candidate);
            }
        }
    }
    if chosen.is_none() {
        chosen = verbatim_currency_rate(s, index, src, dst, &endpoint_sources)?;
    }
    chosen.ok_or(Stop::Missing)
}

/// Fallback when a stated currency conversion rate appears verbatim on an endpoint
/// statement or qualifier (`1.12 EUR/USD`) rather than as a standalone `M|` record.
fn verbatim_currency_rate(
    s: &State,
    index: &Index<'_>,
    src: &Slot,
    dst: &Slot,
    endpoint_sources: &BTreeSet<&crate::model::SourceId>,
) -> Checked<Option<Rate>> {
    let slot_unit = |slot: &Slot| -> Option<String> {
        let u = index
            .slots
            .get(slot)?
            .first()
            .map(|r| index.quotient.effective_unit(r.m))?;
        crate::units::currency_shape(u).then(|| u.to_ascii_uppercase())
    };
    let (Some(src_cur), Some(dst_cur)) = (slot_unit(src), slot_unit(dst)) else {
        return Ok(None);
    };
    if src_cur == dst_cur {
        return Ok(None);
    }
    let fwd = format!("{dst_cur}/{src_cur}");
    let rev = format!("{src_cur}/{dst_cur}");
    let mut chosen: Option<Rate> = None;

    for st in s.statements.values() {
        if crate::state::inactive(s, &st.id) {
            continue;
        }
        let Some(st_src) = crate::quantity::only_source(st) else {
            continue;
        };
        if !endpoint_sources.contains(st_src) {
            continue;
        }
        // H2: scan ONLY verbatim supporting evidence quotes (never ungrounded `st.text`
        // or qualifiers).
        let quotes: Vec<&str> = st
            .evidence
            .iter()
            .filter(|e| e.stance == Stance::Supports)
            .map(|e| e.quote.as_str())
            .collect();

        for text in &quotes {
            let tokens: Vec<&str> = text
                .split_whitespace()
                .map(|t| t.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '(' | ')' | ':')))
                .filter(|t| !t.is_empty())
                .collect();
            for idx in 0..tokens.len().saturating_sub(1) {
                let (num_tok, unit_tok) = (tokens[idx], tokens[idx + 1]);
                let unit_up = unit_tok.to_ascii_uppercase();
                let inverse = if unit_up == fwd {
                    false
                } else if unit_up == rev {
                    true
                } else {
                    continue;
                };
                if !num_tok.bytes().any(|b| b.is_ascii_digit())
                    || !num_tok
                        .bytes()
                        .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','))
                {
                    continue;
                }
                // Reject bare 4-digit calendar years (e.g. "In 2024 EUR/USD fluctuated")
                // and require either a decimal literal or an explicit rate cue immediately before.
                let is_bare_year = num_tok.len() == 4
                    && num_tok.bytes().all(|b| b.is_ascii_digit())
                    && num_tok
                        .parse::<u32>()
                        .is_ok_and(|y| (1900..=2100).contains(&y));
                let prev_cue = idx > 0
                    && matches!(
                        tokens[idx - 1].to_ascii_lowercase().as_str(),
                        "@" | "=" | "at" | "rate" | "rates" | "fx" | "converted" | "of"
                    );
                if is_bare_year || (!num_tok.contains('.') && !prev_cue) {
                    continue;
                }
                let adjacent = format!("{num_tok} {unit_tok}");
                if !crate::extract::contains_bounded_literal(text, &adjacent) {
                    continue;
                }
                let Ok(fine_raw) = BoxQ::literal(num_tok, "1", false) else {
                    continue;
                };
                let Ok(coarse_raw) = BoxQ::literal(num_tok, "1", true) else {
                    continue;
                };
                if fine_raw.lo.n <= 0 || coarse_raw.lo.n <= 0 {
                    continue;
                }
                let (Ok(fine), Ok(coarse)) =
                    (directed(fine_raw, inverse), directed(coarse_raw, inverse))
                else {
                    continue;
                };
                let candidate = Rate {
                    fine,
                    coarse,
                    raw_fine: fine_raw,
                    measurement: None,
                    statement: st.id.clone(),
                    inverse,
                };
                if let Some(prior) = &chosen {
                    if prior.fine != candidate.fine || prior.coarse != candidate.coarse {
                        return Err(Stop::Ambiguous);
                    }
                } else {
                    chosen = Some(candidate);
                }
            }
        }
    }
    Ok(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reciprocal_uses_the_same_box_and_rejects_zero() {
        let r = BoxQ::new(Rat::integer(2), Rat::integer(3)).unwrap();
        let inv = directed(r, true).unwrap();
        assert_eq!(inv.lo.mul(Rat::integer(3)).unwrap(), Rat::ONE);
        assert_eq!(inv.hi.mul(Rat::integer(2)).unwrap(), Rat::ONE);
        assert_eq!(directed(BoxQ::ZERO, false), Err(Stop::Unlicensed));
    }
}

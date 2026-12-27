//! Conservative table licenses. Only the contiguous details immediately
//! preceding an explicit summary are tested. A failed column cannot supply
//! the evidence licensing its own comparison.
use crate::{
    grounding,
    model::{CellValue, SourceId},
    quotient::name_key,
    rat::{BoxQ, Checked, Rat, Stop},
    units,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Identity {
    pub source: SourceId,
    pub start: usize,
    pub end: usize,
    pub result: String,
    pub parts: Vec<String>,
    pub independent_columns: Vec<usize>,
    pub candidates: usize,
    pub tables: usize,
    pub expected_chance: Rat,
}

struct Detail {
    start: usize,
    end: usize,
    name: String,
    cells: Vec<(BoxQ, units::Dim)>,
}
fn detail(cells: &[&str], start: usize, end: usize) -> Option<Detail> {
    let name = cells
        .first()?
        .trim()
        .trim_matches('*')
        .trim_end_matches(':');
    if name.is_empty() || !name.chars().any(char::is_alphabetic) {
        return None;
    }
    let values: Option<Vec<_>> = cells[1..]
        .iter()
        .map(|&raw| {
            let text = raw.trim_matches('*');
            let CellValue::Measure { unit, .. } = units::parse_measure(text).ok()? else {
                return None;
            };
            let unit = unit.as_deref().unwrap_or("1");
            Some((
                BoxQ::literal(text, unit, false).ok()?,
                units::parse_unit(unit).ok()?.dim,
            ))
        })
        .collect();
    Some(Detail {
        start,
        end,
        name: name.into(),
        cells: values?,
    })
}

fn summary(name: &str) -> bool {
    let n = name_key(name);
    let marker = |s: &str| matches!(s, "total" | "subtotal" | "sum" | "합계" | "소계" | "총계");
    n.split_whitespace().next().is_some_and(marker)
        || n.split_whitespace().last().is_some_and(marker)
}

fn column(rows: &[Detail], j: usize) -> Checked<Option<(Vec<BoxQ>, Rat)>> {
    let last = rows.last().ok_or(Stop::Invalid)?;
    let (total, dim) = &last.cells[j];
    let mut sum = BoxQ::ZERO;
    let mut v = Vec::new();
    let (mut min, mut max) = (total.mid()?, total.mid()?);
    for row in &rows[..rows.len() - 1] {
        let (value, d) = &row.cells[j];
        if d != dim {
            return Err(Stop::Invalid);
        }
        sum = sum.add(*value)?;
        let x = value.mid()?;
        min = min.min(x)?;
        max = max.max(x)?;
        v.push(*value);
    }
    if sum.meet(*total)?.is_none() {
        return Ok(None);
    }
    let range = max.sub(min)?;
    let width = sum.width()?.add(total.width()?)?;
    if range.n <= 0 || width.n <= 0 {
        return Ok(Some((v, Rat::ONE)));
    }
    Ok(Some((v, width.div(range)?.min(Rat::ONE)?)))
}

/// One disjoint pair of cross-products is enough to refute proportionality.
/// Overlapping rounding boxes cannot serve as evidence of independence.
fn independent(a: &[BoxQ], b: &[BoxQ]) -> Checked<bool> {
    let Some(p) = a
        .iter()
        .zip(b)
        .position(|(x, y)| x.sign() != 0 && y.sign() != 0)
    else {
        return Ok(false);
    };
    for (x, y) in a.iter().zip(b) {
        if x.mul(b[p])?.meet(y.mul(a[p])?)?.is_none() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn witness(
    rows: &[Detail],
    candidates: usize,
    tables: usize,
) -> Checked<Option<(Vec<usize>, Rat)>> {
    let mut distinct = Vec::<Vec<BoxQ>>::new();
    let mut chosen = Vec::new();
    let mut e = Rat::integer(candidates as i128);
    let threshold = Rat::new(
        1,
        1000_i128
            .checked_mul(tables as i128)
            .ok_or(Stop::Overflow)?,
    )?;
    let mut misses = 0;
    let mut accepted = false;
    for j in 0..rows[0].cells.len() {
        let Some((v, rho)) = column(rows, j)? else {
            misses += 1;
            if misses > 1 {
                return Ok(None);
            }
            continue;
        };
        // Keep checking the remaining columns after reaching the chance
        // threshold. The law must fit all columns except the one it accuses.
        if !accepted
            && rho != Rat::ONE
            && distinct
                .iter()
                .all(|other| independent(other, &v) == Ok(true))
        {
            chosen.push(j);
            distinct.push(v);
            e = e.mul(rho)?;
            if chosen.len() >= 2 && !e.cmp_checked(threshold)?.is_gt() {
                accepted = true;
            }
        }
    }
    Ok(accepted.then_some((chosen, e)))
}

pub fn discover(texts: &BTreeMap<SourceId, String>) -> Vec<Identity> {
    let mut tables = Vec::new();
    let mut count = 0usize;
    for (source, text) in texts {
        let mut offset = 0;
        let mut block = Vec::new();
        for line in text.split_inclusive('\n').chain([""]) {
            let trimmed = line.trim();
            if let Some(fields) = grounding::table_cells(trimmed) {
                // Year headers contain valid decimal integers. They identify
                // columns and must never become an extra summand.
                let dated_header = block.iter().all(Option::is_none)
                    && fields[1..].iter().all(|v| {
                        crate::period::parse_stated(v)
                            .is_some_and(|p| p.rest.is_empty() && p.period.is_calendar())
                    });
                block.push(if dated_header {
                    None
                } else {
                    detail(&fields, offset, offset + line.len())
                });
            } else if !block.is_empty()
                && (trimmed.is_empty()
                    || !trimmed
                        .chars()
                        .all(|c| matches!(c, '-' | '|' | ':' | ' ' | '=' | '+' | '\t')))
            {
                if block.len() >= 3 {
                    count += 1;
                    tables.push((source, std::mem::take(&mut block)));
                }
                block.clear();
            }
            offset += line.len();
        }
    }
    let mut out = Vec::new();
    for (source, block) in tables {
        let candidates = block.iter().flatten().filter(|r| summary(&r.name)).count();
        if candidates == 0 {
            continue;
        }
        let mut rows = Vec::<Detail>::new();
        for r in block {
            let Some(row) = r else {
                rows.clear();
                continue;
            };
            if rows
                .last()
                .is_some_and(|last| last.cells.len() != row.cells.len())
            {
                rows.clear();
            }
            let total = summary(&row.name);
            rows.push(row);
            if !total {
                continue;
            }
            if rows.len() >= 3
                && rows[0].cells.len() >= 2
                && rows
                    .iter()
                    .map(|r| name_key(&r.name))
                    .collect::<BTreeSet<_>>()
                    .len()
                    == rows.len()
                && let Ok(Some((independent_columns, expected_chance))) =
                    witness(&rows, candidates, count)
            {
                let parts = rows[..rows.len() - 1]
                    .iter()
                    .map(|r| r.name.clone())
                    .collect();
                out.push(Identity {
                    source: source.clone(),
                    start: rows[0].start,
                    end: rows[rows.len() - 1].end,
                    result: rows[rows.len() - 1].name.clone(),
                    parts,
                    independent_columns,
                    candidates,
                    tables: count,
                    expected_chance,
                });
            }
            rows.clear();
        }
    }
    out
}

//! A read-only summary of exact repairs. The page can omit detail, but its
//! structured audit trail always retains every component and decision class.
use crate::{
    conservation::Analysis,
    frontier::MAX_TOKENS,
    gates::{self, Gate, GatesReport, RadarCounters},
    model::*,
    quotient::name_key,
    rat::{BoxQ, Rat, unit_scale},
    text, units,
    view::estimated_tokens,
    worlds::{self, Sign3, Suspect, Threshold, World, Worlds},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub struct VantageRequest<'a> {
    /// Focus controls presentation order only. It never removes evidence.
    pub query: Option<&'a str>,
    pub scope: Option<&'a InquiryId>,
    pub thresholds: &'a [Threshold],
    pub complement: Option<&'a str>,
    pub budget_tokens: usize,
}

impl Default for VantageRequest<'_> {
    fn default() -> Self {
        Self {
            query: None,
            scope: None,
            thresholds: &[],
            complement: None,
            budget_tokens: MAX_TOKENS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Attribution {
    pub slot: String,
    /// Display midpoint in the slot's printed unit. Decisions use the bounds.
    pub value: String,
    pub bounds: BoxQ,
    pub documents: usize,
    pub origins: usize,
    pub statements: Vec<StatementId>,
    pub derived: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Section {
    pub heading: &'static str,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VantageReport {
    pub near: crate::near::NearSummary,
    pub expect: crate::expect::ExpectSummary,
    pub worlds: Vec<Worlds>,
    pub gates: Vec<Gate>,
    pub radar: RadarCounters,
    pub who_says_it: Vec<Attribution>,
    pub sections: Vec<Section>,
    pub tokens_used: usize,
    pub omitted_as_covered: usize,
    pub omitted_for_budget: usize,
    pub silent: bool,
}

impl VantageReport {
    pub fn markdown(&self) -> String {
        render(self)
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn note(n: usize) -> String {
    format!("... {n} item{} omitted.\n", plural(n))
}

pub fn render(report: &VantageReport) -> String {
    if report.silent {
        return String::new();
    }
    let mut out = String::new();
    for section in &report.sections {
        let _ = writeln!(out, "{}", section.heading);
        for line in &section.lines {
            let _ = writeln!(out, "- {line}");
        }
    }
    if report.omitted_for_budget > 0 {
        out.push_str(&note(report.omitted_for_budget));
    }
    out
}

const DECISION: usize = 0;
const NEXT: usize = 1;
const WHO: usize = 2;
const GATES: usize = 3;
const RADAR: usize = 4;
const HEADINGS: [&str; 5] = [
    "DECISION",
    "CHECK NEXT",
    "WHO SAYS IT",
    "OPEN GATES",
    "NOT CHECKED",
];

// Prefer a short terminating decimal, but never round a proof endpoint.
fn number(q: Rat) -> String {
    if q.d == 1 {
        return q.to_string();
    }
    let (n, d) = (q.n.unsigned_abs(), q.d as u128);
    let mut out = format!("{}{}.", if q.n < 0 { "-" } else { "" }, n / d);
    let mut rest = n % d;
    for _ in 0..12 {
        let Some(digits) = rest.checked_mul(10) else {
            break;
        };
        out.push(char::from(b'0' + (digits / d) as u8));
        rest = digits % d;
        if rest == 0 {
            return out;
        }
    }
    q.to_string()
}

fn amount(x: BoxQ) -> String {
    x.mid().map_or_else(|_| x.to_string(), number)
}

// Equivalent unit conversions are already stated by the other witness.
// Never promote a converted spelling into a new derived alternative.
fn reading_key(slot: &str, bounds: BoxQ) -> (&str, Option<units::Dim>, String) {
    if let Some((label, unit)) = slot.rsplit_once(" [")
        && let Some(unit) = unit.strip_suffix(']')
        && let Ok(parsed) = units::parse_unit(unit)
        && let Ok(value) = bounds.mid().and_then(|v| v.mul(unit_scale(unit)?))
    {
        return (label, Some(parsed.dim), value.to_string());
    }
    (slot, None, amount(bounds))
}

fn compact(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn excerpt(s: &str, cap: usize) -> String {
    let s = compact(s);
    if let Some((i, _)) = s.char_indices().nth(cap) {
        format!("{}…", s[..i].trim_end())
    } else {
        s
    }
}

fn subject(slot: &str) -> &str {
    slot.split_once(" (").map_or(slot, |(s, _)| s)
}

struct Draft {
    raw: String,
    words: String,
}

impl Draft {
    fn new(value: Option<&str>) -> Self {
        let raw = text::normalize(value.unwrap_or_default());
        let words = if raw.is_empty() {
            String::new()
        } else {
            format!(" {} ", name_key(&raw))
        };
        Self { raw, words }
    }

    fn mentions(&self, phrase: &str) -> bool {
        if self.raw.is_empty() || phrase.is_empty() {
            return false;
        }
        let key = name_key(phrase);
        !key.is_empty() && self.words.contains(&format!(" {key} "))
    }

    fn cites(&self, id: &StatementId) -> bool {
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
        !id.as_str().is_empty()
            && self.raw.match_indices(id.as_str()).any(|(i, s)| {
                !self.raw[..i].ends_with(word) && !self.raw[i + s.len()..].starts_with(word)
            })
    }

    // An ID suffix, -345, 3450 and 345.1 are not a citation of 345.
    fn value(&self, value: &str) -> bool {
        if self.raw.is_empty() || value.is_empty() {
            return false;
        }
        self.raw.match_indices(value).any(|(i, v)| {
            let before = &self.raw[..i];
            let after = &self.raw[i + v.len()..];
            let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '/' | '-' | '−' | '+');
            let digit = |c: char| c.is_ascii_digit();
            !before.ends_with(word)
                && !after.starts_with(word)
                && !before
                    .strip_suffix(['.', ','])
                    .is_some_and(|p| p.ends_with(digit))
                && !after
                    .strip_prefix(['.', ','])
                    .is_some_and(|p| p.starts_with(digit))
        })
    }
}

struct Item {
    section: usize,
    line: String,
    priority: u8,
    focus: bool,
}

struct Page {
    draft: Draft,
    query: String,
    items: Vec<Item>,
    covered: usize,
}

impl Page {
    fn new(req: VantageRequest<'_>) -> Self {
        Self {
            draft: Draft::new(req.complement),
            query: name_key(req.query.unwrap_or_default()),
            items: Vec::new(),
            covered: 0,
        }
    }

    fn add(&mut self, section: usize, priority: u8, line: String, covered: bool) {
        let line = compact(&line);
        if covered || self.draft.raw.contains(&line) {
            self.covered += 1;
            return;
        }
        if section == NEXT
            && self
                .items
                .iter()
                .any(|i| i.section == NEXT && i.line == line)
        {
            return;
        }
        let focus = !self.query.is_empty() && name_key(&line).contains(&self.query);
        self.items.push(Item {
            section,
            line,
            priority,
            focus,
        });
    }

    fn finish(self, report: &mut VantageReport, budget: usize) {
        // Keep complete lines, never half a quote, interval or decision.
        // Choose in priority order, then put the selected lines back into
        // stable section order. Counting each newline makes the cap apply
        // to the same bytes the CLI actually writes.
        report.omitted_as_covered = self.covered;
        let cap = budget.min(MAX_TOKENS);
        let mut order: Vec<_> = (0..self.items.len()).collect();
        order.sort_by_key(|&i| (self.items[i].priority, !self.items[i].focus));
        let mut selected = Vec::new();
        let mut counts = [0usize; 5];
        let mut used = 0;
        for i in order {
            let item = &self.items[i];
            let section = item.section;
            let header = if counts[section] == 0 {
                estimated_tokens(&format!("{}\n", HEADINGS[section]))
            } else {
                0
            };
            let cost = header + estimated_tokens(&format!("- {}\n", item.line));
            if used + cost <= cap {
                selected.push((i, cost));
                counts[section] += 1;
                used += cost;
            }
        }
        let mut omitted = self.items.len() - selected.len();
        while omitted > 0 && used + estimated_tokens(&note(omitted)) > cap {
            let Some((_, cost)) = selected.pop() else {
                break;
            };
            used -= cost;
            omitted += 1;
        }
        report.omitted_for_budget = omitted;
        selected.sort_unstable_by_key(|&(i, _)| (self.items[i].section, i));
        for (i, _) in selected {
            let item = &self.items[i];
            let heading = HEADINGS[item.section];
            if report.sections.last().is_none_or(|s| s.heading != heading) {
                report.sections.push(Section {
                    heading,
                    lines: Vec::new(),
                });
            }
            if let Some(section) = report.sections.last_mut() {
                section.lines.push(item.line.clone());
            }
        }
        report.silent =
            report.sections.is_empty() && (omitted == 0 || estimated_tokens(&note(omitted)) > cap);
        report.tokens_used = estimated_tokens(&render(report));
        // L5: Enforce the token ceiling in release builds as well as debug builds.
        while report.tokens_used > cap && !report.sections.is_empty() {
            if let Some(sec) = report.sections.last_mut() {
                if sec.lines.pop().is_some() {
                    report.omitted_for_budget += 1;
                }
                if sec.lines.is_empty() {
                    report.sections.pop();
                }
            }
            report.silent = report.sections.is_empty()
                && (report.omitted_for_budget == 0
                    || estimated_tokens(&note(report.omitted_for_budget)) > cap);
            report.tokens_used = estimated_tokens(&render(report));
        }
        debug_assert!(report.tokens_used <= cap);
    }
}

fn signs(decision: &[Sign3]) -> String {
    if decision.is_empty() {
        return "No threshold".into();
    }
    decision
        .iter()
        .map(|d| match d {
            Sign3::Fails => "Fails",
            Sign3::Holds => "Holds",
            Sign3::Uncertain => "Uncertain",
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn removed(w: &Worlds, repair: &World) -> String {
    w.suspects
        .iter()
        .enumerate()
        .take(32)
        .filter(|(i, _)| repair.removed & (1u32 << i) != 0)
        .map(|(i, s)| match s {
            Suspect::Value { slot, value, .. } => {
                let mut line = format!("{slot} {}", amount(*value));
                if let Some(v) = w.prediction(repair, i) {
                    let _ = write!(line, " -> {}", amount(v));
                }
                line
            }
            Suspect::Law { title, .. } => format!("relation {title}"),
            Suspect::Premise(p) => format!("premise {p}"),
        })
        .collect::<Vec<_>>()
        .join(" and ")
}

fn decisions(page: &mut Page, n: usize, w: &Worlds, check: Option<usize>) {
    let labels = if w.thresholds.is_empty() {
        w.suspects
            .iter()
            .find_map(|s| match s {
                Suspect::Value { slot, .. } => Some(subject(slot).to_owned()),
                _ => None,
            })
            .unwrap_or_else(|| "Conflict".into())
    } else {
        w.thresholds.join(" / ")
    };
    let prefix = if w.complete { "" } else { "at least " };
    let mut headline = format!(
        "[{n}] {labels}. {prefix}{} world{}, {} viable.",
        w.worlds.len(),
        plural(w.worlds.len()),
        w.viable()
    );
    if !w.complete {
        headline.push_str(" Enumeration stopped.");
    } else if w.classes.len() == 1
        && !w.thresholds.is_empty()
        && !w.classes[0].decision.contains(&Sign3::Uncertain)
    {
        headline.push_str(" The decision does not depend on this conflict.");
    }
    let draft = &page.draft;
    let covered = w.complete
        && !draft.raw.is_empty()
        && draft.mentions(&labels)
        && w.suspects.iter().all(|s| match s {
            Suspect::Value {
                value, statements, ..
            } => draft.value(&amount(*value)) || statements.iter().any(|id| draft.cites(id)),
            _ => true,
        })
        && w.worlds
            .iter()
            .flat_map(|r| &r.implied)
            .all(|(_, v)| draft.value(&amount(*v)))
        && w.classes
            .iter()
            .all(|c| c.decision.is_empty() || draft.mentions(&signs(&c.decision)));
    page.add(DECISION, 0, headline, covered);
    for class in &w.classes {
        let ids = class
            .members
            .iter()
            .map(|i| format!("{n}.{}", i + 1))
            .collect::<Vec<_>>()
            .join(",");
        let mut line = format!("{} [w:{ids}]", signs(&class.decision));
        if let Some(i) = check
            && let Suspect::Value { slot, .. } = &w.suspects[i]
        {
            let values: BTreeSet<_> = class
                .members
                .iter()
                .filter_map(|&j| w.prediction(&w.worlds[j], i).map(amount))
                .collect();
            if !values.is_empty() {
                let _ = write!(
                    line,
                    " — {slot} {}",
                    values.into_iter().collect::<Vec<_>>().join(" or ")
                );
            }
        }
        page.add(DECISION, 0, line, covered);
    }
    for (i, repair) in w.worlds.iter().enumerate() {
        let tag = format!("[w:{n}.{}]", i + 1);
        let change = removed(w, repair);
        let (priority, line) = if let Some(reason) = &repair.excluded_by {
            (1, format!("{tag} Excluded — {change}. {reason}."))
        } else {
            (3, format!("{tag} Drop {change}."))
        };
        page.add(DECISION, priority, line, covered);
    }
}

/// One line for each distinct next check, keyed by the first component that asks for it. Advice
/// that repeats names every component it is for; a missing threshold is one remark for the page.
fn next_checks(worlds: &[Worlds], supplied: bool) -> Vec<(usize, String, String)> {
    let mut merged = Vec::<(Vec<usize>, &str)>::new();
    for (i, w) in worlds.iter().enumerate() {
        let text = w.next_check.as_str();
        match merged.iter_mut().find(|(_, t)| *t == text) {
            Some((components, _)) => components.push(i),
            None => merged.push((vec![i], text)),
        }
    }
    merged
        .into_iter()
        .map(|(components, text)| {
            let n = components.len();
            let line = if text != worlds::NO_THRESHOLD {
                let ids: Vec<_> = components.iter().map(|i| (i + 1).to_string()).collect();
                format!("[{}] {text}", ids.join(","))
            } else if supplied {
                format!("No supplied threshold applies to {n} open component{}.", plural(n))
            } else {
                format!(
                    "No decision threshold was supplied; pass --threshold \"metric >= number [unit]\" to test decision sensitivity across {n} open component{}.",
                    plural(n)
                )
            };
            (components[0], line, text.to_owned())
        })
        .collect()
}

fn provenance(
    s: &State,
    a: &Analysis<'_>,
    world_sets: &[Worlds],
    checks: &[Option<usize>],
    page: &mut Page,
) -> Vec<Attribution> {
    let mut index = BTreeMap::new();
    for slot in &a.slot_pressure {
        for group in &slot.values {
            // The suspect and the value partition carry the same sorted
            // statement set. One representative is enough for a lookup.
            if let Some(id) = group.statements.first() {
                index.insert((slot.slot.as_str(), id), gates::origin_roots(group));
            }
        }
    }
    let mut out = Vec::new();
    for (w, &check) in world_sets.iter().zip(checks) {
        let mut printed = BTreeSet::new();
        let mut readings = Vec::new();
        for (i, suspect) in w.suspects.iter().enumerate() {
            let Suspect::Value {
                slot,
                value,
                statements,
            } = suspect
            else {
                continue;
            };
            let label = slot
                .rsplit_once(" [")
                .map_or(slot.as_str(), |(name, _)| name);
            let (documents, origins) = statements
                .first()
                .and_then(|id| index.get(&(label, id)))
                .copied()
                .unwrap_or_else(|| {
                    let docs: BTreeSet<_> = statements
                        .iter()
                        .filter_map(|id| s.statements.get(id))
                        .flat_map(|st| &st.evidence)
                        .filter(|e| e.stance == Stance::Supports)
                        .map(|e| &e.source)
                        .collect();
                    (docs.len(), usize::from(!docs.is_empty()))
                });
            let reading = amount(*value);
            printed.insert(reading_key(slot, *value));
            readings.push((
                i,
                Attribution {
                    slot: slot.clone(),
                    value: reading,
                    bounds: *value,
                    documents,
                    origins,
                    statements: statements.clone(),
                    derived: false,
                },
            ));
        }
        for repair in w.worlds.iter().filter(|world| world.excluded_by.is_none()) {
            for &(i, bounds) in &repair.implied {
                let Suspect::Value { slot, .. } = &w.suspects[i] else {
                    continue;
                };
                let value = amount(bounds);
                if printed.insert(reading_key(slot, bounds)) {
                    readings.push((
                        i,
                        Attribution {
                            slot: slot.clone(),
                            value,
                            bounds,
                            documents: 0,
                            origins: 0,
                            statements: Vec::new(),
                            derived: true,
                        },
                    ));
                }
            }
        }
        readings.sort_by_key(|(i, _)| (Some(*i) != check, *i));
        for (i, r) in readings {
            let citation = r
                .statements
                .first()
                .map(|id| format!(" [{id}]"))
                .unwrap_or_default();
            let detail = if r.derived {
                format!(
                    "derived, not stated by anyone (range {} to {})",
                    number(r.bounds.lo),
                    number(r.bounds.hi)
                )
            } else {
                format!(
                    "{} document{}, {} origin{}{citation}",
                    r.documents,
                    plural(r.documents),
                    r.origins,
                    plural(r.origins)
                )
            };
            let covered = r.statements.iter().any(|id| page.draft.cites(id))
                || (page.draft.value(&r.value)
                    && (page.draft.mentions(subject(&r.slot))
                        || r.slot
                            .rsplit_once(" [")
                            .is_some_and(|(_, u)| page.draft.mentions(u.trim_end_matches(']')))));
            page.add(
                WHO,
                if Some(i) == check { 1 } else { 4 },
                format!("{} = {} — {detail}", r.slot, r.value),
                covered,
            );
            out.push(r);
        }
    }
    out
}

fn gate_lines(s: &State, scope: Option<&InquiryId>, page: &mut Page, gates: &[Gate]) {
    let targets = gates::condition_targets(s, scope);
    for gate in gates {
        match gate {
            Gate::Open { condition, quote }
            | Gate::Addressed {
                condition, quote, ..
            } => {
                let cited = page.draft.cites(condition)
                    || page.draft.mentions(quote)
                    || targets.get(condition).is_some_and(|entities| {
                        entities
                            .iter()
                            .all(|id| page.draft.mentions(s.display_entity_name(id)))
                    });
                let source = format!("“{}” [{condition}]", excerpt(quote, 180));
                if let Gate::Addressed { by, .. } = gate {
                    for (id, reply) in by {
                        let covered = cited && (page.draft.cites(id) || page.draft.mentions(reply));
                        page.add(
                            GATES,
                            2,
                            format!("Addressed — {source} / “{}” [{id}]", excerpt(reply, 180)),
                            covered,
                        );
                    }
                } else {
                    let missing = if targets.get(condition).is_some_and(|t| t.len() > 1) {
                        "At least one condition here has no other mention in scope."
                    } else {
                        "No other statement in scope mentions the condition."
                    };
                    page.add(GATES, 1, format!("Open — {source}. {missing}"), cited);
                }
            }
            Gate::OutOfScope {
                law,
                mismatches,
                witness,
            } => {
                let reasons = mismatches
                    .iter()
                    .map(|m| format!("{m:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                page.add(
                    GATES,
                    1,
                    format!("Out of scope — {law} ({reasons}) {witness}"),
                    page.draft.mentions(law) && page.draft.mentions(witness),
                );
            }
        }
    }
}

fn radar_lines(s: &State, page: &mut Page, r: &RadarCounters) {
    let mut line = |item: String| page.add(RADAR, 5, item, false);
    let c = &r.sentence_census;
    if c.uncovered > 0 {
        let sample = c
            .uncovered_samples
            .first()
            .map(|(id, q)| format!(" [{id}] “{}”", excerpt(q, 80)))
            .unwrap_or_default();
        line(format!(
            "Sentences without a record — {} of {}.{sample}",
            c.uncovered, c.total
        ));
    }
    for (n, issue) in [
        (r.unknown_width, "Proofs stopped by a width or check limit"),
        (r.laws_missing_one_leg, "Laws missing one leg"),
        (r.unpriced_transfers, "Transfers without a named assumption"),
        (r.slots_lost_to_agreement, "Slots lost to agreement"),
    ] {
        if n > 0 {
            line(format!("{issue} — {n}."));
        }
    }
    for missing in &r.stopped_reporting {
        line(format!(
            "{} stopped reporting {} after {}. Other reports continue in {}.",
            s.display_entity_name(&missing.entity),
            missing.metric,
            missing.last_reported,
            missing.latest_period
        ));
    }
    for change in &r.regime_breaks {
        line(format!(
            "Possible regime break in {} {} [{}] from {} ({:?}).",
            s.display_entity_name(&change.entity),
            change.metric,
            change.unit,
            change.period,
            change.kind
        ));
    }
    if r.flood > 1 {
        line(format!(
            "Copy flood — {} documents share one origin on a disputed value.",
            r.flood
        ));
    }
    let stats = &r.singleton_metrics;
    if stats.singletons > 0 {
        line(format!(
            "Metrics reported only once — {} of {}.",
            stats.singletons, stats.total_metrics
        ));
    }
}

fn assemble(
    s: &State,
    a: &Analysis<'_>,
    req: VantageRequest<'_>,
    worlds: Vec<Worlds>,
    report: GatesReport,
    near: crate::near::NearSummary,
    expect: &crate::expect::ExpectReport,
) -> VantageReport {
    let mut page = Page::new(req);
    let checks: Vec<_> = worlds
        .iter()
        .map(|w| w.minimax_reading().map(|(i, _)| i))
        .collect();
    let next = next_checks(&worlds, !req.thresholds.is_empty());
    for (i, w) in worlds.iter().enumerate() {
        decisions(&mut page, i + 1, w, checks[i]);
        for (_, line, text) in next.iter().filter(|(first, ..)| *first == i) {
            let covered = page.draft.raw.contains(text);
            page.add(NEXT, 0, line.clone(), covered);
        }
    }
    let who_says_it = provenance(s, a, &worlds, &checks, &mut page);
    gate_lines(s, req.scope, &mut page, &report.gates);
    radar_lines(s, &mut page, &report.radar);
    if let Some(target) = &near.top_target {
        page.add(
            NEXT,
            5,
            format!(
                "{} ({} unchecked laws.)",
                target.prompt_hint, target.laws_unlocked
            ),
            false,
        );
    }
    for e in &expect.structural_silences {
        if matches!(
            e.outcome,
            crate::expect::Outcome::Denied | crate::expect::Outcome::NotExtracted
        ) {
            page.add(RADAR, 6, format!("{} — {}", e.about, e.detail), false);
        }
    }
    for c in &expect.commitments {
        if c.expectation.outcome == crate::expect::Outcome::Broken {
            page.add(
                DECISION,
                3,
                format!("{} — {}", c.expectation.about, c.expectation.detail),
                false,
            );
        }
    }
    let mut result = VantageReport {
        near,
        expect: expect.summary(),
        worlds,
        gates: report.gates,
        radar: report.radar,
        who_says_it,
        sections: Vec::new(),
        tokens_used: 0,
        omitted_as_covered: 0,
        omitted_for_budget: 0,
        silent: false,
    };
    page.finish(&mut result, req.budget_tokens);
    result
}

/// Build one analysis, shared by repairs, provenance, gates and counters.
pub fn compute(
    s: &State,
    texts: &BTreeMap<SourceId, String>,
    req: VantageRequest<'_>,
) -> Result<VantageReport, String> {
    let a = gates::analysis(s, req.scope, texts)?;
    let worlds = worlds::from_analysis(s, &a, req.thresholds)?;
    let (report, precedents) = gates::with_precedents(s, req.scope, &a, texts);
    let near = crate::near::from_analysis(s, req.scope, &a, req.thresholds);
    let expect = crate::expect::from_analysis(s, &a, &worlds, &near, precedents)?;
    Ok(assemble(
        s,
        &a,
        req,
        worlds,
        report,
        near.summary(),
        &expect,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{extract, horizon, state, store::sha256_hex};
    use std::time::{Duration, Instant};

    #[test]
    fn h8_warm_page_on_one_hundred_documents() {
        let mut s = State::default();
        let mut texts = BTreeMap::new();
        for i in 0..100 {
            let id = format!("report{i}");
            let raw = if i == 0 { 71 } else { 133 };
            let line = format!(
                "In 2025 Alpha reported mass of {raw} kg for the current reference batch of steel in edition {i}."
            );
            let mut body = format!("{line}\nNotes pending.");
            let mut reply = format!(
                "C|1|asserted|unknown|{line}\nM|Alpha|mass|stock|2025|{raw} kg|none|none|none|mass"
            );
            if i == 0 {
                body.push_str("\nTransfer requires regulator consent.");
                reply.push_str("\nC|3|asserted|unknown|Transfer requires regulator consent.\nH|all|transfer|sale|if regulator consent");
            }
            let hash = sha256_hex(body.as_bytes());
            let src = Source {
                id: SourceId(id.clone()),
                origin: Origin::File,
                uri: format!("file:///{id}"),
                title: id.clone(),
                published: None,
                retrieved_at: Ts(1),
                raw_sha256: hash.clone(),
                text_sha256: hash,
                extractor: "fixture".into(),
                supersedes: None,
            };
            let (facts, bad) =
                extract::parse_lines(&reply, &text::sentences(&body), &src, &body, &id);
            assert!(bad.is_empty(), "{bad:?}");
            texts.insert(src.id.clone(), body);
            let mut events = vec![Event::Source(src)];
            events.extend(facts);
            state::apply(
                &mut s,
                &Batch {
                    v: LEDGER_VERSION,
                    id: BatchId(id),
                    at: Ts(1),
                    actor: Actor::Human,
                    events,
                },
            )
            .unwrap();
        }
        let thresholds = [Threshold::parse("mass >= 100 kg").unwrap()];
        let req = VantageRequest {
            thresholds: &thresholds,
            query: Some("Alpha"),
            ..Default::default()
        };
        let expected = compute(&s, &texts, req).unwrap();
        assert!(matches!(expected.worlds.as_slice(), [w] if w.complete && w.classes.len()==2));
        assert_eq!(expected.radar.flood, 99);
        assert_eq!(expected.radar.sentence_census.uncovered, 100);
        assert_eq!(expected.gates.len(), 1);
        let a = Analysis::new(&s, None, &texts).unwrap();
        // The normal suite exercises the same path. Measure the latency gate
        // in isolation so parallel workspace tests do not set the p95.
        let strict = std::env::var_os("ONTO_VANTAGE_BENCH").is_some();
        let rounds: usize = if strict { 40 } else { 1 };
        let mut samples: [Vec<Duration>; 5] = Default::default();
        for _ in 0..rounds {
            let start = Instant::now();
            let groups = horizon::group_values(&s, &a.index);
            samples[0].push(start.elapsed());
            assert_eq!(groups, a.slot_pressure);
            let start = Instant::now();
            let (gates, precedents) = gates::with_precedents(&s, None, &a, &texts);
            samples[1].push(start.elapsed());
            let start = Instant::now();
            let worlds = worlds::from_analysis(&s, &a, &thresholds).unwrap();
            samples[2].push(start.elapsed());
            let start = Instant::now();
            let near = crate::near::from_analysis(&s, None, &a, &thresholds);
            let expect = crate::expect::from_analysis(&s, &a, &worlds, &near, precedents).unwrap();
            let page = assemble(&s, &a, req, worlds, gates, near.summary(), &expect);
            let rendered = page.markdown();
            samples[3].push(start.elapsed());
            assert_eq!(page, expected);
            let start = Instant::now();
            let full = compute(&s, &texts, req).unwrap();
            let text = full.markdown();
            samples[4].push(start.elapsed());
            assert_eq!(text, rendered);
            assert_eq!(full, expected);
        }
        if strict {
            let p95 = samples.map(|mut v| {
                v.sort_unstable();
                v[(95 * rounds).div_ceil(100) - 1]
            });
            eprintln!(
                "H8 warm p95 N=100 ({rounds} runs), origins / gates / worlds / format / total: {p95:?}"
            );
            let [origins, gates, worlds, format, total] = p95;
            assert!(
                origins <= Duration::from_millis(15)
                    && gates <= Duration::from_millis(10)
                    && worlds <= Duration::from_millis(25)
                    && format <= Duration::from_millis(5)
                    && total < Duration::from_millis(250)
            );
        }
    }
}

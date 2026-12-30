//! Bind identity and comparison syntax to the cited amount before grouping.
use crate::{causal, horizon::normalized, model::*, quotient::printed_identifiers};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordKey {
    pub issuer: EntityId,
    pub namespace: String,
    pub token: String,
    pub revision: Option<String>,
    pub occurrence: usize,
    pub canonical: String,
}

fn split_revision(token: &str) -> (&str, Option<&str>) {
    token
        .rsplit_once(['-', '_'])
        .filter(|(base, tail)| {
            let mark = tail.trim_end_matches(|c: char| c.is_ascii_digit());
            mark.len() < tail.len()
                && matches!(
                    mark.to_ascii_lowercase().as_str(),
                    "r" | "rev" | "v" | "ver"
                )
                && base.ends_with(|c: char| c.is_ascii_digit())
        })
        .map_or((token, None), |(base, revision)| (base, Some(revision)))
}

pub(crate) fn canonical_key(token: &str) -> String {
    let base = split_revision(token.trim_start_matches('#')).0;
    let name = base.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &base[name.len()..];
    if digits.is_empty() {
        return base.to_ascii_lowercase();
    }
    let number = digits.trim_start_matches('0');
    format!(
        "{}{}",
        name.to_ascii_lowercase(),
        if number.is_empty() { "0" } else { number }
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Scalar,
    Record(RecordKey),
    Aggregate(BTreeSet<String>),
    Unresolved,
}

impl Role {
    pub(crate) fn record(&self) -> Option<String> {
        match self {
            Self::Record(k) => Some(k.token.clone()),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Comparison {
    Eq,
    Ge,
    Le,
    Gt,
    Lt,
}

#[derive(Clone, Debug)]
pub(crate) struct Binding {
    pub role: Role,
    pub op: Comparison,
    pub span: Option<Span>,
}

impl Binding {
    pub fn equality(&self) -> bool {
        self.op == Comparison::Eq && self.role != Role::Unresolved
    }
}

fn comparison(before: &str, after: &str, metric: &str) -> Option<Comparison> {
    use Comparison::*;
    let left = before.trim_end().to_ascii_lowercase();
    let right = after.trim_start();
    let signs = [
        (">=", Ge, Le),
        ("<=", Le, Ge),
        ("≥", Ge, Le),
        ("≤", Le, Ge),
        (">", Gt, Lt),
        ("<", Lt, Gt),
    ];
    let mut found = None;
    for (sign, direct, _) in signs {
        if let Some(prefix) = left.strip_suffix(sign) {
            if prefix.trim_end().ends_with("not") || prefix.trim_end().ends_with('!') {
                return None;
            }
            found = Some(direct);
            break;
        }
    }
    for (sign, _, reverse) in signs {
        if let Some(rhs) = right.strip_prefix(sign) {
            let rhs = rhs.trim_start();
            let subject = rhs
                .split_whitespace()
                .next()?
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_ascii_lowercase();
            if found.is_some()
                || subject.is_empty()
                || !subject.chars().any(char::is_alphabetic)
                || matches!(subject.as_str(), "it" | "this" | "that")
            {
                return None;
            }
            return Some(reverse);
        }
    }
    if found.is_some() {
        return found;
    }
    for (words, op) in [
        ("at least", Ge),
        ("at most", Le),
        ("not less than", Ge),
        ("not exceed", Le),
        ("no less than", Ge),
        ("no more than", Le),
        ("greater than", Gt),
        ("less than", Lt),
        ("more than", Gt),
    ] {
        if let Some(prefix) = left.strip_suffix(words) {
            if prefix.trim_end().ends_with("not") {
                return None;
            }
            if prefix.is_empty() || prefix.ends_with(char::is_whitespace) {
                return Some(op);
            }
        }
    }
    if left.ends_with("!=")
        || left.ends_with('≠')
        || right.starts_with("!=")
        || right.starts_with('≠')
    {
        return None;
    }
    let start = left.char_indices().rev().nth(47).map_or(0, |(i, _)| i);
    let phrase = left[start..].rsplit([',', ';', '|', '\n']).next()?;
    let mut bound = None;
    for (cue, op) in [
        ("minimum", Ge),
        ("min.", Ge),
        ("floor of", Ge),
        ("exceeds", Ge),
        ("maximum", Le),
        ("max.", Le),
        ("ceiling of", Le),
        ("limit of", Le),
        ("capped at", Le),
        ("cap of", Le),
        ("at least", Ge),
        ("at most", Le),
        ("no less than", Ge),
        ("no more than", Le),
        ("not less than", Ge),
        ("not exceed", Le),
    ] {
        if matches!(cue, "limit of" | "cap of" | "floor of" | "ceiling of")
            && (metric.split(|c: char| !c.is_alphanumeric()).any(|w| {
                matches!(
                    w.to_ascii_lowercase().as_str(),
                    "limit" | "cap" | "floor" | "ceiling"
                )
            }) || phrase
                .split_whitespace()
                .any(|w| matches!(w, "reported" | "recorded" | "stated")))
        {
            continue;
        }
        if let Some((prefix, tail)) = phrase.rsplit_once(cue) {
            let word = |c: char| c.is_alphanumeric() || c == '_';
            if prefix.ends_with(word)
                || tail.starts_with(word)
                || tail.contains(['.', '<', '>', '≤', '≥'])
                || tail.split_whitespace().any(|w| {
                    w.starts_with(|c: char| c.is_ascii_digit())
                        || matches!(w, "and" | "but" | "or" | "actual" | "not")
                })
            {
                continue;
            }
            if prefix
                .split_whitespace()
                .next_back()
                .is_some_and(|w| matches!(w, "not" | "no" | "never"))
                || bound.is_some_and(|b| b != op)
            {
                return None;
            }
            bound = Some(op);
        }
    }
    Some(bound.unwrap_or(Eq))
}

fn is_short(token: &str) -> bool {
    matches!(token.as_bytes(), [a, b'-'|b'_', b, c] if a.is_ascii_uppercase() && b.is_ascii_digit() && c.is_ascii_digit())
}

// The global scanner skips parsed dates. Also reserve year labels outside the
// parser's supported range. Bare years, quarters and halves cannot pass either scanner.
pub(crate) fn year_label(id: &str) -> bool {
    let stem = id.trim_end_matches(|c: char| c.is_ascii_digit());
    id.len() - stem.len() == 4
        && matches!(
            stem.to_ascii_lowercase().as_str(),
            "cy" | "fy" | "end-cy" | "end-fy"
        )
}

pub(crate) fn keys(text: &str, fields: &[&str]) -> BTreeSet<String> {
    let mut ids = printed_identifiers(text);
    ids.extend(
        text.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_'))
            .filter(|s| is_short(s))
            .map(str::to_owned),
    );
    ids.retain(|id| id.ends_with(|c: char| c.is_ascii_digit()) && !year_label(id));
    if ids.is_empty() || fields.is_empty() {
        return ids;
    }
    let norm_fields: Vec<String> = fields
        .iter()
        .filter(|field| field.bytes().any(|b| b.is_ascii_digit()))
        .map(|field| format!(" {} ", normalized(field)))
        .collect();
    if norm_fields.is_empty() {
        return ids;
    }
    ids.retain(|id| {
        // Compare whole normalized words so a label ending in 10 cannot hide key 1.
        let needle = format!(" {} ", normalized(id));
        !norm_fields.iter().any(|field| field.contains(&needle))
    });
    ids
}

pub(crate) fn classify(
    text: &str,
    offset: usize,
    raw: &str,
    fields: &[&str],
    entity: &EntityId,
) -> Binding {
    let (prefix, rest) = text.split_at(offset);
    let suffix = &rest[raw.len()..];
    let before = prefix
        .rsplit([',', ';', '\n', '。', '|'])
        .next()
        .unwrap_or_default();
    let after = suffix
        .split([';', '\n', '。', '|'])
        .next()
        .unwrap_or_default();
    let op = comparison(before, after, fields.get(1).copied().unwrap_or_default());
    let mut role = Role::Scalar;
    let ids = keys(before, fields);
    if crate::balance::aggregate(before)
        && (ids.len() > 1 || !ids.iter().any(|id| before.trim_end().ends_with(id)))
    {
        role = Role::Aggregate(
            keys(after, fields)
                .iter()
                .map(|id| canonical_key(id))
                .collect(),
        );
    } else if ids.len() > 1 {
        role = Role::Unresolved;
    } else if let Some(token) = ids.into_iter().next() {
        let (head_before, tail_raw) = before.rsplit_once(&token).map_or(("", ""), |(h, t)| (h, t));
        let tail = tail_raw.trim();
        let excluded_prefix = head_before.split_whitespace().any(|w| {
            matches!(
                w.to_ascii_lowercase()
                    .trim_matches(|c: char| !c.is_alphanumeric()),
                "per"
                    | "under"
                    | "excluding"
                    | "except"
                    | "without"
                    | "after"
                    | "before"
                    | "less"
                    | "minus"
                    | "versus"
                    | "vs"
                    | "than"
                    | "compared"
            )
        });
        let row_label = !excluded_prefix
            && fields.get(1).is_some_and(|metric| {
                let label = normalized(metric);
                let norm_tail = normalized(tail);
                let tok_norm = normalized(&token);
                let no_conj = !tail.split_whitespace().any(|w| {
                    matches!(
                        w.to_ascii_lowercase().as_str(),
                        "and" | "or" | "vs" | "versus" | "through" | "to"
                    )
                });
                if label.is_empty() || !no_conj {
                    return false;
                }
                if norm_tail.ends_with(&label) || norm_tail.starts_with(&label) {
                    return true;
                }
                // Prose record rows: "Ticket WB-01 cathode intake flow for Entity in FY2026: 48 t"
                // or "Domestic voucher V-01 settlement for Entity in FY2026: EUR 442,000".
                let tail_closed = tail.ends_with([':', '='])
                    || matches!(
                        norm_tail.split_whitespace().last(),
                        Some("is" | "was" | "were" | "of" | "at")
                    );
                if tail_closed {
                    let metric_words: BTreeSet<&str> = label
                        .split_whitespace()
                        .filter(|w| w.len() >= 3 && !tok_norm.split_whitespace().any(|tw| tw == *w))
                        .collect();
                    let overlap = norm_tail
                        .split_whitespace()
                        .any(|w| metric_words.contains(w));
                    if overlap {
                        return true;
                    }
                }
                false
            });
        if tail.is_empty() || tail.starts_with([':', ')', '|', '=']) || row_label {
            let (base, revision) = split_revision(&token);
            role = Role::Record(RecordKey {
                issuer: entity.clone(),
                namespace: base
                    .trim_end_matches(|c: char| c.is_ascii_digit())
                    .to_owned(),
                revision: revision.map(str::to_owned),
                canonical: canonical_key(&token),
                token,
                occurrence: offset,
            });
        } else if is_short(&token) || token.contains(['-', '_']) {
            role = Role::Unresolved;
        }
    }
    Binding {
        role: if op.is_some() { role } else { Role::Unresolved },
        op: op.unwrap_or(Comparison::Eq),
        span: None,
    }
}

fn same_role(a: &Role, b: &Role) -> bool {
    match (a, b) {
        (Role::Record(x), Role::Record(y)) => {
            x.issuer == y.issuer
                && x.namespace == y.namespace
                && x.token == y.token
                && x.revision == y.revision
                && x.canonical == y.canonical
        }
        _ => a == b,
    }
}

fn bounded_matches<'a>(haystack: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    haystack.match_indices(needle).filter_map(move |(i, _)| {
        let left_digit = haystack[..i].ends_with(|c: char| c.is_ascii_digit());
        let right_digit = haystack[i + needle.len()..].starts_with(|c: char| c.is_ascii_digit());
        (!left_digit && !right_digit).then_some(i)
    })
}

pub(crate) fn digit_parent_entities(s: &State) -> Vec<(&EntityId, &str)> {
    s.entities
        .values()
        .filter(|e| {
            e.name.bytes().any(|b| b.is_ascii_digit()) && e.name.split_whitespace().count() > 1
        })
        .map(|e| (&e.id, e.name.as_str()))
        .collect()
}

pub(crate) fn bind_with_parents(
    s: &State,
    st: &Statement,
    m: &Measurement,
    digit_parents: &[(&EntityId, &str)],
) -> Binding {
    let mut fields = vec![
        causal::name(s, &m.entity),
        m.metric.as_str(),
        m.period_note.as_ref().map_or("", |p| p.raw.as_str()),
    ];
    // A named parent in a child row is context, not a second record.
    // Only mask when this entity itself carries a record key in its name; otherwise
    // child voucher entities in `digit_parents` would mask sibling record keys in quotes.
    if !digit_parents.is_empty() && !keys(fields[0], &[]).is_empty() {
        fields.extend(
            digit_parents
                .iter()
                .filter(|&&(id, name)| {
                    *id != m.entity
                        && (st.text.contains(name)
                            || st.evidence.iter().any(|ev| ev.quote.contains(name)))
                })
                .map(|&(_, name)| name),
        );
    }
    let raw = m.raw.trim();
    let mut result: Option<Binding> = None;
    let unresolved = || Binding {
        role: Role::Unresolved,
        op: Comparison::Eq,
        span: None,
    };
    if raw.is_empty() {
        return unresolved();
    }
    let st_unique_pos = {
        let mut it = bounded_matches(&st.text, raw);
        let first = it.next();
        if it.next().is_none() { first } else { None }
    };
    for ev in st
        .evidence
        .iter()
        .filter(|ev| ev.stance == Stance::Supports)
    {
        for i in bounded_matches(&ev.quote, raw) {
            let mut found = classify(&ev.quote, i, raw, &fields, &m.entity);
            if found.op == Comparison::Eq
                && found.role != Role::Unresolved
                && let Some(pos) = st_unique_pos
            {
                let before = &st.text[..pos];
                let after = &st.text[pos + raw.len()..];
                match comparison(before, after, &m.metric) {
                    Some(op) => found.op = op,
                    None => return unresolved(),
                }
            }
            found.span = u32::try_from(i)
                .ok()
                .and_then(|n| ev.span.start.checked_add(n))
                .and_then(|start| {
                    Some(Span {
                        start,
                        end: start.checked_add(u32::try_from(raw.len()).ok()?)?,
                    })
                });
            if let Some(prev) = &result {
                if !same_role(&prev.role, &found.role) || prev.op != found.op {
                    return unresolved();
                }
            } else {
                result = Some(found);
            }
        }
    }
    result.unwrap_or_else(|| {
        if let Some(i) = bounded_matches(&st.text, raw).next() {
            classify(&st.text, i, raw, &fields, &m.entity)
        } else if st.text.contains(['<', '>', '≤', '≥']) || !keys(&st.text, &fields).is_empty()
        {
            unresolved()
        } else {
            Binding {
                role: Role::Scalar,
                op: Comparison::Eq,
                span: None,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, raw: &str) -> Binding {
        classify(
            text,
            text.find(raw).unwrap(),
            raw,
            &["Delta"],
            &EntityId("entity".into()),
        )
    }

    #[test]
    fn short_record_is_local_and_never_changes_the_global_scanner() {
        let text = "U-03 397 MWh, total 900 MWh";
        assert!(printed_identifiers(text).is_empty());
        let Role::Record(key) = at(text, "397 MWh").role else {
            panic!("unbound record")
        };
        assert_eq!(key.token, "U-03");
        assert_eq!(key.canonical, "u-3");
        assert_eq!(key.occurrence, 5);
        assert_eq!(at(text, "900 MWh").role, Role::Aggregate(BTreeSet::new()));
        assert_eq!(
            at("U-03 and Delta 397 MWh", "397 MWh").role,
            Role::Unresolved
        );
        let subject = classify("U-03 397 MWh", 5, "397 MWh", &["U-03"], &key.issuer);
        assert_eq!(subject.role, Role::Scalar);
    }

    #[test]
    fn field_labels_do_not_mask_an_independent_record() {
        let issuer = EntityId("entity".into());
        let fields = ["Delta (U-03)", "mass metric 0", "Q4 CY2025 (T-09)"];
        let role = |text: &str| {
            let offset = text.find("91 kg").unwrap();
            classify(text, offset, "91 kg", &fields, &issuer).role
        };
        let body = "U-03 reported metric_0 in T-09 of 91 kg";
        assert_eq!(role(body), Role::Scalar);
        for token in ["INV-001", "VCH-02", "LOT-04", "metric_01"] {
            let Role::Record(key) = role(&format!("{token}: {body}")) else {
                panic!("{token}")
            };
            assert_eq!(key.token, token);
        }
    }

    #[test]
    fn calendar_labels_are_not_record_keys() {
        let labels = "CY2025 FY2025 end-CY2025 end-FY2025 Q1 Q4 H1 H2 2025 FY3000";
        assert!(keys(labels, &[]).is_empty());
    }

    #[test]
    fn lookup_does_not_erase_the_raw_namespace_or_revision() {
        let Role::Record(a) = at("VCH-001-R1: 10 kg", "10 kg").role else {
            panic!()
        };
        let Role::Record(b) = at("vch-01: 10 kg", "10 kg").role else {
            panic!()
        };
        assert_eq!(a.canonical, b.canonical);
        assert_ne!(a.namespace, b.namespace);
        assert_ne!(a.token, b.token);
        assert_eq!(a.revision.as_deref(), Some("R1"));
        assert!(b.revision.is_none());
    }

    #[test]
    fn local_bound_words_do_not_reclassify_a_later_actual() {
        use Comparison::*;
        for (text, op) in [
            ("minimum net amount of 10 kg", Ge),
            ("min. 10 kg", Ge),
            ("floor of 10 kg", Ge),
            ("not less than 10 kg", Ge),
            ("maximum net amount 10 kg", Le),
            ("must not exceed 10 kg", Le),
            ("cap of 10 kg", Le),
            ("limit of 10 kg", Le),
            ("Alpha recorded first limit of 10 kg", Eq),
            ("Alpha reported cap of 10 kg", Eq),
            ("Alpha stated at most 10 kg", Le),
            ("minimum 9 kg, actual 10 kg", Eq),
        ] {
            assert_eq!(at(text, "10 kg").op, op, "{text}");
        }
    }

    #[test]
    fn reverse_and_strict_operators_bind_only_one_occurrence() {
        use Comparison::*;
        for (text, op) in [
            ("10 kg <= m", Ge),
            ("m <= 10 kg", Le),
            ("10 kg > m", Lt),
            ("10 kg < m", Gt),
            ("m must be >= 10 kg", Ge),
            ("m at least 10 kg", Ge),
            ("m at most 10 kg", Le),
            ("m >= 11 kg, actual 10 kg", Eq),
        ] {
            assert_eq!(at(text, "10 kg").op, op);
        }
        assert_eq!(at("m not at least 10 kg", "10 kg").role, Role::Unresolved);
    }

    #[test]
    fn corroborated_quotes_at_different_offsets_preserve_record_role() {
        let mut s = State::default();
        let ent = EntityId("en_site".into());
        s.entities.insert(
            ent.clone(),
            Entity {
                id: ent.clone(),
                name: "Site Alpha".into(),
                kind: "site".into(),
                context: None,
                aliases: vec![],
                external_ids: std::collections::BTreeMap::new(),
            },
        );
        let st = Statement {
            id: StatementId("st_1".into()),
            basis: Basis::Reported,
            modality: Modality::Asserted,
            text: "WB-01 recorded 48 t".into(),
            speaker: None,
            qualifiers: std::collections::BTreeMap::new(),
            valid_from: None,
            valid_to: None,
            evidence: vec![
                Evidence {
                    source: SourceId("sr_1".into()),
                    span: Span { start: 0, end: 11 },
                    quote: "WB-01: 48 t".into(),
                    stance: Stance::Supports,
                },
                Evidence {
                    source: SourceId("sr_2".into()),
                    span: Span { start: 0, end: 18 },
                    quote: "Ticket WB-01: 48 t".into(),
                    stance: Stance::Supports,
                },
            ],
            support_sets: vec![],
        };
        let m = Measurement {
            id: MeasurementId("me_1".into()),
            statement: st.id.clone(),
            entity: ent,
            metric: "intake".into(),
            kind: QuantityKind::Flow {
                from: None,
                to: None,
            },
            raw: "48 t".into(),
            lo: 48.0,
            hi: 48.0,
            unit: "t".into(),
            basis: Some("audited".into()),
            net_of: BTreeSet::new(),
            surrogate_of: None,
            per_denominator: None,
            cue: None,
            lineage: None,
            period_grounded: true,
            period_note: None,
        };
        let b = bind_with_parents(&s, &st, &m, &[]);
        assert_eq!(b.op, Comparison::Eq);
        match b.role {
            Role::Record(ref rk) => assert_eq!(rk.canonical, "wb-1"),
            other => panic!("expected Role::Record(wb-1), got {other:?}"),
        }
    }
}

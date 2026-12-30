#![forbid(unsafe_code)]
use onto_core::{
    conservation::{self, BoundStatus},
    extract,
    model::*,
    pack, state,
    store::sha256_hex,
    text,
};
use std::collections::BTreeMap;

#[derive(Default)]
struct Vault {
    state: State,
    texts: BTreeMap<SourceId, String>,
}

impl Vault {
    fn add(&mut self, title: &str, body: &str, records: &str) {
        let id = format!("doc{:03}", self.texts.len());
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
            id: SourceId(id.clone()),
            origin: Origin::File,
            uri: format!("file:///{id}.txt"),
            title: title.into(),
            published: None,
            retrieved_at: Ts(0),
            raw_sha256: hash.clone(),
            text_sha256: hash,
            extractor: "test".into(),
            supersedes: None,
        };
        let reply = format!("C|1|asserted|unknown|{body}\n{records}");
        let (facts, bad) = extract::parse_lines(&reply, &text::sentences(body), &src, body, &id);
        assert!(bad.is_empty(), "{id}: {bad:?}\n{reply}");
        self.texts.insert(src.id.clone(), body.into());
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        state::apply(
            &mut self.state,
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

    fn measure(&mut self, body: &str, raw: &str) {
        self.add(
            "note",
            body,
            &format!("M|Orla Freight|mass|stock|2025|{raw}|none|none|none|mass"),
        );
    }

    fn hard(&self) -> Vec<u8> {
        let hard: Vec<_> = pack::vault_bundles(&self.state, None)
            .unwrap()
            .into_iter()
            .filter(|b| b.kind == pack::BundleKind::Tension && b.assumption_cost == 0)
            .collect();
        serde_json::to_vec(&hard).unwrap()
    }
}

#[test]
fn distinct_records_and_same_key_disagreement() {
    for (second, conflict) in [
        ("VCH-02", false),
        ("VCH-01", true),
        ("vch-01", false),
        ("VCH-01-R2", false),
    ] {
        let mut v = Vault::default();
        v.measure(
            "VCH-01: in 2025 Orla Freight reported mass of 40 kg.",
            "40 kg",
        );
        v.measure(
            &format!("{second}: in 2025 Orla Freight reported mass of 58 kg."),
            "58 kg",
        );
        v.measure(
            "In 2025 Orla Freight reported total mass of 98 kg.",
            "98 kg",
        );
        assert_eq!(v.hard() != b"[]", conflict, "{second}");
        let report = conservation::conserve(&v.state, None, &v.texts).unwrap();
        assert_eq!(!report.gauge.conflicts.is_empty(), conflict, "{second}");
        assert_eq!(
            report
                .slot_pressure
                .iter()
                .any(|slot| slot.values.len() > 1),
            conflict
        );
    }
}

#[test]
fn oriented_limits_and_interval_overlap() {
    for (limit, value, expected) in [
        ("mass >= 1053 kg", 1135, BoundStatus::Satisfied),
        ("mass must be >= 1053 kg", 1051, BoundStatus::Violated),
        ("mass at least 1053 kg", 1053, BoundStatus::Unresolved),
        ("1053 kg <= mass", 1051, BoundStatus::Violated),
        ("mass <= 1053 kg", 1051, BoundStatus::Satisfied),
        ("mass < 1053 kg", 1054, BoundStatus::Violated),
    ] {
        let mut v = Vault::default();
        v.measure(
            &format!("In 2025 Orla Freight reported {limit}."),
            "1053 kg",
        );
        v.measure(
            &format!("In 2025 Orla Freight reported actual mass of {value} kg."),
            &format!("{value} kg"),
        );
        let report = conservation::audit_gauge_graph(&v.state, None);
        assert!(report.conflicts.is_empty(), "{limit}");
        assert_eq!(report.bounds.len(), 1, "{limit}");
        let check = &report.bounds[0];
        assert_eq!(check.status, expected, "{limit}");
        assert_eq!(check.rows.len(), 5);
        assert!(check.span.is_some());
        assert_eq!(
            v.hard() != b"[]",
            expected == BoundStatus::Violated,
            "{limit}"
        );
    }
}

#[test]
fn a_limit_and_its_actual_can_share_a_statement() {
    let mut v = Vault::default();
    v.add(
        "note",
        "In 2025 Orla Freight reported mass >= 1053 kg, actual mass 1051 kg.",
        "M|Orla Freight|mass|stock|2025|1053 kg|none|none|none|mass\n\
         M|Orla Freight|mass|stock|2025|1051 kg|none|none|none|mass",
    );
    let gauge = conservation::audit_gauge_graph(&v.state, None);
    assert_eq!(gauge.bounds.len(), 1);
    assert_eq!(gauge.bounds[0].status, BoundStatus::Violated);
    assert!(gauge.conflicts.is_empty());
    let rows = &gauge.bounds[0].rows;
    let onto_core::certify::Phase::Empty(proof) = onto_core::certify::solve_phase1(2, rows) else {
        panic!("the two boxes do not satisfy the printed ordering")
    };
    assert!(onto_core::certify::verify_dual(2, rows, &proof));
}

#[test]
fn unkeyed_totals_still_disagree() {
    let mut v = Vault::default();
    for n in [40, 58] {
        v.measure(
            &format!("In 2025 Orla Freight reported total mass of {n} kg."),
            &format!("{n} kg"),
        );
    }
    assert_ne!(v.hard(), b"[]");
}

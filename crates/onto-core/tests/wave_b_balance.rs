//! Wave B cross-document transport, signing and support guards.
#![forbid(unsafe_code)]
use onto_core::{
    balance::{self, RollupState},
    conservation, extract,
    model::*,
    rat::Rat,
    state,
    store::sha256_hex,
    text, units,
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

    fn stock(&mut self, entity: &str, metric: &str, raw: &str) {
        let body = format!("In 2025 {entity} reported {metric} of {raw}.");
        self.add(
            "note",
            &body,
            &format!("M|{entity}|{metric}|stock|2025|{raw}|none|none|none|{metric}"),
        );
    }

    fn part(&mut self, part: &str, whole: &str) {
        self.add(
            "note",
            &format!("{part} belongs to {whole}."),
            &format!("L|{part}|part_of|{whole}"),
        );
    }
    fn balances(&self) -> balance::Report {
        conservation::conserve(&self.state, None, &self.texts)
            .unwrap()
            .balances
    }
}

fn records(
    a: &str,
    b: &str,
    total: &str,
    first_basis: &str,
    total_basis: &str,
    expression: &str,
) -> Vault {
    let mut v = Vault::default();
    for (name, amount, basis) in [
        ("VCH-01", a, first_basis),
        ("VCH-02", b, total_basis),
        ("total", total, total_basis),
    ] {
        let note = if name == "total" { expression } else { "" };
        let printed = if basis == "none" { "" } else { basis };
        let body = format!("{name}: in 2025 Orin recorded {printed} flux of {amount}{note}.");
        v.add(
            name,
            &body,
            &format!("M|Orin|flux|stock|2025|{amount}|{basis}|none|none|flux"),
        );
    }
    v
}

fn rate(v: &mut Vault, raw: &str, period: &str) {
    let body = format!("In {period} Orin reported zeta = {raw}.");
    v.add(
        "zeta",
        &body,
        &format!("M|Orin|zeta|intensive|{period}|{raw}|none|none|none|zeta"),
    );
}

#[test]
fn transport_requires_one_typed_edge_in_the_exact_period() {
    let mut v = records("10.00 CAD", "15.00 EUR", "35.00 EUR", "none", "none", "");
    assert!(v.balances().rollups.is_empty());
    rate(&mut v, "2.0000 EUR/CAD", "2024");
    assert!(v.balances().rollups.is_empty());
    rate(&mut v, "2.0000 EUR/CAD", "2025");
    let r = v.balances();
    let [a] = r.rollups.as_slice() else {
        panic!("{r:?}")
    };
    assert_eq!(a.state, RollupState::Balanced);
    assert!(
        a.premises
            .iter()
            .any(|p| p.contains("transported via stated rate"))
    );
    assert!(a.premises.len() >= 2);
    rate(&mut v, "2.0001 EUR/CAD", "2025");
    assert!(v.balances().rollups.is_empty());
}

#[test]
fn reciprocal_and_accounting_sign_are_applied_once() {
    let mut v = records("10.00 CAD", "(EUR 5.00)", "15.00 EUR", "none", "none", "");
    rate(&mut v, "0.5000 CAD/EUR", "2025");
    let r = v.balances();
    assert_eq!(r.rollups.len(), 1, "{r:?}");
    assert_eq!(r.rollups[0].state, RollupState::Balanced);
    assert!(
        r.rollups[0]
            .premises
            .iter()
            .any(|p| p.contains("reciprocal"))
    );
}

#[test]
fn signed_missing_member_and_closed_expression_have_different_outcomes() {
    let open = records("EUR 100", "(EUR 20)", "EUR 60", "none", "none", "");
    assert!(open.balances().rollups.is_empty());
    let closed = records(
        "EUR 100",
        "(EUR 20)",
        "EUR 60",
        "none",
        "none",
        " = VCH-01 + VCH-02",
    );
    let r = closed.balances();
    assert_eq!(r.rollups.len(), 1, "{r:?}");
    assert_eq!(r.rollups[0].state, RollupState::ViolationExact);
    assert_eq!(r.rollups[0].sum.mid().unwrap(), Rat::integer(80));
}

#[test]
fn basis_needs_cited_support_and_matching_reality() {
    let run = |basis, tail| records("40 kg", "50 kg", "90 kg", basis, "bora", tail).balances();
    assert!(run("bora yela", "").rollups.is_empty());
    let explicit = " = VCH-01 + VCH-02";
    assert!(run("bora forecast", explicit).rollups.is_empty());
    let r = run("bora yela", explicit);
    assert_eq!(r.rollups.len(), 1, "{r:?}");
    assert!(
        r.rollups[0]
            .premises
            .iter()
            .any(|p| p.contains("refinement"))
    );
}

#[test]
fn shared_leaf_is_never_added_twice() {
    let mut v = Vault::default();
    for e in ["Pera", "Lira", "Rima", "Dima"] {
        v.stock(e, "flux", "10 kg");
    }
    for (a, b) in [
        ("Lira", "Pera"),
        ("Rima", "Pera"),
        ("Dima", "Lira"),
        ("Dima", "Rima"),
    ] {
        v.part(a, b);
    }
    let r = v.balances();
    assert!(r.findings.is_empty(), "{r:?}");
    assert!(!r.rollups.iter().any(|a| a.title.contains("Pera")));
}

#[test]
fn additional_currency_tokens_are_bounded_and_case_sensitive() {
    for code in ["SEK", "NOK", "CAD", "AUD", "CHF", "INR"] {
        let raw = format!("{code} 47");
        let CellValue::Measure { unit, .. } = units::parse_measure(&raw).unwrap() else {
            panic!("{raw}")
        };
        assert_eq!(unit.as_deref(), Some(code));
    }
    for raw in ["USDt 47", "UsD 47", "(EUR -45)"] {
        assert!(units::parse_measure(raw).is_err(), "{raw}");
    }
}

#[test]
fn explicit_subtraction_and_printed_negative_are_one_direction() {
    for leg in ["EUR 20", "(EUR 20)"] {
        let v = records(
            "EUR 100",
            leg,
            "EUR 80",
            "none",
            "none",
            " = VCH-01 - VCH-02",
        );
        let report = v.balances();
        let [account] = report.rollups.as_slice() else {
            panic!("{report:?}")
        };
        assert!(account.closed);
        assert_eq!(account.sum.mid().unwrap(), Rat::integer(80));
        assert_eq!(account.state, RollupState::Balanced);
    }
}

#[test]
fn disjoint_revisions_do_not_invent_an_intermediate_closure() {
    let mut v = records("40 kg", "50 kg", "100 kg", "none", "none", "");
    v.add(
        "VCH-01-R1",
        "VCH-01-R1: in 2025 Orin recorded flux of 60 kg.",
        "M|Orin|flux|stock|2025|60 kg|none|none|none|flux",
    );
    assert!(v.balances().rollups.is_empty());
}

#[test]
fn a_case_collision_is_not_an_attested_revision() {
    let mut v = records("40 kg", "50 kg", "90 kg", "none", "none", "");
    v.add(
        "vch-01",
        "vch-01: in 2025 Orin recorded flux of 40 kg.",
        "M|Orin|flux|stock|2025|40 kg|none|none|none|flux",
    );
    assert!(v.balances().rollups.is_empty());
}

#[test]
fn short_record_is_never_a_partition_parent_in_either_lane() {
    for tail in ["", ", total 900 MWh"] {
        let mut vault = Vault::default();
        for (name, amount) in [("Orla", "245 MWh"), ("Nera", "250 MWh")] {
            vault.stock(name, "flux", amount);
            vault.part(name, "Zara");
        }
        vault.add(
            "note",
            &format!("In 2025 Zara reported flux U-03 397 MWh{tail}."),
            "M|Zara|flux|stock|2025|397 MWh|none|none|none|flux",
        );
        let report = vault.balances();
        assert!(report.rollups.is_empty(), "{report:?}");
        assert!(report.findings.is_empty(), "{report:?}");
        assert!(report.residuals.is_empty(), "{report:?}");
    }
    // The same measurements with an actual parent still have a hard overflow.
    let mut vault = Vault::default();
    for (name, amount) in [("Orla", "245 MWh"), ("Nera", "250 MWh")] {
        vault.stock(name, "flux", amount);
        vault.part(name, "Zara");
    }
    vault.stock("Zara", "flux", "397 MWh");
    let report = vault.balances();
    assert!(report.findings.iter().any(|f| f.assumption_cost == 0));
}

#[test]
fn a_directed_ratio_cannot_be_read_backwards() {
    let mut v = records("10.00 CAD", "15.00 EUR", "35.00 EUR", "none", "none", "");
    v.add(
        "zeta",
        "In 2025 Orin reported zeta of 0.5000 CAD/EUR.",
        "M|Orin|zeta|intensive|2025|0.5000 CAD/EUR|none|none|none|zeta",
    );
    assert!(v.balances().rollups.is_empty());
}

#[test]
fn linked_rate_requires_the_parent_or_child_as_an_endpoint() {
    let mut v = Vault::default();
    v.stock("Orin", "flux", "35.00 EUR");
    v.stock("Lira", "flux", "10.00 CAD");
    v.stock("Rima", "flux", "15.00 EUR");
    v.part("Lira", "Orin");
    v.part("Rima", "Orin");
    v.add(
        "zeta",
        "In 2025 Sora reported zeta = 2.0000 EUR/CAD.",
        "M|Sora|zeta|intensive|2025|2.0000 EUR/CAD|none|none|none|zeta",
    );
    assert!(v.balances().rollups.is_empty());
    rate(&mut v, "2.0000 EUR/CAD", "2025");
    let r = v.balances();
    let [account] = r.rollups.as_slice() else {
        panic!("{r:?}")
    };
    assert_eq!(account.checked_legs, 2);
    assert_eq!(account.state, RollupState::Balanced);
}

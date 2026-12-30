//! Alignment through the public, immutable ledger interface.
#![forbid(unsafe_code)]

use onto_core::{
    align::{self, BridgeRelation, BridgeResponse},
    extract,
    model::*,
    rat::Rat,
    state,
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
    fn add(&mut self, name: &str, body: &str, raw: &str) {
        let id = format!("doc{:03}", self.texts.len());
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
            id: SourceId(id.clone()),
            origin: Origin::File,
            uri: format!("file:///{id}.txt"),
            title: "note".into(),
            published: None,
            retrieved_at: Ts(0),
            raw_sha256: hash.clone(),
            text_sha256: hash,
            extractor: "test".into(),
            supersedes: None,
        };
        let reply = format!(
            "C|1|asserted|unknown|{body}\nM|{name}|shipped|flow|2025|{raw}|none|none|none|shipped"
        );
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

    fn entity(&self, name: &str) -> EntityId {
        self.state
            .entities
            .values()
            .find(|e| e.name == name)
            .unwrap()
            .id
            .clone()
    }

    fn anchors(&self) -> usize {
        align::deterministic_anchors(&self.state, None, &self.texts)
            .unwrap()
            .iter()
            .filter(|c| c.relation == BridgeRelation::SameEntity)
            .count()
    }
}

fn inventory(names: &[&str]) -> Vault {
    let mut v = Vault::default();
    for name in names {
        v.add(name, &format!("In 2025 {name} shipped 7 kg."), "7 kg");
    }
    v
}

#[test]
fn x04_vault_inventory_vetoes_a_second_suffix_and_unwitnessed_codes() {
    let mut v = inventory(&["Neral", "Neral (SEAA)"]);
    assert_eq!(v.anchors(), 1);
    v.add("Neral (SEAB)", "In 2025 Neral (SEAB) shipped 7 kg.", "7 kg");
    assert_eq!(v.anchors(), 0);

    let mut codes = inventory(&["Neral", "Neral (W01X)"]);
    assert_eq!(codes.anchors(), 0);
    let bare = codes.entity("Neral");
    codes
        .state
        .entities
        .get_mut(&bare)
        .unwrap()
        .aliases
        .push("W01X".into());
    assert_eq!(codes.anchors(), 1);
}

#[test]
fn x04_contrary_identity_survives_outside_the_projection() {
    let mut v = inventory(&["Neral", "Neral (SEAA)"]);
    let id = IdentityId("apart".into());
    let identity = Identity {
        id: id.clone(),
        a: v.entity("Neral"),
        b: v.entity("Neral (SEAA)"),
        relation: IdentityRelation::DistinctFrom,
        basis: "separately registered".into(),
    };
    v.state.identities.insert(id, identity);
    assert_eq!(v.anchors(), 0);
}

fn nomination(v: &Vault) -> align::BridgeClaim {
    let tasks = align::propose(&v.state, None, &v.texts).unwrap();
    let task = tasks
        .iter()
        .find(|p| {
            p.relation == BridgeRelation::SameEntity
                && p.candidates.iter().any(|c| !p.decoy_ids.contains(&c.id))
        })
        .unwrap();
    let response = BridgeResponse {
        task_id: task.task_id.clone(),
        masked_input_sha256: task.masked_input_sha256.clone(),
        candidate_id: task
            .candidates
            .iter()
            .find(|c| !task.decoy_ids.contains(&c.id))
            .map(|c| c.id.clone()),
        proposer: "blind".into(),
        retracted: false,
    };
    align::audit(&v.state, None, &v.texts, &[response])
        .unwrap()
        .claims
        .remove(0)
}

fn ledger(anchored: bool, explicit: bool, twin: bool) -> Vault {
    let mut v = Vault::default();
    for (name, n) in [("Orin East", 11), ("Tamar", if twin { 11 } else { 13 })] {
        let suffix = if explicit { " = VCH-01 + VCH-02" } else { "" };
        let raw = format!("{n} widgets");
        v.add(
            name,
            &format!("In 2025 {name} shipped a total of {raw}{suffix}."),
            &raw,
        );
    }
    for (name, second) in [("Orin West", 7), ("Elm", if twin { 7 } else { 9 })] {
        for (key, n) in [("VCH-01", 4), ("VCH-02", second)] {
            let raw = format!("{n} widgets");
            v.add(name, &format!("In 2025 {name} shipped {key} {raw}."), &raw);
        }
    }
    if anchored {
        for name in ["Orin East", "Orin West"] {
            let id = v.entity(name);
            v.state
                .entities
                .get_mut(&id)
                .unwrap()
                .external_ids
                .insert("registry".into(), "ab".into());
        }
    }
    v
}

#[test]
fn b06_x05_only_a_new_two_sided_exact_law_can_be_spent() {
    let v = ledger(true, true, false);
    let claim = nomination(&v);
    let definitions = v.state.entities.clone();
    let quotes = v.state.statements.clone();
    let measurements = v.state.measurements.clone();
    let review =
        align::verify_by_closure(&v.state, None, &v.texts, &claim, Rat::new(1, 2).unwrap())
            .unwrap();
    let ticket = review
        .ticket
        .expect("complete exact count with independent identity");
    assert!(ticket.law.closed_under_self_selected_merge);
    assert_eq!((ticket.partners, ticket.knockoff_closures), (1, 0));
    assert!(ticket.trusted_assumptions.contains(&claim.id));
    assert_eq!(ticket.measurements.len(), 3);
    assert!(review.cost0_identical);
    let overlay =
        align::apply_overlay(&v.state, None, &v.texts, &[claim], &Default::default(), 0.5).unwrap();
    assert_eq!(overlay.applied.len(), 1);
    assert_eq!(overlay.spent_closures.len(), 1);
    assert_eq!(overlay.checked, 0);
    assert_eq!(review.cost0_sha256, overlay.cost0_sha256);
    assert_eq!(v.state.entities, definitions);
    assert_eq!(v.state.statements, quotes);
    assert_eq!(v.state.measurements, measurements);
}

#[test]
fn b06_open_compatible_unlicensed_and_knockoff_closures_are_not_tickets() {
    for v in [
        ledger(false, true, false),
        ledger(true, false, false),
        ledger(true, true, true),
    ] {
        let claim = nomination(&v);
        let report =
            align::verify_by_closure(&v.state, None, &v.texts, &claim, Rat::new(1, 2).unwrap())
                .unwrap();
        assert!(report.ticket.is_none() && report.cost0_identical);
    }
}

#[test]
fn stale_mask_or_insufficient_partners_fail_closed() {
    let v = ledger(true, true, false);
    let mut claim = nomination(&v);
    let level = Rat::new(1, 20).unwrap();
    assert!(
        align::verify_by_closure(&v.state, None, &v.texts, &claim, level)
            .unwrap()
            .ticket
            .is_none()
    );
    claim.masked_input_sha256.push('x');
    assert!(
        align::verify_by_closure(&v.state, None, &v.texts, &claim, Rat::new(1, 2).unwrap(),)
            .unwrap()
            .ticket
            .is_none()
    );
}

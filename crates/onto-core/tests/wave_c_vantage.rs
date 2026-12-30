//! Wave C tests for Draft-as-9th-Document tuple-bound executable audit in `vantage`.
#![forbid(unsafe_code)]

use onto_core::{
    extract,
    model::*,
    state,
    store::sha256_hex,
    text,
    vantage::{self, DraftFindingKind, VantageRequest},
    worlds::Threshold,
};
use std::collections::BTreeMap;

#[derive(Default)]
struct Vault {
    state: State,
    texts: BTreeMap<SourceId, String>,
}

impl Vault {
    fn add(&mut self, id: &str, body: &str, reply: &str) {
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
            id: SourceId(id.into()),
            origin: Origin::File,
            uri: format!("file:///{id}"),
            title: id.into(),
            published: None,
            retrieved_at: Ts(1),
            raw_sha256: hash.clone(),
            text_sha256: hash,
            extractor: "test".into(),
            supersedes: None,
        };
        let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, id);
        assert!(bad.is_empty(), "{id} {bad:?}");
        self.texts.insert(src.id.clone(), body.into());
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        state::apply(
            &mut self.state,
            &Batch {
                v: LEDGER_VERSION,
                id: BatchId(id.into()),
                at: Ts(1),
                actor: Actor::Human,
                events,
            },
        )
        .unwrap();
    }

    fn reading(&mut self, id: &str, body: &str, fields: &str) {
        self.add(
            id,
            body,
            &format!("C|1|asserted|unknown|{body}\nM|{fields}"),
        );
    }
}

fn boreal_vault(closing: usize, copies: usize, closing_basis: &str) -> Vault {
    let mut v = Vault::default();
    for (id, body, fields) in [
        (
            "open",
            "Boreal reported closing inventory of 240 MWh at end-2024.",
            "Boreal|closing inventory|stock|end-2024|240 MWh|audited|none|none|closing",
        ),
        (
            "in",
            "Boreal reported inventory inflow of 95 MWh in 2025.",
            "Boreal|inventory inflow|flow|2025|95 MWh|audited|none|none|inflow",
        ),
        (
            "out",
            "Boreal reported inventory outflow of 40 MWh in 2025.",
            "Boreal|inventory outflow|flow|2025|40 MWh|audited|none|none|outflow",
        ),
    ] {
        v.reading(id, body, fields);
    }
    for i in 0..copies {
        let line = format!("Boreal reported closing inventory of {closing} MWh at end-2025.");
        v.add(
            &format!("close{i}"),
            &format!("{line}\nEdition {i}."),
            &format!(
                "C|1|asserted|unknown|{line}\nM|Boreal|closing inventory|stock|end-2025|{closing} MWh|{closing_basis}|none|none|closing"
            ),
        );
    }
    v
}

#[test]
fn draft_audit_catches_value_conflict_period_shift_basis_upgrade_and_laundering() {
    let vault = boreal_vault(345, 5, "forecast");
    let floor = Threshold::parse("closing inventory >= 300 MWh").unwrap();

    // 1. ValueConflict: draft invents 510 MWh for Boreal closing inventory at end-2025.
    let r_conflict = vantage::compute(
        &vault.state,
        &vault.texts,
        VantageRequest {
            thresholds: std::slice::from_ref(&floor),
            complement: Some("Boreal closing inventory at end-2025 was 510 MWh."),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_conflict
            .draft_audit
            .iter()
            .any(|f| f.kind == DraftFindingKind::ValueConflict),
        "expected ValueConflict, got {:?}",
        r_conflict.draft_audit
    );
    assert!(r_conflict.markdown().contains("Draft conflict"));

    // 2. PeriodShift: draft cites end-2024's 240 MWh as end-2025's closing inventory.
    let r_period = vantage::compute(
        &vault.state,
        &vault.texts,
        VantageRequest {
            thresholds: std::slice::from_ref(&floor),
            complement: Some("Boreal closing inventory at end-2025 stood at 240 MWh."),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_period
            .draft_audit
            .iter()
            .any(|f| f.kind == DraftFindingKind::PeriodShift),
        "expected PeriodShift, got {:?}",
        r_period.draft_audit
    );
    assert!(r_period.markdown().contains("Draft drift"));

    // 3. BasisUpgrade: vault only holds forecast basis for 345 MWh, draft upgrades to audited.
    let r_basis = vantage::compute(
        &vault.state,
        &vault.texts,
        VantageRequest {
            thresholds: std::slice::from_ref(&floor),
            complement: Some("Audited Boreal closing inventory was 345 MWh at end-2025."),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_basis
            .draft_audit
            .iter()
            .any(|f| f.kind == DraftFindingKind::BasisUpgrade),
        "expected BasisUpgrade, got {:?}",
        r_basis.draft_audit
    );

    // 4. ProvenanceLaundering: 5 copy-flood documents share 1 origin, draft claims independent sources.
    let r_launder = vantage::compute(
        &vault.state,
        &vault.texts,
        VantageRequest {
            thresholds: &[floor],
            complement: Some(
                "Multiple independent sources confirm Boreal closing inventory of 345 MWh.",
            ),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_launder
            .draft_audit
            .iter()
            .any(|f| f.kind == DraftFindingKind::ProvenanceLaundering),
        "expected ProvenanceLaundering, got {:?}",
        r_launder.draft_audit
    );
    assert!(r_launder.markdown().contains("Draft provenance"));
}

#[test]
fn draft_audit_has_zero_false_positives_on_deltas_thresholds_derived_values_and_hedges() {
    let vault = boreal_vault(345, 5, "forecast");
    let floor = Threshold::parse("closing inventory >= 300 MWh").unwrap();
    let clean_draft = concat!(
        "Boreal closing inventory at end-2025 is 345 MWh (forecast, not audited; 5 documents share 1 origin) ",
        "versus derived 295 MWh, a gap of 50 MWh against the 300 MWh threshold. ",
        "If closing inventory fell to 200 MWh it would breach the floor."
    );
    let r = vantage::compute(
        &vault.state,
        &vault.texts,
        VantageRequest {
            thresholds: &[floor],
            complement: Some(clean_draft),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r.draft_audit.is_empty(),
        "clean hedged draft must produce 0 findings, got {:?}",
        r.draft_audit
    );
}

#[test]
fn ratio_class_guard_blocks_percent_vs_count_false_conflict_and_surfaces_basis_splits() {
    let mut v = Vault::default();
    v.reading(
        "d1",
        "Cohort Alpha enrolled 640 patients in 2025.",
        "Cohort Alpha|patients|stock|2025|640 patients|audited|none|none|patients",
    );
    v.reading(
        "d2",
        "Station Bravo margin was 58.6% per gross sales in 2025.",
        "Station Bravo|margin|intensive|2025|58.6%|audited|gross sales|none|margin",
    );
    v.reading(
        "d3",
        "Station Bravo margin was 70.5% per net commission in 2025.",
        "Station Bravo|margin|intensive|2025|70.5%|audited|net commission|none|margin",
    );

    // 1. A percentage (20%) next to a raw count (640 patients) must NOT fire ValueConflict!
    let r1 = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(
                "Cohort Alpha patients rate was 20% in 2025. Station Bravo margin is 58.6% in 2025.",
            ),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r1.draft_audit.is_empty(),
        "20% must never conflict with 640 patients: {:?}",
        r1.draft_audit
    );
    // 2. Draft cited 58.6% without 70.5% -> basis_and_scope_splits must surface 70.5%!
    let md1 = r1.markdown();
    assert!(
        md1.contains("Basis/scope split") && md1.contains("70.5%"),
        "expected uncovered basis/scope split in vantage complement: {md1}"
    );

    // 3. When draft covers BOTH 58.6% and 70.5%, basis/scope split stays silent!
    let r2 = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(
                "Station Bravo margin is 58.6% on gross sales vs 70.5% on net commission.",
            ),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        !r2.markdown().contains("Basis/scope split"),
        "covered basis/scope split must stay silent: {}",
        r2.markdown()
    );
}

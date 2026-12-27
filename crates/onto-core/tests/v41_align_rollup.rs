//! Safe positive yield: deterministic anchors, the multiple-decoy gate and honest rollups.
//! Every vault goes through the ordinary extraction and placement path.
#![forbid(unsafe_code)]

use onto_core::{
    align::{self, BridgeRelation, BridgeResponse, DecoyGate, MaskedPrompt},
    balance::{self, RollupLicence, RollupState},
    conservation, extract,
    model::*,
    pack,
    rat::{BoxQ, Rat},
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

    /// A document that states one quarterly amount, in the wording of `body`.
    fn amount(&mut self, title: &str, body: &str, raw: &str) {
        assert!(body.contains(raw), "{body}");
        self.add(
            title,
            body,
            &format!("M|Orla Freight|shipped mass|flow|2025|{raw}|none|none|none|shipped"),
        );
    }

    fn balances(&self) -> balance::Report {
        conservation::conserve(&self.state, None, &self.texts)
            .unwrap()
            .balances
    }

    fn anchors(&self) -> Vec<align::BridgeClaim> {
        align::deterministic_anchors(&self.state, None, &self.texts).unwrap()
    }

    /// Names on both sides of every same-entity anchor.
    fn linked(&self) -> Vec<(String, String)> {
        let name = |id: &str| self.state.entities[&EntityId(id.into())].name.clone();
        self.anchors()
            .iter()
            .filter(|c| c.relation == BridgeRelation::SameEntity)
            .map(|c| (name(&c.left), name(&c.right)))
            .collect()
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

fn named(names: &[&str]) -> Vault {
    let mut v = Vault::default();
    for (i, name) in names.iter().enumerate() {
        v.stock(name, "mass", &format!("{} kg", 11 + i));
    }
    v
}

// ───────────────────────── Layer 0 ─────────────────────────

#[test]
fn identifier_tokens_need_letters_digits_and_length() {
    let tokens = |s: &str| {
        align::high_entropy_tokens(s)
            .into_iter()
            .collect::<Vec<_>>()
    };
    assert_eq!(tokens("Trial HELIX-4 (SEAD)"), ["helix-4"]);
    assert_eq!(tokens("SITE-SEAD-06"), ["sead-06"]);
    assert_eq!(tokens("unit 12-QX"), ["12-qx"]);
    for none in [
        "Alder Harbor",
        "A-1",
        "2025",
        "FY2024",
        "500 MWh",
        "500MWh",
        "",
    ] {
        assert!(tokens(none).is_empty(), "{none}: {:?}", tokens(none));
    }
}

#[test]
fn layer0_links_prefix_and_bracket_variants_of_one_identifier() {
    let v = named(&["HELIX-4", "Trial HELIX-4", "Trial HELIX-4 (SEAD)"]);
    let links = v.linked();
    assert_eq!(links.len(), 2, "{links:?}");
    assert!(links.iter().all(|(left, _)| left == "HELIX-4"));
    for claim in v.anchors() {
        assert_eq!(claim.proposers, ["deterministic"]);
        assert_eq!(claim.evidence_for.len(), 2);
    }
}

#[test]
fn layer0_guards_refuse_every_competing_reading() {
    for (why, names) in [
        ("guard 1", vec!["SITE-SEAD-06", "HELIX-4"]),
        ("guard 1", vec!["CUST-1", "CUST-2"]),
        ("guard 1", vec!["HELIX-4", "Trial HELIX-4 (SEAD-06)"]),
        ("guard 3", vec!["HELIX-4", "HELIX-4 Arm A"]),
        ("guard 3", vec!["HELIX-4", "HELIX-4 Placebo"]),
        ("guard 3", vec!["CUST-1", "CUST-1 North"]),
        ("guard 4", vec!["HELIX-4", "HELIX-4 (1)"]),
        ("guard 4", vec!["HELIX-4 (1)", "HELIX-4 (2)"]),
        ("guard 4", vec!["HELIX-4 (A)", "HELIX-4 (B)"]),
        ("guard 4", vec!["HELIX-4", "HELIX-4 (II)"]),
        ("guard 5", vec!["Trial HELIX-4 (US)", "Trial HELIX-4 (EU)"]),
        (
            "guard 5",
            vec!["Trial HELIX-4", "Trial HELIX-4 (US)", "Trial HELIX-4 (EU)"],
        ),
        ("guard 5", vec!["North CUST-1", "South CUST-1"]),
        ("guard 5", vec!["CUST-1", "North CUST-1", "South CUST-1"]),
        ("hyphen", vec!["HELIX-4", "anti-HELIX-4"]),
    ] {
        assert!(named(&names).linked().is_empty(), "{why}: {names:?}");
    }
    // An unrelated trailing name does not spoil the link of the other two.
    let v = named(&["HELIX-4", "Trial HELIX-4", "HELIX-4 Placebo"]);
    assert_eq!(
        v.linked(),
        [("HELIX-4".to_owned(), "Trial HELIX-4".to_owned())]
    );
}

#[test]
fn layer0_guard_two_respects_parts_contrasts_and_shared_documents() {
    let mut chain = named(&["HELIX-4", "Trial HELIX-4"]);
    assert_eq!(chain.linked().len(), 1);
    chain.part("HELIX-4", "Program Orchid");
    chain.part("Program Orchid", "Trial HELIX-4");
    assert!(chain.linked().is_empty(), "part-of path");

    let mut contrast = named(&["HELIX-4", "Trial HELIX-4"]);
    contrast.add(
        "note",
        "HELIX-4 differs from Trial HELIX-4.",
        "L|HELIX-4|contrasts|Trial HELIX-4",
    );
    assert!(contrast.linked().is_empty(), "contrast");

    let mut table = Vault::default();
    let body = "In 2025 HELIX-4 had mass of 11 kg and Trial HELIX-4 had mass of 17 kg.";
    table.add(
        "note",
        body,
        "M|HELIX-4|mass|stock|2025|11 kg|none|none|none|mass\n\
         M|Trial HELIX-4|mass|stock|2025|17 kg|none|none|none|mass",
    );
    assert!(table.linked().is_empty(), "two entries of one document");
}

#[test]
fn layer0_measure_and_provenance_need_one_unambiguous_reading() {
    let measures = |v: &Vault| {
        v.anchors()
            .iter()
            .filter(|c| c.relation == BridgeRelation::SameMeasure)
            .count()
    };
    let mut v = Vault::default();
    v.stock("Orla", "battery inventory", "31 kg");
    v.stock("Orla", "Battery Inventories", "37 kg");
    v.stock("Orla", "battery price", "41 kg");
    assert_eq!(measures(&v), 1);
    // The same words in another dimension are another measure.
    let mut other = Vault::default();
    other.stock("Orla", "battery inventory", "31 kg");
    other.stock("Orla", "battery inventories", "37 h");
    assert_eq!(measures(&other), 0);
    // One document that uses both labels means two things by them.
    let body = "In 2025 Orla had battery inventory of 31 kg and battery inventories of 37 kg.";
    v.add(
        "note",
        body,
        "M|Orla|battery inventory|stock|2025|31 kg|none|none|none|had\n\
         M|Orla|battery inventories|stock|2025|37 kg|none|none|none|had",
    );
    assert_eq!(measures(&v), 0);

    let provenance = |titles: &[&str], basis: &str| {
        let mut v = Vault::default();
        for (i, title) in titles.iter().enumerate() {
            v.add(title, &format!("Document {i} has no amounts."), "");
        }
        let body = format!("In 2025 Orla had mass of 31 kg ({basis}).");
        v.add(
            "note",
            &body,
            &format!("M|Orla|mass|stock|2025|31 kg|{basis}|none|none|mass"),
        );
        v.anchors()
            .iter()
            .filter(|c| c.relation == BridgeRelation::BasisIsProvenance)
            .count()
    };
    let title = "Harbor Census Bulletin";
    assert_eq!(provenance(&[title], "harbor census bulletin"), 1);
    assert_eq!(provenance(&[title, title], "harbor census bulletin"), 0);
    assert_eq!(provenance(&["Audited"], "audited"), 0);
    assert_eq!(provenance(&["Other"], "harbor census bulletin"), 0);
}

#[test]
fn layer0_only_yields_conditional_findings_and_keeps_the_hard_set() {
    let mut v = named(&["HELIX-4", "Trial HELIX-4"]);
    v.part("Annex", "Trial HELIX-4");
    v.stock("Annex", "mass", "29 kg");
    let before = v.hard();
    let r = align::apply_responses(&v.state, None, &v.texts, &[], 0.2).unwrap();
    assert_eq!(r.audit.layer0_anchors_count, 1);
    assert_eq!(r.overlay.layer0_anchors_count, 1);
    assert!(r.overlay.applied.is_empty() && r.overlay.cost0_identical);
    assert!(r.overlay.checked > 0 && !r.overlay.findings.is_empty());
    assert!(r.overlay.findings.iter().all(|f| f.assumption_cost >= 1));
    assert!(
        r.overlay
            .forks
            .iter()
            .all(|b| b.kind == pack::BundleKind::Fork)
    );
    assert_eq!(before, v.hard());
}

// ───────────────────────── Layer 1 ─────────────────────────

fn gate(m: usize, r: usize, d: usize, v: usize) -> DecoyGate {
    DecoyGate {
        candidates: m,
        accepted: r,
        decoys_issued: d,
        decoys: d,
        false_accepts: v,
        fdp_hat: align::knockoff_fdp(v, r, d, m),
        hard_decoy_audit_passed: true,
        decoy_difficulty_median: Some(0.8),
        candidate_difficulty_median: Some(0.7),
    }
}

#[test]
fn knockoff_bound_admits_small_clean_classes_and_blocks_noisy_ones() {
    for (m, r, d, v, want, admitted) in [
        (1, 1, 20, 0, 1.0 / 20.0, true),
        (3, 3, 21, 0, 1.0 / 21.0, true),
        (3, 1, 21, 0, 1.0 / 7.0, true),
        (1, 1, 4, 0, 1.0 / 4.0, false),
        (25, 25, 25, 16, 17.0 / 25.0, false),
        (1, 1, 20, 12, 13.0 / 20.0, false),
    ] {
        let g = gate(m, r, d, v);
        assert!((g.fdp_hat.unwrap() - want).abs() < 1e-12, "{g:?}");
        assert_eq!(g.admits(0.20), admitted, "{g:?}");
    }
    assert_eq!(align::knockoff_fdp(0, 0, 20, 1), Some(0.05));
    assert!(!gate(1, 0, 20, 0).admits(0.20), "nothing was accepted");
    assert_eq!(align::knockoff_fdp(0, 1, 0, 1), None);
    let easy = DecoyGate {
        hard_decoy_audit_passed: false,
        ..gate(1, 1, 20, 0)
    };
    assert!(!easy.admits(0.20));
    assert_eq!(
        [0, 1, 3, 7, 17, 20, 90].map(align::decoy_quota),
        [0, 20, 21, 21, 32, 20, 32]
    );
}

/// `real` unproven name pairs next to `sites` recorded parts of one whole.
fn decoy_vault(real: usize, sites: usize) -> Vault {
    let mut v = Vault::default();
    let mut n = 11;
    let mut state = |v: &mut Vault, name: &str, body: String| {
        n += 1;
        let raw = format!("{n} kg");
        let body = body.replace("{raw}", &raw);
        v.add(
            "note",
            &body,
            &format!("M|{name}|mass|stock|2025|{raw}|none|none|none|mass"),
        );
    };
    for (name, a, b) in [
        ("Alder", "Harbor", "Port"),
        ("Birch", "Quay", "Basin"),
        ("Cedar", "Depot", "Wharf"),
    ]
    .iter()
    .take(real)
    {
        let own = format!("{name} {a}");
        state(
            &mut v,
            &own,
            format!("For 2025 the yearly statement of {own} gives mass of {{raw}}."),
        );
        let port = format!("{name} {b}");
        state(
            &mut v,
            &port,
            format!("In 2025 port surveyors found that {port} held mass of {{raw}}."),
        );
    }
    let names = ["Elm", "Fir", "Gum", "Hazel", "Iris", "Juniper", "Kelp"];
    for name in names.iter().take(sites) {
        let site = format!("Yard {name}");
        state(
            &mut v,
            &site,
            format!("In 2025 {site} reported mass of {{raw}}."),
        );
        v.part(&site, "Coastal Division");
    }
    v
}

fn is_real(p: &MaskedPrompt) -> bool {
    p.candidates.iter().any(|c| !p.decoy_ids.contains(&c.id))
}

/// Choose the genuine passage, abstain on controls, but accept `wrong` of the controls.
fn answers(prompts: &[MaskedPrompt], mut wrong: usize) -> Vec<BridgeResponse> {
    prompts
        .iter()
        .filter(|p| p.relation == BridgeRelation::SameEntity)
        .map(|p| {
            let genuine = p.candidates.iter().find(|c| !p.decoy_ids.contains(&c.id));
            let choice = genuine.or_else(|| {
                let slip = wrong > 0;
                wrong = wrong.saturating_sub(1);
                p.candidates.first().filter(|_| slip)
            });
            BridgeResponse {
                task_id: p.task_id.clone(),
                masked_input_sha256: p.masked_input_sha256.clone(),
                candidate_id: choice.map(|c| c.id.clone()),
                proposer: "reader".into(),
                retracted: false,
            }
        })
        .collect()
}

#[test]
fn intra_vault_hard_decoys_admit_one_and_three_candidates() {
    for (real, decoys) in [(1, 20), (3, 21)] {
        let v = decoy_vault(real, 7);
        let prompts = align::propose(&v.state, None, &v.texts).unwrap();
        assert_eq!(prompts, align::propose(&v.state, None, &v.texts).unwrap());
        // I2: no digit reaches the proposer, and nothing in the input marks a control.
        for p in &prompts {
            assert_eq!(p.candidates.len(), 2);
            let shown = std::iter::once(&p.target_masked_quote)
                .chain(p.candidates.iter().map(|c| &c.masked_quote));
            for text in shown {
                assert!(!text.chars().any(char::is_numeric), "{text}");
            }
            assert!(!p.blind_input().to_string().contains("decoy"));
        }
        let genuine = |p: &&MaskedPrompt| p.relation == BridgeRelation::SameEntity && is_real(p);
        assert_eq!(prompts.iter().filter(genuine).count(), real);

        let before = v.hard();
        let clean = answers(&prompts, 0);
        let r = align::apply_responses(&v.state, None, &v.texts, &clean, 0.2).unwrap();
        let g = r.audit.gates[&BridgeRelation::SameEntity];
        assert_eq!((g.candidates, g.accepted), (real, real), "{g:?}");
        assert_eq!(
            (g.decoys_issued, g.decoys, g.false_accepts),
            (decoys, decoys, 0)
        );
        assert!((g.fdp_hat.unwrap() - 1.0 / decoys as f64).abs() < 1e-12);
        assert!(g.hard_decoy_audit_passed);
        assert!(g.decoy_difficulty_median >= g.candidate_difficulty_median);
        assert_eq!(r.overlay.applied.len(), real, "{:?}", r.overlay.blocked);
        assert!(r.overlay.findings.iter().all(|f| f.assumption_cost >= 1));
        assert!(r.overlay.cost0_identical);
        assert_eq!(before, v.hard());

        // The same class with 60% accepted controls stays blocked.
        let noisy = answers(&prompts, decoys * 3 / 5);
        let r = align::apply_responses(&v.state, None, &v.texts, &noisy, 0.2).unwrap();
        let g = r.audit.gates[&BridgeRelation::SameEntity];
        assert_eq!(g.false_accepts, decoys * 3 / 5);
        assert!(g.fdp_hat.unwrap() > 0.2);
        assert!(r.overlay.applied.is_empty() && r.overlay.blocked.len() == real);

        // Leaving out the controls does not help: the old binomial tail takes over.
        let only: Vec<_> = clean
            .into_iter()
            .filter(|a| a.candidate_id.is_some())
            .collect();
        let r = align::apply_responses(&v.state, None, &v.texts, &only, 0.2).unwrap();
        assert!(r.overlay.applied.is_empty(), "{:?}", r.overlay.applied);
    }
}

#[test]
fn hard_decoys_fail_closed_without_enough_difficult_negatives() {
    // Six recorded parts give 15 proven pairs, short of the 20 required.
    let few = decoy_vault(1, 6);
    // Here the proven pairs are plentiful but far easier than the genuine pair.
    let mut easy = decoy_vault(0, 7);
    for (name, n) in [("Alder Harbor East", 71), ("Alder Harbor West", 73)] {
        let body = format!(
            "For 2025 the yearly statement of the coastal inspection office for {name} gives mass of {n} kg."
        );
        easy.add(
            "note",
            &body,
            &format!("M|{name}|mass|stock|2025|{n} kg|none|none|none|mass"),
        );
    }
    for v in [few, easy] {
        let prompts = align::propose(&v.state, None, &v.texts).unwrap();
        let r =
            align::apply_responses(&v.state, None, &v.texts, &answers(&prompts, 0), 0.2).unwrap();
        let g = r.audit.gates[&BridgeRelation::SameEntity];
        assert_eq!((g.candidates, g.decoys_issued), (1, 0), "{g:?}");
        assert!(!g.hard_decoy_audit_passed && g.fdp_hat.is_none());
        assert!(r.overlay.applied.is_empty());
    }
}

// ───────────────────────── Rollups ─────────────────────────

fn point(n: i128) -> BoxQ {
    BoxQ::point(Rat::integer(n))
}

#[test]
fn three_state_lattice_is_sound_in_an_open_world() {
    let state = |sum, total, nonnegative, closed| {
        balance::rollup_state(point(sum), point(total), nonnegative, closed).unwrap()
    };
    assert_eq!(state(640, 640, true, false), Some(RollupState::Balanced));
    assert_eq!(
        state(641, 640, true, false),
        Some(RollupState::ViolationOverflow)
    );
    assert_eq!(
        state(600, 640, true, false),
        Some(RollupState::PartialBoundOk)
    );
    assert_eq!(
        state(600, 640, true, true),
        Some(RollupState::ViolationExact)
    );
    // An unlisted negative part could still close either gap.
    assert_eq!(state(641, 640, false, false), None);
    assert_eq!(state(600, 640, false, false), None);
}

#[test]
fn bare_counts_unify_with_one_noun_and_whole_numbers_only() {
    let unify = |units: &[&'static str], values: &[f64]| {
        balance::unify_counts(units.iter().copied(), values.iter().copied())
    };
    assert_eq!(unify(&["1", "patients"], &[40.0, 85.0]), Some("patients"));
    assert_eq!(unify(&["patients", "1", "1"], &[4.0]), Some("patients"));
    assert_eq!(unify(&["1", "patients"], &[0.85, 85.0]), None);
    assert_eq!(unify(&["1", "patients", "completers"], &[1.0]), None);
    assert_eq!(unify(&["patients", "completers"], &[1.0]), None);
    assert_eq!(unify(&["1", "1"], &[1.0]), None);
    for unit in [
        "kg", "t", "MT", "h", "USD", "SEK", "%", "‰", "bps", "p.u.", "kWh", "barrels",
    ] {
        assert!(!balance::count_noun(unit), "{unit}");
        assert_eq!(unify(&["1", unit], &[1.0]), None, "{unit}");
    }
    for unit in ["USD/t", "%", "‰", "bps", "p.u."] {
        assert!(!balance::extensive(unit), "{unit}");
    }
}

/// Parts are linked to the short trial name; the total is stated under a longer one.
fn trial(sites: &[&str], total: &str) -> Vault {
    let mut v = Vault::default();
    for (i, raw) in sites.iter().enumerate() {
        let site = format!("SITE-SEAD-{:02}", i + 1);
        v.stock(&site, "enrollment", raw);
        v.part(&site, "HELIX-4");
    }
    v.stock("Trial HELIX-4 (SEAD)", "enrollment", total);
    v
}

#[test]
fn parts_attach_through_anchors_and_bare_counts() {
    // Both readings are needed here, so the outcome is accounted for but no writer gets it.
    let r = trial(&["41", "37", "23"], "128 patients").balances();
    let [a] = r.rollups.as_slice() else {
        panic!("{:?}", r.rollups);
    };
    assert_eq!(a.licence, RollupLicence::PartOf);
    assert_eq!(a.state, RollupState::PartialBoundOk);
    assert_eq!((a.checked_legs, a.expected_legs), (3, 3));
    assert_eq!((a.sum, a.residual), (point(101), point(27)));
    assert_eq!(a.premises.len(), 2);
    assert!(r.checked > 0 && r.findings.is_empty());
    assert_eq!(r.status, conservation::Coverage::Checked);
    let r = trial(&["41", "37", "63"], "128 patients").balances();
    assert_eq!(r.rollups[0].state, RollupState::ViolationOverflow);
    assert!(r.findings.is_empty() && r.checked == 0, "{r:?}");

    // One premise reaches a writer as a fork, never as a hard conflict.
    let r = trial(
        &["41 patients", "37 patients", "63 patients"],
        "128 patients",
    )
    .balances();
    let [f] = r.findings.as_slice() else {
        panic!("{:?}", r.findings);
    };
    assert_eq!(f.assumption_cost, 1);
    assert_eq!(f.assumptions.len(), 1);
    assert!(
        f.arithmetic.ends_with("= 141 > 128 patients"),
        "{}",
        f.arithmetic
    );
    assert!(f.proof.as_ref().is_some_and(balance::LinearProof::verify));

    // A share is not a count, and another noun is not this noun.
    let r = trial(&["0.85", "37", "23"], "128 patients").balances();
    assert!(r.rollups.is_empty(), "{:?}", r.rollups);
    let r = trial(&["41 patients", "37 completers"], "128 patients").balances();
    assert_eq!((r.checked_legs, r.expected_legs), (1, 2));
}

#[test]
fn ninety_six_sites_are_summed_past_the_simplex_limit() {
    let sites: Vec<String> = (0..96)
        .map(|i| format!("{} patients", 11 + i % 7))
        .collect();
    let sites: Vec<&str> = sites.iter().map(String::as_str).collect();
    let sum: i128 = (0..96).map(|i| 11 + i % 7).sum();
    let low = trial(&sites, &format!("{} patients", sum + 13)).balances();
    assert_eq!((low.checked_legs, low.expected_legs), (96, 96));
    assert_eq!(low.rollups[0].state, RollupState::PartialBoundOk);
    assert_eq!(low.rollups[0].residual, point(13));
    assert!(low.findings.is_empty());
    let high = trial(&sites, &format!("{} patients", sum - 13)).balances();
    assert_eq!(high.rollups[0].state, RollupState::ViolationOverflow);
    assert_eq!(high.findings.len(), 1);
}

fn vouchers(amounts: &[(&str, u32)], total: u32, note: &str) -> Vault {
    let mut v = Vault::default();
    for (key, n) in amounts {
        let raw = format!("{n} kg");
        let body = format!("Voucher {key}: in 2025 Orla Freight shipped mass of {raw}.");
        v.amount(&format!("Voucher {key}"), &body, &raw);
    }
    let raw = format!("{total} kg");
    let body = format!("In 2025 Orla Freight shipped a total mass of {raw}{note}.");
    v.amount("Annual abstract", &body, &raw);
    v
}

fn only(r: &balance::Report) -> &balance::RollupAccount {
    let [a] = r.rollups.as_slice() else {
        panic!("{:?}", r.rollups);
    };
    a
}

#[test]
fn record_keys_license_a_rollup_and_report_missing_legs() {
    let three = [("INV-001", 113), ("INV-002", 127), ("INV-003", 131)];
    let r = vouchers(&three, 517, "").balances();
    let a = only(&r);
    assert_eq!(a.licence, RollupLicence::RecordKeys);
    assert_eq!(a.state, RollupState::PartialBoundOk);
    assert_eq!((r.checked_legs, r.expected_legs), (3, 3));
    assert_eq!(a.residual.mid().unwrap(), Rat::integer(146));
    assert!(r.findings.is_empty() && !a.closed);
    assert!(r.residuals.iter().any(|s| s.arithmetic.starts_with("3/3")));

    // The summary names a fourth record that no document supplies.
    let listed = " from INV-001, INV-002, INV-003 and INV-004";
    let r = vouchers(&three, 517, listed).balances();
    assert_eq!((r.checked_legs, r.expected_legs), (3, 4));
    assert_eq!(only(&r).state, RollupState::PartialBoundOk);
    assert!(r.findings.is_empty());

    // Free-text mentions of keys in a summary never prove a closed world (open-world safety).
    let closed = " from INV-001, INV-002 and INV-003";
    let r = vouchers(&three, 517, closed).balances();
    assert_eq!(only(&r).state, RollupState::PartialBoundOk);
    assert!(!only(&r).closed && r.findings.is_empty());
    assert_eq!((r.checked_legs, r.expected_legs), (3, 3));

    let r = vouchers(&three, 317, "").balances();
    assert_eq!(only(&r).state, RollupState::ViolationOverflow);
    assert_eq!(r.findings.len(), 1);
    assert!(r.findings.iter().all(|f| f.assumption_cost == 1));
    assert_eq!(
        only(&vouchers(&three, 371, "").balances()).state,
        RollupState::Balanced
    );
}

#[test]
fn a_revised_copy_of_one_record_is_one_leg() {
    let copies = [("INV-007", 113), ("INV-007-R1", 119), ("INV-008", 127)];
    let r = vouchers(&copies, 317, "").balances();
    let a = only(&r);
    assert_eq!(a.record_keys, ["inv-7", "inv-8"]);
    assert_eq!(a.checked_legs, 2);
    // Counting both copies would give 359 kg and a false overflow.
    assert_eq!(a.state, RollupState::PartialBoundOk);
    assert!(r.findings.is_empty());
}

#[test]
fn repeated_reports_are_never_summed() {
    let press = |titles: [&str; 2], figures: [&str; 2], total: &str| {
        let mut v = Vault::default();
        for (title, raw) in titles.iter().zip(figures) {
            let body = format!("{title} says that in 2025 Orla Freight shipped mass of {raw}.");
            v.amount(title, &body, raw);
        }
        let body = format!("In 2025 Orla Freight shipped a total mass of {total}.");
        v.amount("Annual abstract", &body, total);
        v.balances()
    };
    // No record key at all, even when the two figures happen to add up to the total.
    for total in ["113 kg", "226 kg", "200 kg"] {
        let r = press(
            ["Morning Post", "Evening Post"],
            ["113 kg", "113 kg"],
            total,
        );
        assert!(r.rollups.is_empty(), "{total}: {:?}", r.rollups);
    }
    // Article numbers next to a repeated total are not vouchers.
    let r = press(["ART-1001", "ART-1002"], ["113 kg", "113 kg"], "113 kg");
    assert!(r.rollups.is_empty(), "{:?}", r.rollups);
    // An article number in the title only, with one figure repeated by all.
    let mut v = Vault::default();
    for (title, paper) in [("ART-1001", "Morning"), ("ART-1002", "Evening")] {
        let body =
            format!("The {paper} Post says that in 2025 Orla Freight shipped mass of 113 kg.");
        v.amount(title, &body, "113 kg");
    }
    let body = "In 2025 Orla Freight shipped a total mass of 151 kg.";
    v.amount("Annual abstract", body, "151 kg");
    assert!(v.balances().rollups.is_empty());
}

// ───────────────────────── Adversarial Review Regressions ─────────────────────────

#[test]
fn review_regressions_knockoff_omission_heit_guards_reciprocal_and_provenance() {
    // P0-2 & Fable P1-6: Omitting real candidates cannot shrink M, and omitting decoys blocks admission.
    let v = decoy_vault(3, 7);
    let prompts = align::propose(&v.state, None, &v.texts).unwrap();
    let full = answers(&prompts, 0);
    // Keep all decoys but answer only 1 of 3 real candidates: M must remain 3, not shrink to 1.
    let mut dropped_real = Vec::new();
    let mut kept_real = 0usize;
    for ans in &full {
        let p = prompts.iter().find(|x| x.task_id == ans.task_id).unwrap();
        if is_real(p) {
            if kept_real == 0 {
                dropped_real.push(ans.clone());
                kept_real += 1;
            }
        } else {
            dropped_real.push(ans.clone());
        }
    }
    let r = align::apply_responses(&v.state, None, &v.texts, &dropped_real, 0.2).unwrap();
    let g = r.audit.gates[&BridgeRelation::SameEntity];
    assert_eq!(g.candidates, 3, "M must count all issued real tasks: {g:?}");
    assert_eq!(g.accepted, 1);

    // Keep all 3 real candidates, omit half of the hard decoys: must NOT be admitted!
    let mut dropped_decoys = Vec::new();
    let mut kept_decoys = 0usize;
    for ans in &full {
        let p = prompts.iter().find(|x| x.task_id == ans.task_id).unwrap();
        if is_real(p) {
            dropped_decoys.push(ans.clone());
        } else if kept_decoys < 10 {
            dropped_decoys.push(ans.clone());
            kept_decoys += 1;
        }
    }
    let r2 = align::apply_responses(&v.state, None, &v.texts, &dropped_decoys, 0.2).unwrap();
    let g2 = r2.audit.gates[&BridgeRelation::SameEntity];
    assert!(g2.decoys > 0 && g2.decoys < g2.decoys_issued, "{g2:?}");
    assert_eq!(g2.decoys_issued, 21);
    assert!(
        !g2.admits(0.20),
        "partial decoy answers must fail closed: {g2:?}"
    );
    assert!(r2.overlay.applied.is_empty());

    // P1-16 & Fable P1-8: Full alphanumeric code (BR-100A != BR-100B) and scope/arm/region veto.
    assert_ne!(
        align::high_entropy_tokens("BR-100A"),
        align::high_entropy_tokens("BR-100B")
    );
    for names in [
        vec!["ABCD-4", "ABCD-4 (Europe)"],
        vec!["ABCD-4", "ABCD-4 (Placebo)"],
        vec!["ABCD-4", "ABCD-4 (Control)"],
        vec!["ABCD-4", "ABCD-4 (Subsidiary)"],
        vec!["ABCD-4", "ABCD-4 (US)"],
        vec!["ABCD-4", "Non ABCD-4"],
        vec!["ABCD-4", "Ex ABCD-4"],
        vec!["ABCD-4", "Placebo ABCD-4"],
        vec!["BR-100A", "BR-100B"],
    ] {
        assert!(named(&names).linked().is_empty(), "{names:?}");
    }

    // P1-17 & Fable P1-9: Reciprocal metrics must NOT merge via unordered word sets.
    let mut recip = Vault::default();
    recip.add(
        "d1",
        "In 2025 Orla had debt to equity of 2.0.",
        "M|Orla|debt to equity|intensive|2025|2.0|none|none|none|had",
    );
    recip.add(
        "d2",
        "In 2025 Orla had equity to debt of 0.5.",
        "M|Orla|equity to debt|intensive|2025|0.5|none|none|none|had",
    );
    assert!(
        recip
            .anchors()
            .iter()
            .all(|c| c.relation != BridgeRelation::SameMeasure)
    );

    // P1-18: Embedded standard code in Doc 1's title must NOT strip basis from unrelated Doc 2.
    let mut prov = Vault::default();
    prov.add(
        "Acme IFRS-16 Lease Impact Analysis",
        "Background note without measurements.",
        "",
    );
    prov.add(
        "Q4 Filing",
        "In 2025 Acme reported lease liability of $500M under IFRS-16.",
        "M|Acme|lease liability|stock|2025|$500M|IFRS-16|none|none|liability",
    );
    assert!(
        prov.anchors()
            .iter()
            .all(|c| c.relation != BridgeRelation::BasisIsProvenance)
    );
}

#[test]
fn review_regressions_record_plan_partof_i1_and_count_noun_guards() {
    // P0-3a & Fable P1-5: Filename-only restatements never sum into a RecordKeys rollup.
    let mut restate = Vault::default();
    restate.amount(
        "note-1",
        "In 2025 Orla Freight shipped mass of 480 kg.",
        "480 kg",
    );
    restate.amount(
        "note-2",
        "In 2025 Orla Freight shipped mass of 510 kg.",
        "510 kg",
    );
    restate.amount(
        "overview",
        "In 2025 Orla Freight shipped total mass of 600 kg.",
        "600 kg",
    );
    assert!(restate.balances().rollups.is_empty());

    // P0-3b: Subtotal doc with a voucher key (`Subtotal (VCH-03)`) must NEVER enter `records`.
    let mut sub = Vault::default();
    sub.amount(
        "VCH-01",
        "VCH-01: in 2025 Orla Freight shipped mass of 40 kg.",
        "40 kg",
    );
    sub.amount(
        "VCH-02",
        "VCH-02: in 2025 Orla Freight shipped mass of 50 kg.",
        "50 kg",
    );
    sub.amount(
        "VCH-03",
        "Subtotal (VCH-03): in 2025 Orla Freight shipped mass of 90 kg.",
        "90 kg",
    );
    sub.amount(
        "Annual",
        "In 2025 Orla Freight shipped total mass of 100 kg.",
        "100 kg",
    );
    assert!(sub.balances().findings.is_empty(), "{:?}", sub.balances());

    // P0-3c: Zero-padded duplicate voucher (`INV-001` vs `INV-1`) deduplicates to 1 leg.
    let mut zp = Vault::default();
    zp.amount(
        "a",
        "INV-001: in 2025 Orla Freight shipped mass of 40 kg.",
        "40 kg",
    );
    zp.amount(
        "b",
        "INV-1: in 2025 Orla Freight shipped mass of 40 kg.",
        "40 kg",
    );
    zp.amount(
        "c",
        "INV-2: in 2025 Orla Freight shipped mass of 15 kg.",
        "15 kg",
    );
    zp.amount(
        "sum",
        "In 2025 Orla Freight shipped total mass of 60 kg.",
        "60 kg",
    );
    let bzp = zp.balances();
    assert_eq!(bzp.rollups.len(), 1);
    assert_eq!(bzp.rollups[0].checked_legs, 2);
    assert_eq!(bzp.rollups[0].state, RollupState::PartialBoundOk);
    assert!(bzp.findings.is_empty());

    // P0-3d: Identical-figure unlisted restatements (`SEC-101` $95M, `SEC-102` $95M) refused.
    let mut same_fig = Vault::default();
    same_fig.amount(
        "a",
        "Per SEC-101, in 2025 Orla Freight shipped mass of 95 kg.",
        "95 kg",
    );
    same_fig.amount(
        "b",
        "Per SEC-102, in 2025 Orla Freight shipped mass of 95 kg.",
        "95 kg",
    );
    same_fig.amount(
        "sum",
        "In 2025 Orla Freight shipped total mass of 100 kg.",
        "100 kg",
    );
    assert!(same_fig.balances().rollups.is_empty());

    // P0-4: Open-world example list (`included INV-1 and INV-2, among others`) -> PartialBoundOk.
    let mut ow = Vault::default();
    ow.amount(
        "a",
        "INV-1: in 2025 Orla Freight shipped mass of 20 kg.",
        "20 kg",
    );
    ow.amount(
        "b",
        "INV-2: in 2025 Orla Freight shipped mass of 25 kg.",
        "25 kg",
    );
    ow.amount(
        "sum",
        "In 2025 Orla Freight shipped total mass of 100 kg; major vouchers included INV-1 and INV-2, among others.",
        "100 kg",
    );
    let bow = ow.balances();
    assert_eq!(bow.rollups[0].state, RollupState::PartialBoundOk);
    assert!(bow.findings.is_empty());

    // P0-5 & Fable P0-3 (I1): HEIT merge on PartOf `l.src` MUST carry assumption_cost >= 1.
    let mut i1 = Vault::default();
    i1.stock("Program", "capacity", "103 MW");
    i1.stock("UNIT-7", "capacity", "127 MW");
    i1.part("Turbine UNIT-7", "Program");
    let bi1 = i1.balances();
    assert_eq!(bi1.findings.len(), 1, "{bi1:?}");
    assert_eq!(bi1.findings[0].assumption_cost, 1, "{:?}", bi1.findings[0]);
    assert!(
        bi1.findings[0]
            .assumptions
            .iter()
            .any(|a| a.contains("Turbine UNIT-7")),
        "{:?}",
        bi1.findings[0].assumptions
    );

    // P1-19 & Fable P1-4: Scale words and continuous symbols are NOT count nouns;
    // 33 parts × 12 MWp vs 383 MWp must produce 0 Cost-0 overflow findings.
    for u in [
        "million",
        "thousand",
        "billion",
        "hundred",
        "dozen",
        "MWp",
        "MWe",
        "kVA",
        "mAh",
        "MMBtu",
        "boe",
        "kilometers",
    ] {
        assert!(!balance::count_noun(u), "{u} must not be count_noun");
    }
    let mut mwp = Vault::default();
    for idx in 0..33 {
        let name = format!("Array{idx}");
        mwp.stock(&name, "rating", "12 MWp");
        mwp.part(&name, "Solar Park");
    }
    mwp.stock("Solar Park", "rating", "383 MWp");
    let bmwp = mwp.balances();
    assert!(
        bmwp.findings.iter().all(|f| f.assumption_cost > 0),
        "rounding-explainable MWp sum must never emit Cost-0 finding: {:?}",
        bmwp.findings
    );

    // P1-19b: Width-1 range `[100, 101]` must NOT collapse to midpoint 100.5.
    let mut rng = Vault::default();
    rng.stock("NodeA", "servers", "100 to 101 servers");
    rng.part("NodeA", "Cluster");
    rng.stock("NodeB", "servers", "50 servers");
    rng.part("NodeB", "Cluster");
    rng.stock("Cluster", "servers", "150 servers");
    assert!(rng.balances().findings.is_empty());

    // P1-19c: Negative total must NOT fire open-world ViolationOverflow.
    let mut neg = Vault::default();
    neg.add(
        "v1",
        "VCH-1: in 2025 Acme net income was $30M.",
        "M|Acme|net income|flow|2025|$30M|none|none|none|income",
    );
    neg.add(
        "v2",
        "VCH-2: in 2025 Acme net income was $40M.",
        "M|Acme|net income|flow|2025|$40M|none|none|none|income",
    );
    neg.add(
        "sum",
        "In 2025 Acme total net income was -$50M.",
        "M|Acme|total net income|flow|2025|-$50M|none|none|none|income",
    );
    assert!(neg.balances().findings.is_empty());
}

//! Equalizing-Lens disjoint dealer (`onto deal`) contract tests.
#![forbid(unsafe_code)]

use onto_core::{
    deal::{self, DealRequest, Stratum},
    extract,
    model::*,
    state,
    store::sha256_hex,
    text,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct MiniVault {
    state: State,
    texts: BTreeMap<SourceId, String>,
}

impl MiniVault {
    fn add_doc(&mut self, id: &str, title: &str, body: &str, records: &str) {
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
            id: SourceId(id.into()),
            origin: Origin::File,
            uri: format!("file:///{id}.md"),
            title: title.into(),
            published: None,
            retrieved_at: Ts(1),
            raw_sha256: hash.clone(),
            text_sha256: hash,
            extractor: "test".into(),
            supersedes: None,
        };
        let (facts, bad) = extract::parse_lines(records, &text::sentences(body), &src, body, id);
        assert!(bad.is_empty(), "{id}: {bad:?}");
        self.texts.insert(src.id.clone(), body.into());
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        state::apply(
            &mut self.state,
            &Batch {
                v: LEDGER_VERSION,
                id: BatchId(format!("b_{id}")),
                at: Ts(1),
                actor: Actor::Human,
                events,
            },
        )
        .unwrap();
    }
}

fn sample_vault(prefix: &str) -> MiniVault {
    let mut v = MiniVault::default();
    let docs = [
        (
            "01",
            "Thermal table",
            "| Kiln Alpha 2025 | 78% | baseline reading |",
            "C|1|asserted|unknown|Kiln Alpha 2025 baseline reading 78 percent.\nM|Kiln Alpha|efficiency|intensive|2025|78%|none|none|none|reading",
        ),
        (
            "02",
            "Field inspection",
            "- Crew log 2025: Kiln Alpha efficiency dropped to 61% during humid shift change.\n",
            "C|1|asserted|unknown|- Crew log 2025: Kiln Alpha efficiency dropped to 61% during humid shift change.\nM|Kiln Alpha|efficiency|intensive|2025|61%|none|none|none|dropped",
        ),
        (
            "03",
            "Permit gate",
            "Expansion requires municipal discharge approval before summer peak.",
            "C|1|asserted|unknown|Expansion requires municipal discharge approval before summer peak.\nH|all|expansion|startup|if municipal discharge approval",
        ),
        (
            "04",
            "Marine acoustics",
            "Harbor buoy hydrophones detect ferry propeller cavitation at 420 Hz near Pier Nine.",
            "C|1|asserted|unknown|Harbor buoy hydrophones detect ferry propeller cavitation at 420 Hz near Pier Nine.",
        ),
        (
            "05",
            "Orchard irrigation",
            "Drip emitters clog whenever borehole calcium exceeds 180 mg/L after dry winters.",
            "C|1|asserted|unknown|Drip emitters clog whenever borehole calcium exceeds 180 mg/L after dry winters.",
        ),
        (
            "06",
            "Cold storage",
            "Dock doors left ajar during pallet staging leak 14 kW of chilled air per bay.",
            "C|1|asserted|unknown|Dock doors left ajar during pallet staging leak 14 kW of chilled air per bay.",
        ),
        (
            "07",
            "Textile dyeing",
            "Salt baths retain residual indigo that stains pale linen lots if rinse water stays below 45 C.",
            "C|1|asserted|unknown|Salt baths retain residual indigo that stains pale linen lots if rinse water stays below 45 C.",
        ),
        (
            "08",
            "Rail braking",
            "Regenerative braking spikes overhead catenary voltage above 1650 V on steep grades.",
            "C|1|asserted|unknown|Regenerative braking spikes overhead catenary voltage above 1650 V on steep grades.",
        ),
    ];
    for (num, title, body, records) in docs {
        v.add_doc(&format!("{prefix}{num}"), title, body, records);
    }
    v
}

#[test]
fn equalize_quote_flattens_tables_headings_and_bullets() {
    let table = "### KPI\n| Metric | Value |\n| --- | ---: |\n| Yield | 91.4% |\n";
    let flat = deal::equalize_quote(table);
    assert!(!flat.contains('|'), "{flat}");
    assert!(!flat.contains("###"), "{flat}");
    assert!(flat.contains("Yield") && flat.contains("91.4%"), "{flat}");

    let bullet = "> - Field aside: valve sticks at 40 C.\n";
    let flat_b = deal::equalize_quote(bullet);
    assert_eq!(flat_b, "Field aside: valve sticks at 40 C.");
}

#[test]
fn deal_produces_disjoint_blind_hands_without_metadata_leaks() {
    let v = sample_vault("doc");
    let out = deal::deal(
        &v.state,
        &v.texts,
        DealRequest {
            scope: None,
            hands: 3,
            per_hand: 2,
            seed: "seed-alpha",
            equalize_format: true,
        },
    )
    .unwrap();
    assert!(out.deck.disjoint);
    assert_eq!(out.deck.dealt_total, 6);
    assert_eq!(out.deck.shortfall, 0);
    assert_eq!(out.deck.hands.len(), 3);
    assert!(out.key.pool_sizes.friction >= 2, "{:?}", out.key.pool_sizes);
    assert!(
        out.key.pool_sizes.remote_cluster >= 4,
        "{:?}",
        out.key.pool_sizes
    );

    // Every dealt card must be unique across all hands (strict disjointness).
    let mut seen_texts = BTreeSet::new();
    for h in &out.deck.hands {
        assert_eq!(h.cards.len(), 2);
        for c in &h.cards {
            assert!(
                seen_texts.insert(c.text.clone()),
                "duplicate card: {}",
                c.text
            );
            assert!(!c.text.contains('|'), "table pipe leaked: {}", c.text);
        }
    }

    // Blind deck JSON and plain text must contain ZERO stratum names, statement IDs, or source titles.
    let blind_json = serde_json::to_string(&out.deck).unwrap();
    let blind_plain = out.deck.render_plain();
    for forbidden in [
        "friction",
        "remote_cluster",
        "rare_motif",
        "statement_id",
        "source_title",
        "Thermal table",
        "Field inspection",
        "Permit gate",
        "doc01",
        "doc02",
    ] {
        assert!(
            !blind_json.contains(forbidden),
            "leak {forbidden} in {blind_json}"
        );
        assert!(
            !blind_plain.contains(forbidden),
            "leak {forbidden} in {blind_plain}"
        );
    }

    // Key file preserves full audit mapping for every dealt card.
    assert_eq!(out.key.entries.len(), 6);
    assert!(
        out.key
            .entries
            .iter()
            .any(|e| e.stratum == Stratum::Friction)
    );
    assert!(
        out.key
            .entries
            .iter()
            .any(|e| e.stratum == Stratum::RemoteCluster)
    );
}

#[test]
fn deal_is_invariant_to_statement_and_source_id_renaming() {
    let v1 = sample_vault("aaa");
    let v2 = sample_vault("zzz");
    let d1 = deal::deal(
        &v1.state,
        &v1.texts,
        DealRequest {
            scope: None,
            hands: 3,
            per_hand: 2,
            seed: "fixed-seed",
            equalize_format: true,
        },
    )
    .unwrap();
    let d2 = deal::deal(
        &v2.state,
        &v2.texts,
        DealRequest {
            scope: None,
            hands: 3,
            per_hand: 2,
            seed: "fixed-seed",
            equalize_format: true,
        },
    )
    .unwrap();
    assert_eq!(d1.deck, d2.deck);

    // A different seed produces a different permutation.
    let d3 = deal::deal(
        &v1.state,
        &v1.texts,
        DealRequest {
            scope: None,
            hands: 3,
            per_hand: 2,
            seed: "different-seed",
            equalize_format: true,
        },
    )
    .unwrap();
    assert_ne!(d1.deck.hands, d3.deck.hands);
}

#[test]
fn review_regressions_deal_per_hand_balance_edge_syntax_and_bounds() {
    // Fable P2: equalize_quote preserves comparisons, negative numbers, P(A|B), and strips bold.
    assert_eq!(deal::equalize_quote("> 90% uptime"), "> 90% uptime");
    assert_eq!(deal::equalize_quote("- 2.1 pp change"), "- 2.1 pp change");
    assert_eq!(
        deal::equalize_quote("Conditional **P(A|B)** = 0.42"),
        "Conditional P(A|B) = 0.42"
    );

    // P1-20 & Fable P1-10: `--hands 4` with empty RareMotif must balance Friction + RemoteCluster
    // inside EVERY hand (never segregating hands 1&3 vs 2&4).
    let mut v = MiniVault::default();
    for i in 0..8 {
        let body = format!("System {i} requires regulator permit {i} before launch.");
        v.add_doc(
            &format!("f{i}"),
            &format!("Permit {i}"),
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nH|all|system{i}|launch{i}|if regulator permit {i}"
            ),
        );
    }
    for i in 0..8 {
        let body = format!(
            "Independent field log {i} measured valve drift at {} C.",
            20 + i
        );
        v.add_doc(
            &format!("r{i}"),
            &format!("Field {i}"),
            &body,
            &format!("C|1|asserted|unknown|{body}"),
        );
    }
    let out = deal::deal(
        &v.state,
        &v.texts,
        DealRequest {
            scope: None,
            hands: 4,
            per_hand: 4,
            seed: "bal-seed",
            equalize_format: true,
        },
    )
    .unwrap();
    assert_eq!(out.key.pool_sizes.rare_motif, 0);
    for hand_num in 1..=4 {
        let f_cnt = out
            .key
            .entries
            .iter()
            .filter(|e| e.hand == hand_num && e.stratum == Stratum::Friction)
            .count();
        let r_cnt = out
            .key
            .entries
            .iter()
            .filter(|e| e.hand == hand_num && e.stratum == Stratum::RemoteCluster)
            .count();
        assert_eq!(
            (f_cnt, r_cnt),
            (2, 2),
            "hand {hand_num} segregated: {f_cnt}F/{r_cnt}R"
        );
    }

    // Overflow / giant hands returns clean Err without panicking.
    assert!(
        deal::deal(
            &v.state,
            &v.texts,
            DealRequest {
                scope: None,
                hands: usize::MAX,
                per_hand: 2,
                seed: "s",
                equalize_format: true,
            },
        )
        .is_err()
    );
}

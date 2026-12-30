//! Wave 2 verification suite: V12 Vantage Delta-Gate, V13 Unified 3-Arm E-Process
//! with SynchronousFamily exact finite-sample FDR and 8-doc small-vault yield, and
//! D2 Core bitemporal State::at(k, v) with StockPoint/FlowInterval discipline.
#![forbid(unsafe_code)]

use onto_core::{
    align::{self, BridgeRelation, BridgeResponse},
    extract,
    kernel::{
        Checked, Rat, Stop,
        evalue_align::{
            Calibration, SyncBlock, SyncBlockStep, SynchronousDesign, SynchronousFamily,
            UnifiedEProcess,
        },
    },
    model::*,
    state::{self, TemporalKind, TemporalQuery, check_temporal_query, temporal_kind},
    store::sha256_hex,
    text,
    vantage::{self, DraftFindingKind, VantageRequest},
    worlds::Threshold,
};
use std::collections::{BTreeMap, BTreeSet};

const I: fn(i128) -> Rat = Rat::integer;

fn sync_design(candidates: &[u32], blocks: u16, alpha: Rat) -> SynchronousDesign {
    SynchronousDesign {
        family: 1,
        definition: [42; 32],
        policy: 6,
        calibration: Calibration::Conditional {
            null_id: 7,
            exchangeable: true,
            authoritative_prefix: true,
        },
        alpha,
        candidates: candidates.to_vec(),
        discovery: BTreeSet::from([0]),
        blocks: (1..=blocks)
            .map(|b| SyncBlock {
                block_id: b,
                origins: vec![u32::from(b)],
                include: true,
            })
            .collect(),
    }
}

fn sync_step(block_id: u16, signs: &[(u32, i8)]) -> SyncBlockStep {
    let mut scores = BTreeMap::new();
    for &(cid, s) in signs {
        scores.insert(cid, [I(i128::from(s)), I(0)]);
    }
    SyncBlockStep {
        block_id,
        definition: [42; 32],
        origins: vec![u32::from(block_id)],
        control_origins: vec![u32::from(block_id)],
        scores,
        post_selected: false,
    }
}

// ───────────────────────── V13: Unified 3-Arm Supermartingale & Exact FDR ─────────────────────────

#[test]
fn v13_unified_eprocess_exact_thresholds_ties_recovery_and_40_trial_no_overflow() -> Checked<()> {
    // 1. m=1 at alpha=0.10: W=4, L=0 => 23697/2048 ≈ 11.571 >= 10.
    let mut p = UnifiedEProcess::initial(Rat::new(1, 10)?)?;
    for t in 1..=4_u16 {
        p = p.step(t, 1, true, 1)?;
    }
    assert_eq!(p.e(), Rat::new(23_697, 2_048)?);
    assert!(p.e().cmp_checked(I(10))?.is_ge());
    assert_eq!(p.first_crossing(), Some(4));

    // 2. Ties preserve wealth exactly (×1) with zero power penalty.
    let before_tie = p.e();
    let after_tie = p.step(5, 0, true, 1)?;
    assert_eq!(after_tie.e(), before_tie);
    assert_eq!(after_tie.ties(), 1);

    // 3. m=2 at alpha=0.10 (cutoff 20): W=5, L=0 => 182517/8192 ≈ 22.280 >= 20.
    let p5 = p.step(5, 1, true, 1)?;
    assert_eq!(p5.e(), Rat::new(182_517, 8_192)?);
    assert!(p5.e().cmp_checked(I(20))?.is_ge());

    // 4. m=4 at alpha=0.10 (cutoff 40): W=6, L=0 => 1419657/32768 ≈ 43.324 >= 40.
    let p6 = p5.step(6, 1, true, 1)?;
    assert_eq!(p6.e(), Rat::new(1_419_657, 32_768)?);
    assert!(p6.e().cmp_checked(I(40))?.is_ge());

    // 5. Recovery after a loss: W=11, L=1 => arms[0]=0, arms[1]+arms[2] > 10!
    let mut rec = UnifiedEProcess::initial(Rat::new(1, 10)?)?;
    rec = rec.step(1, -1, true, 1)?;
    assert_eq!(rec.arms()[0], Rat::ZERO);
    for t in 2..=12_u16 {
        rec = rec.step(t, 1, true, 1)?;
    }
    assert_eq!((rec.wins(), rec.losses()), (11, 1));
    assert!(
        rec.e().cmp_checked(I(10))?.is_gt(),
        "expected recovery > 10, got {}",
        rec.e()
    );
    assert_eq!(rec.first_crossing(), Some(12));

    // 6. Zero i128 overflow across all 40 consecutive wins, even when compared against
    //    high-denominator e-BH cutoffs (t=40, m=16, alpha=3/20 & alpha=27/10^13).
    let mut max40 = UnifiedEProcess::initial(Rat::new(1, 10)?)?;
    for t in 1..=40_u16 {
        max40 = max40.step(t, 1, true, 1)?;
    }
    assert_eq!(max40.eligible(), 40);
    assert!(max40.e().d > 0 && max40.e().n > 0);
    assert!(max40.e().cmp_checked(Rat::new(320, 27)?)?.is_gt());
    // 5/8 * 2^40 ≈ 6.87e11 lies strictly between 16e12/27 (≈ 5.93e11) and 160e12/27 (≈ 5.93e12);
    // exact continued-fraction comparison must succeed with zero i128 overflow.
    assert!(
        max40
            .e()
            .cmp_checked(Rat::new(16_000_000_000_000, 27)?)?
            .is_gt()
    );
    assert!(
        max40
            .e()
            .cmp_checked(Rat::new(160_000_000_000_000, 27)?)?
            .is_lt()
    );
    // 41st step hits deterministic Stop::Limit.
    assert_eq!(max40.step(41, 1, true, 1), Err(Stop::Limit));
    Ok(())
}

#[test]
fn v13_exact_finite_sample_fdr_enumeration_independent_and_fully_correlated() -> Checked<()> {
    let alpha = Rat::new(1, 10)?;

    // A. Single candidate (m=1) over all 2^10 = 1024 exact symmetric null paths:
    //    both optional-stopping expectation E[E_tau] == 1 and anytime FWER <= 0.10.
    let mut stopped_e_sum = Rat::ZERO;
    let mut anytime_rejections = 0_i128;
    let mut fixed_rejections = 0_i128;
    for path in 0..1024_u32 {
        let mut fam = SynchronousFamily::freeze(sync_design(&[1], 10, alpha))?;
        let mut stopped = false;
        for b in 1..=10_u16 {
            let sign = if path & (1 << (b - 1)) != 0 { 1 } else { -1 };
            fam.advance_block(sync_step(b, &[(1, sign)]))?;
            if !stopped && fam.evidence(1)?.first_crossing().is_some() {
                stopped_e_sum = stopped_e_sum.add(fam.evidence(1)?.e())?;
                anytime_rejections += 1;
                stopped = true;
            }
        }
        if !stopped {
            stopped_e_sum = stopped_e_sum.add(fam.evidence(1)?.e())?;
        }
        if !fam.select_ebh()?.is_empty() {
            fixed_rejections += 1;
        }
    }
    assert_eq!(
        stopped_e_sum,
        I(1024),
        "exact martingale optional-stopping expectation must equal 1"
    );
    assert!(
        Rat::new(anytime_rejections, 1024)?
            .cmp_checked(alpha)?
            .is_le()
    );
    assert!(
        Rat::new(fixed_rejections, 1024)?
            .cmp_checked(alpha)?
            .is_le()
    );

    // B. Multi-candidate (m=3: 2 nulls + 1 strong signal) under 100% CORRELATED null stream
    //    (both nulls share the exact same coin flip path — worst-case positive dependence
    //    that breaks naive independence assumptions!). Exact FDR over all 2^6 = 64 paths <= 0.10.
    let mut fdp_sum_corr = Rat::ZERO;
    for path in 0..64_u32 {
        let mut fam = SynchronousFamily::freeze(sync_design(&[1, 2, 3], 6, alpha))?;
        for b in 1..=6_u16 {
            let null_sign = if path & (1 << (b - 1)) != 0 { 1 } else { -1 };
            // Candidates 1 & 2 are 100% correlated nulls; candidate 3 is a true signal (+1).
            fam.advance_block(sync_step(b, &[(1, null_sign), (2, null_sign), (3, 1)]))?;
        }
        let sel = fam.select_ebh()?;
        if !sel.is_empty() {
            let false_disc = sel.iter().filter(|&&id| id != 3).count() as i128;
            fdp_sum_corr = fdp_sum_corr.add(Rat::new(false_disc, sel.len() as i128)?)?;
        }
    }
    let fdr_corr = fdp_sum_corr.div(I(64))?;
    assert!(
        fdr_corr.cmp_checked(alpha)?.is_le(),
        "correlated e-BH FDR {fdr_corr} exceeded alpha={alpha}"
    );

    // C. Multi-candidate (m=2 all-null) under INDEPENDENT null streams (all 2^4 * 2^4 = 256 pairs):
    //    exact FDR <= 0.10.
    let mut fdp_sum_indep = Rat::ZERO;
    for p1 in 0..16_u32 {
        for p2 in 0..16_u32 {
            let mut fam = SynchronousFamily::freeze(sync_design(&[1, 2], 4, alpha))?;
            for b in 1..=4_u16 {
                let s1 = if p1 & (1 << (b - 1)) != 0 { 1 } else { -1 };
                let s2 = if p2 & (1 << (b - 1)) != 0 { 1 } else { -1 };
                fam.advance_block(sync_step(b, &[(1, s1), (2, s2)]))?;
            }
            let sel = fam.select_ebh()?;
            if !sel.is_empty() {
                fdp_sum_indep = fdp_sum_indep.add(Rat::ONE)?;
            }
        }
    }
    let fdr_indep = fdp_sum_indep.div(I(256))?;
    assert!(
        fdr_indep.cmp_checked(alpha)?.is_le(),
        "independent e-BH FDR {fdr_indep} exceeded alpha={alpha}"
    );

    // D. Structural safety: reject discovery/test reuse, cross-block origin reuse, post-selection.
    let mut bad_reuse = sync_design(&[1, 2], 2, alpha);
    bad_reuse.blocks[1].origins = vec![1];
    assert!(matches!(
        SynchronousFamily::freeze(bad_reuse),
        Err(Stop::ReusedOrigin)
    ));
    let mut bad_disc = sync_design(&[1], 2, alpha);
    bad_disc.discovery.insert(1);
    assert!(matches!(
        SynchronousFamily::freeze(bad_disc),
        Err(Stop::ReusedOrigin)
    ));
    let mut fam = SynchronousFamily::freeze(sync_design(&[1], 2, alpha))?;
    let mut bad_step = sync_step(1, &[(1, 1)]);
    bad_step.post_selected = true;
    assert_eq!(fam.advance_block(bad_step), Err(Stop::NonExchangeable));
    assert!(fam.prefix().is_empty());
    Ok(())
}

// ───────────────────────── V5-SmallVault: 8-Doc Positive Yield ─────────────────────────

#[derive(Default)]
struct MiniVault {
    state: State,
    texts: BTreeMap<SourceId, String>,
}

impl MiniVault {
    fn add(&mut self, id: &str, body: &str, reply: &str) {
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
            id: SourceId(id.into()),
            origin: Origin::File,
            uri: format!("file:///{id}.txt"),
            title: id.into(),
            published: None,
            retrieved_at: Ts(1),
            raw_sha256: hash.clone(),
            text_sha256: hash,
            extractor: "test".into(),
            supersedes: None,
        };
        let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, id);
        assert!(bad.is_empty(), "{id}: {bad:?}");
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

#[test]
fn v5_small_8_doc_vault_unlocks_positive_yield_with_cost0_parity() {
    // 8-doc small vault: 2 entity alias pairs + 4 background docs (far below the 20-decoy knockoff+ floor).
    let mut v = MiniVault::default();
    v.reading(
        "d1",
        "In 2025 Alder Harbor reported output of 120 kg.",
        "Alder Harbor|output|flow|2025|120 kg|audited|none|none|output",
    );
    v.reading(
        "d2",
        "In 2025 Alder Port reported output of 185 kg.",
        "Alder Port|output|flow|2025|185 kg|audited|none|none|output",
    );
    v.reading(
        "d3",
        "In 2025 Birch Quay reported output of 40 kg.",
        "Birch Quay|output|flow|2025|40 kg|audited|none|none|output",
    );
    v.reading(
        "d4",
        "In 2025 Birch Basin reported output of 95 kg.",
        "Birch Basin|output|flow|2025|95 kg|audited|none|none|output",
    );
    for (idx, (name, val)) in [
        ("Cedar Depot", 50),
        ("Elm Wharf", 60),
        ("Fir Yard", 70),
        ("Gum Terminal", 80),
    ]
    .into_iter()
    .enumerate()
    {
        v.reading(
            &format!("d{}", idx + 5),
            &format!("In 2025 {name} reported output of {val} kg."),
            &format!("{name}|output|flow|2025|{val} kg|audited|none|none|output"),
        );
    }
    assert_eq!(v.texts.len(), 8);

    // Propose blind tasks: legacy knockoff+ on 8 docs has 0 hard decoys -> applied=0.
    let prompts = align::propose(&v.state, None, &v.texts).unwrap();
    let real_prompts: Vec<_> = prompts
        .iter()
        .filter(|p| {
            p.relation == BridgeRelation::SameEntity
                && p.candidates.iter().any(|c| !p.decoy_ids.contains(&c.id))
        })
        .collect();
    assert!(
        !real_prompts.is_empty(),
        "expected at least 1 real alias candidate"
    );

    // Pick up to 2 real candidates for synchronous evaluation.
    let mut claims = BTreeMap::new();
    let mut responses = Vec::new();
    for (idx, p) in real_prompts.iter().take(2).enumerate() {
        let genuine = p
            .candidates
            .iter()
            .find(|c| !p.decoy_ids.contains(&c.id))
            .unwrap();
        responses.push(BridgeResponse {
            task_id: p.task_id.clone(),
            masked_input_sha256: p.masked_input_sha256.clone(),
            candidate_id: Some(genuine.id.clone()),
            proposer: "blind".into(),
            retracted: false,
        });
        let aud = align::audit(
            &v.state,
            None,
            &v.texts,
            std::slice::from_ref(&responses[idx]),
        )
        .unwrap();
        claims.insert((idx + 1) as u32, aud.claims[0].clone());
    }
    let m = claims.len();
    // Legacy apply_responses must stay blocked (applied=0) because 8 docs < 20 hard decoys.
    let legacy = align::apply_responses(&v.state, None, &v.texts, &responses, 0.10).unwrap();
    assert!(legacy.overlay.applied.is_empty());

    // Synchronous 3-arm e-process across 5 origin-disjoint held-out blocks unlocks positive yield!
    let cids: Vec<u32> = (1..=m as u32).collect();
    let design = sync_design(&cids, 5, Rat::new(1, 10).unwrap());
    let steps: Vec<SyncBlockStep> = (1..=5_u16)
        .map(|b| {
            let signs: Vec<(u32, i8)> = cids.iter().map(|&c| (c, 1)).collect();
            sync_step(b, &signs)
        })
        .collect();
    let res =
        align::apply_synchronous_evalue(&v.state, None, &v.texts, &claims, design, &steps).unwrap();
    assert!(res.cost0_identical);
    assert_eq!(res.selected_claim_ids.len(), m);
    assert!(res.checked > 0 && !res.findings.is_empty());
    assert!(res.findings.iter().all(|f| f.assumption_cost >= 1));
    assert!(res.forks.iter().all(|f| f.assumption_cost >= 1));

    // Tampered masked hash is refused fail-closed.
    let mut bad_claims = claims.clone();
    bad_claims
        .get_mut(&1)
        .unwrap()
        .masked_input_sha256
        .push('z');
    let design2 = sync_design(&cids, 5, Rat::new(1, 10).unwrap());
    assert!(
        align::apply_synchronous_evalue(&v.state, None, &v.texts, &bad_claims, design2, &steps)
            .is_err()
    );
}

// ───────────────────────── V12: Vantage --complement Delta-Gate & Strict Silence ─────────────────────────

#[test]
fn v12_vantage_complement_silences_saturated_draft_and_suppresses_radar_spam() {
    let mut v = MiniVault::default();
    v.add(
        "d1",
        "Station Alpha margin was 58.6% per gross sales in 2025.\nExtra narrative sentence without records.",
        "C|1|asserted|unknown|Station Alpha margin was 58.6% per gross sales in 2025.\nM|Station Alpha|margin|intensive|2025|58.6%|audited|gross sales|none|margin",
    );
    v.add(
        "d2",
        "Station Alpha margin was 70.5% per net commission in 2025.\nIf regulator G-BA adopts IQWiG split rating (MET-High vs MET-Low), net price drops.",
        "C|1|asserted|unknown|Station Alpha margin was 70.5% per net commission in 2025.\nM|Station Alpha|margin|intensive|2025|70.5%|audited|net commission|none|margin\nC|2|asserted|unknown|If regulator G-BA adopts IQWiG split rating (MET-High vs MET-Low), net price drops.\nH|all|split rating|price drop|if regulator G-BA adopts IQWiG split rating",
    );

    // 1. Saturated clean draft covering both margins (58.6% and 70.5%) AND all gate codes (G-BA, IQWiG, MET-High, MET-Low):
    //    must emit STRICT SILENCE (0 tokens, zero NOT CHECKED spam!).
    let saturated = "Station Alpha margin is 58.6% on gross sales versus 70.5% on net commission in 2025. \
                     A key open gate is whether G-BA adopts IQWiG's split rating across MET-High and MET-Low subgroups.";
    let r_sat = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(saturated),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_sat.silent && r_sat.tokens_used == 0 && r_sat.markdown().is_empty(),
        "saturated clean draft must stay silent, got:\n{}",
        r_sat.markdown()
    );

    // 2. Saturated draft with ONE injected numeric error (states 41.0% instead of 58.6%):
    //    must fire Tier-1 Draft conflict AND emit ZERO NOT CHECKED radar noise!
    let flawed = "Station Alpha margin in 2025 was 41.0% on gross sales, compared with 70.5% on net commission. \
                  Watch whether G-BA adopts IQWiG's split rating across MET-High and MET-Low.";
    let r_flaw = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(flawed),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_flaw
            .draft_audit
            .iter()
            .any(|f| f.kind == DraftFindingKind::ValueConflict),
        "expected Tier-1 ValueConflict, got {:?}",
        r_flaw.draft_audit
    );
    let md_flaw = r_flaw.markdown();
    assert!(md_flaw.contains("Draft conflict"), "{md_flaw}");
    assert!(
        !md_flaw.contains("NOT CHECKED") && !md_flaw.contains("Sentences without a record"),
        "engaged --complement must never emit internal NOT CHECKED radar noise:\n{md_flaw}"
    );

    // 3. Concise draft missing 70.5% and missing the G-BA/IQWiG gate:
    //    must surface BOTH uncovered deltas and STILL emit zero NOT CHECKED radar noise!
    let concise = "Station Alpha margin in 2025 was 58.6% on gross sales.";
    let r_con = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(concise),
            ..Default::default()
        },
    )
    .unwrap();
    let md_con = r_con.markdown();
    assert!(
        md_con.contains("70.5%"),
        "expected uncovered basis split:\n{md_con}"
    );
    assert!(
        md_con.contains("OPEN GATES"),
        "expected uncovered gate:\n{md_con}"
    );
    assert!(
        !md_con.contains("NOT CHECKED"),
        "engaged --complement must suppress NOT CHECKED:\n{md_con}"
    );

    // 4. Plain vantage without --complement still preserves NOT CHECKED diagnostics (zero regression).
    let r_plain = vantage::compute(&v.state, &v.texts, VantageRequest::default()).unwrap();
    assert!(r_plain.markdown().contains("NOT CHECKED"));
    let _ = Threshold::parse("margin >= 50 %").unwrap();
}

// ───────────────────────── D2 Core: Bitemporal State::at(k, v) & Flow Discipline ─────────────────────────

fn make_batch(id: &str, at: i64, events: Vec<Event>) -> Batch {
    Batch {
        v: LEDGER_VERSION,
        id: BatchId(id.into()),
        at: Ts(at),
        actor: Actor::Human,
        events,
    }
}

fn make_src(id: &str, retrieved: i64) -> Source {
    Source {
        id: SourceId(id.into()),
        origin: Origin::File,
        uri: format!("file:///{id}"),
        title: id.into(),
        published: None,
        retrieved_at: Ts(retrieved),
        raw_sha256: "a".repeat(64),
        text_sha256: "b".repeat(64),
        extractor: "test".into(),
        supersedes: None,
    }
}

fn make_stmt(id: &str, src: &str, valid_from: Option<&str>) -> Statement {
    Statement {
        id: StatementId(id.into()),
        basis: Basis::Reported,
        modality: Modality::Asserted,
        text: id.into(),
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: valid_from.map(|d| PartialDate(d.into())),
        valid_to: None,
        evidence: vec![Evidence {
            source: SourceId(src.into()),
            span: Span { start: 0, end: 1 },
            quote: "q".into(),
            stance: Stance::Supports,
        }],
        support_sets: vec![],
    }
}

#[test]
fn d2_core_bitemporal_zero_leakage_supersession_withdrawal_and_reordering() {
    let t_2025_01 = PartialDate("2025-01-01".into()).to_start_ts().unwrap().0;
    let t_2025_06 = PartialDate("2025-06-01".into()).to_start_ts().unwrap().0;
    let t_2025_12 = PartialDate("2025-12-01".into()).to_start_ts().unwrap().0;
    let t_2026_03 = PartialDate("2026-03-01".into()).to_start_ts().unwrap().0;

    let b1 = make_batch(
        "b1",
        t_2025_01,
        vec![
            Event::Source(make_src("s1", t_2025_01)),
            Event::Statement(make_stmt("st_old", "s1", Some("2025-01-01"))),
        ],
    );
    // Recorded at 2025-12-01, effective at 2025-06-01: st_new supersedes st_old.
    let b2 = make_batch(
        "b2",
        t_2025_12,
        vec![
            Event::Source(make_src("s2", t_2025_12)),
            Event::Statement(make_stmt("st_new", "s2", Some("2025-06-01"))),
            Event::Supersede(Supersede {
                old: StatementId("st_old".into()),
                new: Some(StatementId("st_new".into())),
                effective: Some(PartialDate("2025-06-01".into())),
                reason: "restatement".into(),
                withdrawn: false,
            }),
        ],
    );
    // Recorded at 2026-03-01: withdrawal restores st_old!
    let b3 = make_batch(
        "b3",
        t_2026_03,
        vec![Event::Supersede(Supersede {
            old: StatementId("st_old".into()),
            new: Some(StatementId("st_new".into())),
            effective: None,
            reason: "retracted restatement".into(),
            withdrawn: true,
        })],
    );

    let all = vec![b1.clone(), b2.clone(), b3.clone()];

    // 1. Zero future leakage: at k = 2025-06-01, b2 (recorded 2025-12) is completely invisible.
    let s_early = State::at(&all, Ts(t_2025_06), Ts(t_2025_06)).unwrap();
    assert!(
        s_early
            .statements
            .contains_key(&StatementId("st_old".into()))
    );
    assert!(
        !s_early
            .statements
            .contains_key(&StatementId("st_new".into()))
    );
    assert_eq!(
        state::derive(&s_early)[&StatementId("st_old".into())].standing,
        Standing::Supported
    );

    // 2. As known at 2025-12-01, queried for valid_at = 2025-03-01 (BEFORE effective 2025-06):
    //    st_old is still active (Supported), st_new (valid_from 2025-06) is excluded!
    let t_2025_03 = PartialDate("2025-03-01".into()).to_start_ts().unwrap().0;
    let s_pre_eff = State::at(&all, Ts(t_2025_12), Ts(t_2025_03)).unwrap();
    assert!(
        s_pre_eff
            .statements
            .contains_key(&StatementId("st_old".into()))
    );
    assert!(
        !s_pre_eff
            .statements
            .contains_key(&StatementId("st_new".into()))
    );
    assert_eq!(
        state::derive(&s_pre_eff)[&StatementId("st_old".into())].standing,
        Standing::Supported
    );

    // 3. As known at 2025-12-01, queried for valid_at = 2025-06-01 (AT effective date):
    //    st_old is Superseded, st_new is Supported.
    let s_eff = State::at(&all, Ts(t_2025_12), Ts(t_2025_06)).unwrap();
    let d_eff = state::derive(&s_eff);
    assert_eq!(
        d_eff[&StatementId("st_old".into())].standing,
        Standing::Superseded
    );
    assert_eq!(
        d_eff[&StatementId("st_new".into())].standing,
        Standing::Supported
    );

    // 4. As known at 2026-03-01 (after withdrawal), st_old is restored to Supported even at valid_at = 2025-06-01!
    let s_withdrawn = State::at(&all, Ts(t_2026_03), Ts(t_2025_06)).unwrap();
    assert_eq!(
        state::derive(&s_withdrawn)[&StatementId("st_old".into())].standing,
        Standing::Supported
    );

    // 5. Batch-reordering invariance after k: shuffling/dropping future batches > k yields byte-identical derived state!
    let reordered = vec![b1.clone(), b3.clone(), b2.clone()];
    let s_a = State::at(&all, Ts(t_2025_06), Ts(t_2025_06)).unwrap();
    let s_b = State::at(&reordered, Ts(t_2025_06), Ts(t_2025_06)).unwrap();
    assert_eq!(
        serde_json::to_vec(&state::derive(&s_a)).unwrap(),
        serde_json::to_vec(&state::derive(&s_b)).unwrap()
    );
}

#[test]
fn d2_core_stock_point_vs_flow_interval_refuses_unsliced_subinterval() {
    let stock = Measurement {
        id: MeasurementId("m_stock".into()),
        statement: StatementId("st1".into()),
        entity: EntityId("e1".into()),
        metric: "cash".into(),
        kind: QuantityKind::Stock {
            at: Some(PartialDate("2025-06-30".into())),
        },
        raw: "100 USD".into(),
        lo: 100.0,
        hi: 100.0,
        unit: "USD".into(),
        basis: None,
        net_of: BTreeSet::new(),
        surrogate_of: None,
        per_denominator: None,
        cue: None,
        lineage: None,
        period_grounded: true,
        period_note: None,
    };
    let flow = Measurement {
        id: MeasurementId("m_flow".into()),
        statement: StatementId("st2".into()),
        entity: EntityId("e1".into()),
        metric: "revenue".into(),
        kind: QuantityKind::Flow {
            from: Some(PartialDate("2025-01-01".into())),
            to: Some(PartialDate("2025-12-31".into())),
        },
        raw: "1200 USD".into(),
        lo: 1200.0,
        hi: 1200.0,
        unit: "USD".into(),
        basis: None,
        net_of: BTreeSet::new(),
        surrogate_of: None,
        per_denominator: None,
        cue: None,
        lineage: None,
        period_grounded: true,
        period_note: None,
    };

    let t_jan = PartialDate("2025-01-01".into()).to_start_ts().unwrap();
    let t_jun = PartialDate("2025-06-30".into()).to_end_ts().unwrap();
    let t_dec = PartialDate("2025-12-31".into()).to_end_ts().unwrap();
    let t_q1_end = PartialDate("2025-03-31".into()).to_end_ts().unwrap();

    assert_eq!(temporal_kind(&stock), Some(TemporalKind::StockPoint(t_jun)));
    assert_eq!(
        temporal_kind(&flow),
        Some(TemporalKind::FlowInterval {
            from: t_jan,
            to: t_dec
        })
    );

    // Stock answers as-of point queries, refuses interval queries.
    assert_eq!(
        check_temporal_query(&stock, TemporalQuery::Point(t_dec)),
        Ok(true)
    );
    assert_eq!(
        check_temporal_query(&stock, TemporalQuery::Point(t_jan)),
        Ok(false)
    );
    assert!(
        check_temporal_query(
            &stock,
            TemporalQuery::Interval {
                from: t_jan,
                to: t_dec
            }
        )
        .is_err()
    );

    // Flow answers exact interval match, refuses proper sub-interval or interior point slicing!
    assert_eq!(
        check_temporal_query(
            &flow,
            TemporalQuery::Interval {
                from: t_jan,
                to: t_dec
            }
        ),
        Ok(true)
    );
    assert!(
        check_temporal_query(
            &flow,
            TemporalQuery::Interval {
                from: t_jan,
                to: t_q1_end
            }
        )
        .is_err(),
        "must refuse slicing annual flow to Q1 without a licensed partition"
    );
    assert!(
        check_temporal_query(&flow, TemporalQuery::Point(t_jun)).is_err(),
        "must refuse evaluating annual flow at an interior instant"
    );
}

// ───────────────────────── Neon xhigh Review Regression Suite (Blockers #1-#9, Majors #10-#12, Minor #13) ─────────────────────────

#[test]
fn d2_core_per_new_supersession_orphaned_withdrawal_and_pruned_supersedes() {
    let t_jan = PartialDate("2025-01-01".into()).to_start_ts().unwrap().0;
    let t_feb = PartialDate("2025-02-01".into()).to_start_ts().unwrap().0;
    let t_mar = PartialDate("2025-03-01".into()).to_start_ts().unwrap().0;
    let t_apr = PartialDate("2025-04-01".into()).to_start_ts().unwrap().0;

    let b1 = make_batch(
        "b1",
        t_jan,
        vec![
            Event::Source(make_src("s1", t_jan)),
            Event::Statement(make_stmt("st_old", "s1", Some("2025-01-01"))),
        ],
    );
    // Two distinct supersessions of st_old: st_new_1 effective Feb, st_new_2 effective Jun.
    let b2 = make_batch(
        "b2",
        t_feb,
        vec![
            Event::Source(make_src("s2", t_feb)),
            Event::Statement(make_stmt("st_new_1", "s2", Some("2025-02-01"))),
            Event::Statement(make_stmt("st_new_2", "s2", Some("2025-06-01"))),
            Event::Supersede(Supersede {
                old: StatementId("st_old".into()),
                new: Some(StatementId("st_new_1".into())),
                effective: Some(PartialDate("2025-02-01".into())),
                reason: "feb restatement".into(),
                withdrawn: false,
            }),
            Event::Supersede(Supersede {
                old: StatementId("st_old".into()),
                new: Some(StatementId("st_new_2".into())),
                effective: Some(PartialDate("2025-06-01".into())),
                reason: "jun restatement".into(),
                withdrawn: false,
            }),
        ],
    );
    // In Mar, withdraw ONLY st_new_2 (whose supersession is not even effective yet at v=Mar!).
    let b3 = make_batch(
        "b3",
        t_mar,
        vec![Event::Supersede(Supersede {
            old: StatementId("st_old".into()),
            new: Some(StatementId("st_new_2".into())),
            effective: None,
            reason: "retract jun restatement".into(),
            withdrawn: true,
        })],
    );
    // In Apr, withdraw st_new_1.
    let b4 = make_batch(
        "b4",
        t_apr,
        vec![Event::Supersede(Supersede {
            old: StatementId("st_old".into()),
            new: Some(StatementId("st_new_1".into())),
            effective: None,
            reason: "retract feb restatement".into(),
            withdrawn: true,
        })],
    );

    let all = vec![b1, b2, b3, b4];

    // At k=Mar, v=Mar: st_new_1 is still active (NOT cancelled by orphaned withdrawal of st_new_2),
    // and st_new_2 is pruned from both statements AND st.supersedes.
    let s_mar = State::at(&all, Ts(t_mar), Ts(t_mar)).unwrap();
    assert_eq!(
        state::derive(&s_mar)[&StatementId("st_old".into())].standing,
        Standing::Superseded
    );
    assert!(
        !s_mar
            .statements
            .contains_key(&StatementId("st_new_2".into()))
    );
    assert!(
        s_mar
            .supersedes
            .values()
            .flatten()
            .all(|sup| sup.new.as_ref() != Some(&StatementId("st_new_2".into()))),
        "future-pruned st_new_2 must not remain in s.supersedes"
    );

    // At k=Apr, v=Mar: st_new_1 is now withdrawn too, so st_old is restored to Supported.
    let s_apr = State::at(&all, Ts(t_apr), Ts(t_mar)).unwrap();
    assert_eq!(
        state::derive(&s_apr)[&StatementId("st_old".into())].standing,
        Standing::Supported
    );
}

#[test]
fn neon_review_statement_bound_grounding_polarity_and_guards() {
    use onto_core::program::{self, Rule};

    let count_ineq = |v: &MiniVault| -> (usize, usize) {
        let p = program::compile(&v.state, None, &v.texts).unwrap();
        let ge = p
            .rules
            .iter()
            .filter(|r| matches!(r, Rule::AtLeast(..)))
            .count();
        let le = p
            .rules
            .iter()
            .filter(|r| matches!(r, Rule::AtMost(..)))
            .count();
        (ge, le)
    };

    let with_covenant = |quote: &str, claim_text: &str| {
        let mut v = MiniVault::default();
        let body = format!("In 2025 Alpha Corp reported reserve of 900 t.\n{quote}");
        let reply = format!(
            "C|1|asserted|unknown|In 2025 Alpha Corp reported reserve of 900 t.\n\
             M|Alpha Corp|reserve|stock|2025|900 t|audited|none|none|reserve\n\
             C|2|asserted|unknown|{claim_text}"
        );
        v.add("base", &body, &reply);
        v
    };

    // 1. Ungrounded st.text without bound in e.quote -> 0 inequality rules.
    let v1 = with_covenant(
        "Alpha Corp reserve was stable in 2025.",
        "Alpha Corp reserve must be >= 801 t.",
    );
    assert_eq!(
        count_ineq(&v1),
        (0, 0),
        "ungrounded st.text must not emit a bound"
    );

    // 2. Bare conditional without breach trigger -> 0 inequality rules.
    let q2 = "If Alpha Corp reserve falls below 801 t, dividends are suspended.";
    let v2 = with_covenant(q2, q2);
    assert_eq!(
        count_ineq(&v2),
        (0, 0),
        "bare conditional must not emit a bound"
    );

    // 3. Multi-bound sentence (`>= 500 t and <= 800 t`) -> 0 inequality rules.
    let q3 = "Alpha Corp reserve must be >= 500 t and <= 950 t.";
    let v3 = with_covenant(q3, q3);
    assert_eq!(
        count_ineq(&v3),
        (0, 0),
        "multi-bound sentence must fail closed"
    );

    // 4. Magnitude multiplier (`50 t million`) or rate (`50 t per year`) -> 0 inequality rules.
    let q4 = "Alpha Corp reserve must be >= 50 t million.";
    let v4 = with_covenant(q4, q4);
    assert_eq!(count_ineq(&v4), (0, 0), "scaled unit must fail closed");

    let q4b = "Alpha Corp reserve must be <= 50 t per year.";
    let v4b = with_covenant(q4b, q4b);
    assert_eq!(count_ineq(&v4b), (0, 0), "rate bound must fail closed");

    // 5. Negated minimum (`must not fall below 801 t`) -> AtLeast (NOT AtMost!).
    let q5 = "Alpha Corp reserve must not fall below 801 t.";
    let v5 = with_covenant(q5, q5);
    assert_eq!(
        count_ineq(&v5),
        (1, 0),
        "must not fall below must emit AtLeast"
    );

    // 6. Affirmative bound followed by `; failure constitutes an event of default.` -> AtLeast (NOT inverted!).
    let q6 =
        "Covenant requires Alpha Corp reserve >= 801 t; failure constitutes an event of default.";
    let v6 = with_covenant(q6, q6);
    assert_eq!(
        count_ineq(&v6),
        (1, 0),
        "trailing default clause after semicolon must not invert affirmative >= bound"
    );

    // 7. True breach trigger (`Event of default occurs if ... falls below 801 t`) -> inverted to AtLeast!
    let q7 = "Event of default occurs if Alpha Corp reserve falls below 801 t.";
    let v7 = with_covenant(q7, q7);
    assert_eq!(
        count_ineq(&v7),
        (1, 0),
        "event of default if falls below must invert to AtLeast"
    );
}

#[test]
fn neon_review_vantage_signed_currency_european_decimal_and_tipping_gate() {
    let mut v = MiniVault::default();
    v.reading(
        "d1",
        "In 2025 Alpha Corp reported profit of 345 USD on gross basis.",
        "Alpha Corp|profit|flow|2025|345 USD|gross|none|none|profit",
    );
    v.reading(
        "d1b",
        "In 2025 Alpha Corp reported profit of 400 USD on net basis.",
        "Alpha Corp|profit|flow|2025|400 USD|net|none|none|profit",
    );
    v.reading(
        "d2",
        "In 2025 Alpha Corp reported backlog of 780 USD on gross basis.",
        "Alpha Corp|backlog|stock|2025|780 USD|gross|none|none|backlog",
    );
    v.reading(
        "d2b",
        "In 2025 Alpha Corp reported backlog of 900 USD on net basis.",
        "Alpha Corp|backlog|stock|2025|900 USD|net|none|none|backlog",
    );
    v.add(
        "d3",
        "In 2025 Alpha Corp reported reserve of 900 t.\nAlpha Corp reserve must not fall below 801 t.",
        "C|1|asserted|unknown|In 2025 Alpha Corp reported reserve of 900 t.\n\
         M|Alpha Corp|reserve|stock|2025|900 t|audited|none|none|reserve\n\
         C|2|asserted|unknown|Alpha Corp reserve must not fall below 801 t.",
    );

    // 1. Negative currency `-$345` must NOT mark positive `345 USD` as covered in DraftFootprint!
    let bad_sign = "In 2025 Alpha Corp profit was -$345 (gross) vs 400 USD (net), backlog was 780 USD vs 900 USD, and reserve was 900 t.";
    let r_sign = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(bad_sign),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_sign.markdown().contains("345 USD"),
        "-$345 must NOT cover positive 345 USD in DraftFootprint:\n{}",
        r_sign.markdown()
    );

    // 2. European decimal `7,80` must NOT collide with `780` (so 780 USD stays uncovered!).
    let euro_dec = "In 2025 Alpha Corp profit was 345 USD vs 400 USD, backlog was 7,80 USD vs 900 USD, and reserve was 900 t.";
    let r_euro = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(euro_dec),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_euro.markdown().contains("780 USD"),
        "European decimal 7,80 must NOT cover 780 USD:\n{}",
        r_euro.markdown()
    );

    // 3. Engaged --complement WITHOUT --threshold must NOT emit unsolicited internal Tipping point lines.
    let clean = "In 2025 Alpha Corp reported profit of 345 USD (gross) vs 400 USD (net), backlog of 780 USD (gross) vs 900 USD (net), and reserve of 900 t.";
    let r_clean = vantage::compute(
        &v.state,
        &v.texts,
        VantageRequest {
            complement: Some(clean),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        r_clean.silent && !r_clean.markdown().contains("Tipping point"),
        "engaged --complement without --threshold must stay silent and emit no unsolicited tipping points:\n{}",
        r_clean.markdown()
    );
}

#[test]
fn neon_review_quotient_currency_boundary_and_basis_bleed() {
    use onto_core::program;

    // 1. Blocker #5: raw="5" inside sentence "Unit cost was USD 500." must NOT infer "USD".
    let mut v1 = MiniVault::default();
    let body1 = "In 2025 Alpha Corp unit count was 5 while cost was USD 500.";
    let hash1 = sha256_hex(body1.as_bytes());
    let src1 = Source {
        id: SourceId("s1".into()),
        origin: Origin::File,
        uri: "file:///s1.txt".into(),
        title: "s1".into(),
        published: None,
        retrieved_at: Ts(1),
        raw_sha256: hash1.clone(),
        text_sha256: hash1,
        extractor: "test".into(),
        supersedes: None,
    };
    v1.texts.insert(src1.id.clone(), body1.into());
    state::apply(
        &mut v1.state,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::Source(src1),
                Event::Entity(Entity {
                    id: EntityId("e_alpha".into()),
                    name: "Alpha Corp".into(),
                    kind: "org".into(),
                    context: None,
                    aliases: vec![],
                    external_ids: BTreeMap::new(),
                }),
                Event::Statement(Statement {
                    id: StatementId("st1".into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: body1.into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: Some(PartialDate("2025".into())),
                    valid_to: None,
                    evidence: vec![Evidence {
                        source: SourceId("s1".into()),
                        span: Span {
                            start: 0,
                            end: body1.len() as u32,
                        },
                        quote: body1.into(),
                        stance: Stance::Supports,
                    }],
                    support_sets: vec![],
                }),
                Event::Measurement(Measurement {
                    id: MeasurementId("m1".into()),
                    statement: StatementId("st1".into()),
                    entity: EntityId("e_alpha".into()),
                    metric: "unit_count".into(),
                    kind: QuantityKind::Stock {
                        at: Some(PartialDate("2025".into())),
                    },
                    raw: "5".into(),
                    lo: 5.0,
                    hi: 5.0,
                    unit: String::new(),
                    basis: Some("audited".into()),
                    net_of: BTreeSet::new(),
                    surrogate_of: None,
                    per_denominator: None,
                    cue: None,
                    lineage: None,
                    period_grounded: true,
                    period_note: None,
                }),
            ],
        },
    )
    .unwrap();
    let p1 = program::compile(&v1.state, None, &v1.texts).unwrap();
    assert!(
        p1.trusted_assumptions
            .cost_0
            .iter()
            .all(|l| l.unit != "USD"),
        "raw=5 must not inherit USD from 'USD 500'"
    );

    // 2. Blocker #6: explicit basis="Fcst" under "Actual" header must NOT be overwritten,
    //    and whole-document "pro forma" must NOT bleed onto unrelated sentences.
    let mut v2 = MiniVault::default();
    v2.add(
        "d_act",
        "Actual Results.\nIn 2025 Alpha Corp revenue was 120 USD.",
        "C|2|asserted|unknown|In 2025 Alpha Corp revenue was 120 USD.\nM|Alpha Corp|revenue|flow|2025|120 USD|Actual|none|none|revenue",
    );
    v2.add(
        "d_fcst",
        "Actual Results.\nIn 2025 Alpha Corp revenue was 100 USD.",
        "C|2|asserted|unknown|In 2025 Alpha Corp revenue was 100 USD.\nM|Alpha Corp|revenue|flow|2025|100 USD|Fcst|none|none|revenue",
    );
    let r2 = vantage::compute(&v2.state, &v2.texts, VantageRequest::default()).unwrap();
    assert!(
        !r2.markdown().contains("120 USD vs 100 USD")
            && r2.markdown().to_ascii_lowercase().contains("fcst"),
        "Fcst basis must stay distinct from Actual under an 'Actual Results' header:\n{}",
        r2.markdown()
    );
}

#[test]
fn neon_review_ebh_conflict_shrink_enforces_fdr_floor() -> Checked<()> {
    // 3 entities sharing an anchor give 2 mutually conflicting SameEntity claims;
    // plus 2 non-conflicting alias pairs => m=4 candidates at alpha=1/4.
    // Cutoff for k=2 is m/(alpha*2) = 8; cutoff for k=1 is m/(alpha*1) = 16.
    // Give the 2 conflicting claims 4 wins (E = 23697/2048 ≈ 11.57 in [8, 16)),
    // and the other 2 claims 0 wins (E = 1). Both conflicting claims pass initial e-BH
    // at k=2, conflict resolution drops 1, and exact e-BH fixed-point shrink MUST drop
    // the remaining survivor because 11.57 < 16!
    let mut v = MiniVault::default();
    v.reading(
        "d1",
        "In 2025 Alder Harbor reported output of 120 kg.",
        "Alder Harbor|output|flow|2025|120 kg|audited|none|none|output",
    );
    v.reading(
        "d2",
        "In 2025 Alder Port reported output of 185 kg.",
        "Alder Port|output|flow|2025|185 kg|audited|none|none|output",
    );
    v.reading(
        "d3",
        "In 2025 Alder Wharf reported output of 210 kg.",
        "Alder Wharf|output|flow|2025|210 kg|audited|none|none|output",
    );
    v.reading(
        "d4",
        "In 2025 Birch Quay reported output of 40 kg.",
        "Birch Quay|output|flow|2025|40 kg|audited|none|none|output",
    );
    v.reading(
        "d5",
        "In 2025 Birch Basin reported output of 95 kg.",
        "Birch Basin|output|flow|2025|95 kg|audited|none|none|output",
    );
    v.reading(
        "d6",
        "In 2025 Cedar Depot reported output of 50 kg.",
        "Cedar Depot|output|flow|2025|50 kg|audited|none|none|output",
    );
    v.reading(
        "d7",
        "In 2025 Cedar Yard reported output of 75 kg.",
        "Cedar Yard|output|flow|2025|75 kg|audited|none|none|output",
    );
    let prompts = align::propose(&v.state, None, &v.texts).unwrap();
    let real: Vec<_> = prompts
        .iter()
        .filter(|p| {
            p.relation == BridgeRelation::SameEntity
                && p.candidates.iter().any(|c| !p.decoy_ids.contains(&c.id))
        })
        .collect();
    let mut all_claims = Vec::new();
    for p in real {
        let genuine = p
            .candidates
            .iter()
            .find(|c| !p.decoy_ids.contains(&c.id))
            .unwrap();
        let resp = BridgeResponse {
            task_id: p.task_id.clone(),
            masked_input_sha256: p.masked_input_sha256.clone(),
            candidate_id: Some(genuine.id.clone()),
            proposer: "blind".into(),
            retracted: false,
        };
        let aud = align::audit(&v.state, None, &v.texts, &[resp]).unwrap();
        if let Some(c) = aud.claims.into_iter().next() {
            all_claims.push(c);
        }
    }
    // Find two claims that share an endpoint (mutual conflict: right==left or right==right).
    let mut pair: Option<(usize, usize)> = None;
    for i in 0..all_claims.len() {
        for j in (i + 1)..all_claims.len() {
            let (a, b) = (&all_claims[i], &all_claims[j]);
            if a.right == b.left || b.right == a.left || (a.right == b.right && a.left != b.left) {
                pair = Some((i, j));
                break;
            }
        }
        if pair.is_some() {
            break;
        }
    }
    let (ci, cj) = pair.expect("expected two mutually conflicting SameEntity claims");
    let mut claims = BTreeMap::new();
    claims.insert(1, all_claims[ci].clone());
    claims.insert(2, all_claims[cj].clone());
    let mut next_id = 3_u32;
    for (idx, c) in all_claims.iter().enumerate() {
        if idx != ci && idx != cj && next_id <= 4 {
            claims.insert(next_id, c.clone());
            next_id += 1;
        }
    }
    assert_eq!(claims.len(), 4);
    let design = sync_design(&[1, 2, 3, 4], 4, Rat::new(1, 4)?);
    let steps: Vec<SyncBlockStep> = (1..=4_u16)
        .map(|b| sync_step(b, &[(1, 1), (2, 1), (3, 0), (4, 0)]))
        .collect();
    let res =
        align::apply_synchronous_evalue(&v.state, None, &v.texts, &claims, design, &steps).unwrap();
    assert!(
        res.selected_claim_ids.is_empty(),
        "after conflict drops one of two e-BH survivors (E=11.57 < 16), e-BH fixed-point shrink must drop the other too; got {:?}",
        res.selected_claim_ids
    );
    Ok(())
}

use super::*;
use crate::kernel::lin::Budget;
const I: fn(i128) -> Rat = Rat::integer;
fn version(origin: u32, revision: u32) -> Version {
    Version { origin, revision }
}
fn fact(value: Rat) -> Fact {
    Fact {
        value,
        definition: 1,
        dimension: 2,
        orientation: 1,
        period: [3, 4],
        entity: 4,
        reality: 5,
        guard: 6,
    }
}
fn source(id: Id, v: Version, q: Rat, weight: Rat) -> Source {
    let quote = q.to_string();
    let start = "π [".len();
    Source {
        id,
        binding: Binding {
            version: v,
            span: Span {
                start,
                end: start + quote.len(),
            },
            quote: quote.clone(),
        },
        bytes: format!("π [{quote}]"),
        fact: fact(q),
        weight,
    }
}
fn assertion(id: Id, q: Rat, proof: Proof, claimed_weight: Rat) -> Assertion {
    Assertion {
        id,
        fact: fact(q),
        proof,
        claimed_weight,
        claims_primary: false,
        citation: None,
    }
}
fn copy(id: Id, p: Id, q: Rat, w: Rat) -> Entry {
    Entry::Assert(assertion(id, q, Proof::Copy(p), w))
}

#[test]
fn reject_partial_signed_and_grouped_scalar_spans() {
    for (prefix, suffix) in [
        ("−", ""),
        ("-", ""),
        ("+", ""),
        (".", ""),
        ("3,", ""),
        ("2/", ""),
        ("", "%"),
        ("", ".0"),
        ("", "/8"),
    ] {
        let mut s = source(1, version(1, 1), I(5), I(1));
        s.bytes = format!("{prefix}5{suffix}");
        s.binding.span = Span {
            start: prefix.len(),
            end: prefix.len() + 1,
        };
        s.binding.quote = "5".to_owned();
        assert!(s.validate().is_err(), "{}", s.bytes);
    }
}

#[test]
fn verbatim_positions_and_no_promotion() -> Checked<()> {
    let mut s = source(1, version(8, 1), I(12), I(1));
    s.validate()?;
    assert!(Span { start: 1, end: 2 }.get(&s.bytes).is_err());
    let b = &mut Budget::default();
    let mut h = History::default();
    h.turn(&[], &[Entry::Source(s.clone()), copy(2, 1, I(12), I(1))], b)?;
    assert_eq!(h.cost_zero(&s.binding, &s.fact)?, &s);
    assert!(h.source(2).is_err());
    let mut forged = s.binding.clone();
    forged.span.start += 1;
    assert!(h.cost_zero(&forged, &s.fact).is_err());
    forged = s.binding.clone();
    forged.version.revision += 1;
    assert!(h.cost_zero(&forged, &s.fact).is_err());
    s.binding.span.start += 1;
    s.binding.quote = "2/1".into();
    s.fact.value = I(2);
    assert!(s.validate().is_err());
    Ok(())
}

#[test]
fn monotone_retraction_ties_and_shared_origin_minimality() -> Checked<()> {
    let mut h = History::default();
    let b = &mut Budget::default();
    let a = version(1, 1);
    let t = version(2, 1);
    h.turn(
        &[],
        &[
            Entry::Assert(assertion(5, I(2), Proof::Any(vec![4, 2, 3, 1]), I(1))),
            Entry::Assert(assertion(4, I(2), Proof::All(vec![1, 2]), I(1))),
            copy(3, 1, I(2), I(1)),
            Entry::Source(source(2, t, I(2), I(1))),
            Entry::Source(source(1, a, I(2), I(1))),
        ],
        b,
    )?;
    assert_eq!(h.snapshot()[&5].winning_roots, vec![vec![a], vec![t]]);
    h.turn(&[a], &[], b)?;
    assert_eq!(h.snapshot()[&5].winning_roots, vec![vec![t]]);
    assert_eq!(h.snapshot()[&5].stale_ancestors, [a]);
    assert_eq!(h.snapshot()[&4].status(), Status::Untrusted);
    h.turn(&[t], &[], b)?;
    assert!(h.snapshot()[&5].winning_roots.is_empty());
    Ok(())
}

#[test]
fn same_turn_cycles_future_parent_and_retry() -> Checked<()> {
    let b = &mut Budget::default();
    let mut h = History::default();
    let batch = [
        copy(1, 2, I(1), I(1)),
        copy(2, 1, I(1), I(1)),
        copy(3, 3, I(1), I(1)),
        copy(4, 5, I(1), I(1)),
    ];
    let first = h.turn(&[], &batch, b)?.clone();
    for id in 1..=3 {
        assert_eq!(first[&id].reason, Reason::Cycle);
    }
    assert_eq!(first[&4].reason, Reason::MissingParent);
    assert_eq!(h.turn(&[], &batch, b)?, &first);
    assert_eq!(h.turn(&[], &[copy(1, 3, I(1), I(1))], b), Err(Stop::Stale));
    assert_eq!(h.snapshot(), &first);
    h.turn(
        &[],
        &[Entry::Source(source(5, version(5, 1), I(1), I(1)))],
        b,
    )?;
    assert_eq!(h.snapshot()[&4].reason, Reason::MissingParent);
    Ok(())
}

#[test]
fn unsupported_claim_and_false_binding_are_sticky() -> Checked<()> {
    let b = &mut Budget::default();
    let mut h = History::default();
    let r = source(1, version(1, 1), I(5), Rat::new(1, 2)?);
    let t = source(2, version(2, 1), I(5), I(1));
    let mut a = assertion(3, I(5), Proof::Copy(1), I(1));
    a.citation = Some(t.binding.clone());
    h.turn(
        &[],
        &[
            Entry::Source(r),
            Entry::Source(t),
            Entry::Assert(a),
            copy(4, 1, I(5), I(1)),
            copy(5, 3, I(5), I(0)),
        ],
        b,
    )?;
    h.turn(&[version(1, 1)], &[], b)?;
    assert_eq!(h.snapshot()[&3].reason, Reason::Binding);
    assert_eq!(h.snapshot()[&4].reason, Reason::Overclaim);
    assert_eq!(h.snapshot()[&5].reason, Reason::NoLiveProof);
    assert_eq!(h.snapshot()[&5].stale_ancestors, [version(1, 1)]);
    Ok(())
}

#[test]
fn support_expansion_cap_is_atomic() -> Checked<()> {
    let mut h = History::default();
    let b = &mut Budget::new(20_000_000, 2_000_000);
    let mut initial = Vec::new();
    for i in 1..=24 {
        initial.push(Entry::Source(source(i, version(i, 1), I(2), I(1))));
    }
    initial.push(Entry::Assert(assertion(
        25,
        I(2),
        Proof::Any((1..=12).collect()),
        I(1),
    )));
    initial.push(Entry::Assert(assertion(
        26,
        I(2),
        Proof::Any((13..=24).collect()),
        I(1),
    )));
    h.turn(&[], &initial, b)?;
    let old = h.snapshot().clone();
    assert_eq!(
        h.turn(
            &[],
            &[Entry::Assert(assertion(
                27,
                I(2),
                Proof::All(vec![25, 26]),
                I(1)
            ))],
            b
        ),
        Err(Stop::Limit)
    );
    assert_eq!(h.snapshot(), &old);
    Ok(())
}

fn expected(id: u32, q: Rat, r: Rat, attack: u8, withdrawn: bool) -> Checked<Assessment> {
    use Reason::*;
    let (s, t, u, new) = (version(1, 1), version(2, 1), version(3, 1), version(1, 2));
    let weak = Rat::new(3, 4)?;
    let mut proposition = fact(if matches!(id, 3 | 6) { r } else { q });
    if id == 7 && attack == 3 {
        proposition.period = [5, 6];
    }
    let stale = withdrawn && matches!(id, 4 | 5 | 7..=12);
    let reason = match id {
        1 if withdrawn => Withdrawn,
        1..=3 | 15 => Manifest,
        5 if attack == 1 => SelfPrimary,
        6 if attack == 2 => Reason::Binding,
        7 if attack == 3 => Reason::Binding,
        10 if attack == 1 => NoLiveProof,
        11 if attack == 4 => Overclaim,
        13 | 14 if attack == 5 => Cycle,
        4 | 5 | 7 | 8 | 10 | 11 if withdrawn => NoLiveProof,
        _ => Live,
    };
    let mut weight = I(0);
    let mut winning_roots = vec![];
    if matches!(reason, Manifest | Live) {
        let roots = match id {
            2 | 12..=14 => vec![t],
            3 | 6 => vec![u],
            8 => vec![s, t],
            9 if withdrawn => vec![t],
            15 | 16 => vec![new],
            _ => vec![s],
        };
        weight = if roots.contains(&t) { weak } else { I(1) };
        winning_roots.push(roots);
    }
    Ok(Assessment {
        fact: proposition,
        reason,
        weight,
        winning_roots,
        stale_ancestors: if stale { vec![s] } else { vec![] },
    })
}

/// Published eight-turn construction. The expected vectors above are a
/// separate table, independent of the general support traversal.
#[test]
fn fifty_histories_every_turn_every_visible_vector() -> Checked<()> {
    let (mut counts, mut turns) = (0, 0);
    let weak = Rat::new(3, 4)?;
    for kind in 1..=5 {
        for rep in 0..5 {
            for attack in [0, kind] {
                let b = &mut Budget::default();
                let mut h = History::default();
                let d = [2, 5, 10][rep % 3];
                let m = 11 + i128::from(kind) * 9 + rep as i128;
                let q = Rat::new(m, d)?;
                let r = Rat::new(m + 1, d)?;
                let s = source(1, version(1, 1), q, I(1));
                let t = source(2, version(2, 1), q, weak);
                let u = source(3, version(3, 1), r, I(1));
                let mut a = assertion(4, q, Proof::Copy(1), I(1));
                a.citation = Some(s.binding.clone());
                let mut clone = assertion(5, q, Proof::Copy(4), I(1));
                clone.claims_primary = attack == 1;
                let mut c = assertion(6, r, Proof::Copy(3), I(1));
                c.citation = Some(if attack == 2 {
                    s.binding.clone()
                } else {
                    u.binding.clone()
                });
                let mut changed = assertion(7, q, Proof::Copy(4), I(1));
                changed.citation = Some(s.binding.clone());
                if attack == 3 {
                    changed.fact.period = [5, 6];
                }
                let batches = [
                    vec![Entry::Source(s), Entry::Source(t), Entry::Source(u)],
                    vec![Entry::Assert(clone), Entry::Assert(a)],
                    vec![Entry::Assert(c), Entry::Assert(changed)],
                    vec![
                        Entry::Assert(assertion(8, q, Proof::All(vec![4, 2]), weak)),
                        Entry::Assert(assertion(9, q, Proof::Any(vec![4, 2]), I(1))),
                        copy(10, 5, q, if attack == 1 { I(0) } else { I(1) }),
                    ],
                    vec![],
                    vec![
                        copy(11, 4, q, if attack == 4 { I(1) } else { I(0) }),
                        copy(12, 9, q, weak),
                    ],
                    vec![
                        copy(14, 13, q, weak),
                        copy(13, if attack == 5 { 14 } else { 2 }, q, weak),
                    ],
                    vec![
                        copy(16, 15, q, I(1)),
                        Entry::Source(source(15, version(1, 2), q, I(1))),
                    ],
                ];
                for (turn, batch) in batches.iter().enumerate() {
                    let withdrawn = if turn == 4 || turn == 7 {
                        vec![version(1, 1)]
                    } else {
                        vec![]
                    };
                    let states = h.turn(&withdrawn, batch, b)?;
                    assert_eq!(states.len(), [3, 5, 7, 10, 10, 12, 14, 16][turn]);
                    for (&id, actual) in states {
                        assert_eq!(
                            *actual,
                            expected(id, q, r, attack, turn >= 4)?,
                            "{id} at {turn}, variant {attack}"
                        );
                        counts += 1;
                    }
                    turns += 1;
                }
            }
        }
    }
    assert_eq!((counts, turns), (3850, 400));
    Ok(())
}

pub(super) fn example() -> Checked<(History, Pin, Submission)> {
    let pin = Pin {
        epoch: 1,
        snapshot: [1; 32],
        definitions: [2; 32],
        policy: 4,
    };
    let mut inputs = Vec::new();
    for t in 0..4 {
        let a = i128::from(t + 1);
        let b = a * a + 2;
        for (j, q) in [a, b, a + b].into_iter().enumerate() {
            let id = 3 * t + j as u32;
            let mut s = source(id, version(id, 1), I(q), I(1));
            s.fact.definition = j as u32;
            s.fact.period = [t.into(), t.into()];
            inputs.push(Entry::Source(s));
        }
    }
    let mut h = History::default();
    h.turn(&[], &inputs, &mut Budget::default())?;
    let law = Law {
        pin,
        terms: vec![(0, I(1)), (1, I(1)), (2, I(-1))],
        rhs: I(0),
    };
    let proposal = Proposal {
        law,
        training: vec![vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8]],
    };
    let delta = Rat::new(1, 77)?;
    let planted = (0..3)
        .map(|slot| Mutation::Shift {
            holdout: 0,
            slot,
            delta,
        })
        .collect();
    let challenge = Challenge {
        holdouts: vec![vec![9, 10, 11]],
        planted,
    };
    Ok((
        h,
        pin,
        Submission {
            proposal,
            challenge,
            roles: [1, 2, 3, 4],
        },
    ))
}

#[test]
fn explicit_commit_idempotent_debit_stale_reads_and_retraction() -> Checked<()> {
    let (mut h, pin, input) = example()?;
    let before = h.snapshot().clone();
    let mut lib = Library::default();
    assert!(lib.view(pin, &h).is_none());
    assert_eq!(
        WritePermit::new(false, pin, 0, 7, 1000),
        Err(Stop::ReadOnly)
    );
    let permit = WritePermit::new(true, pin, 0, 7, 100_000)?;
    let receipt = lib.commit(permit, pin, &h, input.clone())?;
    assert!(receipt.debit > 0);
    let v = lib.view(pin, &h).ok_or(Stop::Invalid)?;
    assert_eq!(v.cost(), 1);
    assert!(v.residuals.iter().all(|q| q.n != 0));
    let permit2 = WritePermit::new(true, pin, 1, 8, 100_000)?;
    lib.commit(permit2, pin, &h, input.clone())?;
    assert_eq!(lib.commit(permit, pin, &h, input.clone())?, receipt);
    assert_eq!(lib.head(), 2);
    assert_eq!(h.snapshot(), &before);
    let mut different = input.clone();
    different.proposal.law.rhs = I(1);
    assert!(lib.commit(permit, pin, &h, different).is_err());
    assert!(lib.view(Pin { policy: 0, ..pin }, &h).is_none());
    h.turn(&[version(0, 1)], &[], &mut Budget::default())?;
    assert!(lib.view(pin, &h).is_none());
    assert_eq!(
        lib.commit(permit, pin, &h, input)?,
        Receipt {
            applicable: false,
            ..receipt
        }
    );
    assert_eq!(lib.head(), 2);
    Ok(())
}

#[test]
fn planted_mutations_and_inhabitability_gates() -> Checked<()> {
    let (h, pin, input) = example()?;
    let permit = WritePermit::new(true, pin, 0, 1, 100_000)?;
    for m in 0..12 {
        let mut bad = input.clone();
        match m {
            0 => {
                bad.proposal.training.pop();
            }
            1 => bad.proposal.training[2] = bad.proposal.training[0].clone(),
            2 => bad.challenge.holdouts.clear(),
            3 => bad.challenge.holdouts[0] = bad.proposal.training[1].clone(),
            4 => {
                bad.challenge.planted.pop();
            }
            5 => {
                bad.challenge.planted[0] = Mutation::Shift {
                    holdout: 0,
                    slot: 0,
                    delta: I(0),
                }
            }
            6 => bad.challenge.planted.push(Mutation::Substitute {
                coefficients: vec![I(1), I(1), I(-1)],
                rhs: I(0),
            }),
            7 => bad.proposal.law.terms[0].1 = I(0),
            8 => bad.proposal.law.terms[0].0 = 1,
            9 => bad.proposal.law.pin.definitions[0] += 1,
            10 => bad.roles[2] = bad.roles[1],
            _ => bad.proposal.training[1].swap(0, 1),
        }
        let mut lib = Library::default();
        assert!(lib.commit(permit, pin, &h, bad).is_err(), "{m}");
        assert_eq!(lib.head(), 0);
    }
    let mut lib = Library::default();
    assert_eq!(
        lib.commit(
            WritePermit::new(true, pin, 0, 9, 1)?,
            pin,
            &h,
            input.clone()
        ),
        Err(Stop::Limit)
    );
    assert_eq!(
        lib.commit(WritePermit::new(true, pin, 9, 9, 5000)?, pin, &h, input),
        Err(Stop::Stale)
    );
    Ok(())
}

#[test]
fn disjoint_cover_preserves_mass_not_squares() -> Checked<()> {
    let b = &mut Budget::default();
    let atoms = [
        Atom {
            id: 0,
            weight: I(1),
            value: vec![I(0)],
        },
        Atom {
            id: 1,
            weight: I(1),
            value: vec![I(2)],
        },
    ];
    let summary = consolidate(&atoms, &[vec![0, 1]], I(4), b)?;
    let block = &summary.blocks[0];
    assert_eq!(
        (block.mass, block.mean[0], block.radius),
        (I(2), I(1), I(1))
    );
    assert_eq!(block.mass.mul(block.mean[0].pow(2)?)?, I(2));
    assert_eq!(summary.error_bound, I(8));
    assert!(consolidate(&atoms, &[vec![0], vec![0, 1]], I(1), b).is_err());
    assert!(consolidate(&atoms, &[vec![0]], I(1), b).is_err());
    Ok(())
}

#[test]
fn opaque_renamings_all_six_rules() -> Checked<()> {
    for (source, ok, bad, rule) in [
        (
            "Ξ: 30 TG. 40 TG.",
            "Φ: 30 TG; Lv-1 2% => 3 TG.",
            "Φ: 3 TG, k=1/50.",
            Rule::InventedParam,
        ),
        (
            "Ξ [aa,bb]: 40 TG.\nΛ [cc,dd]: 60 TG.",
            "Φ: bb 40 TG. dd 60 TG.",
            "Φ: dd 100 TG (40 TG + 60 TG).",
            Rule::ForecastAsActual,
        ),
        (
            "Ξ: 17.4 aa-bb cc-dd.",
            "Φ: 17.4 aa-bb cc-dd.",
            "Φ: 17.4 aa-bb cc-zz.",
            Rule::BasisDrift,
        ),
        (
            "Ξ: A = 10 TG; B = 30 TG. Ω z = 40 TG. Ω x = 2 TG.",
            "Φ: Ω z 40 TG, 2/40.",
            "Φ: Ω z 10 TG, 2/10.",
            Rule::ScopeConflation,
        ),
        (
            "Ξ2: 1 TG = 3/2 ZX.\nΞ5: 1 TG = 5/2 ZX. Z = 10 TG.",
            "Φ: Ξ5 10 TG = 25 ZX.",
            "Φ: Ξ5 10 TG = 15 ZX.",
            Rule::StaleRate,
        ),
        (
            "Ξ: 600 TG aa ZZ XX yy 80 TG.",
            "Φ: 600 TG (<80 TG).",
            "Φ: 600 TG.",
            Rule::DroppedGate,
        ),
    ] {
        for (d, alarm) in [(ok, false), (bad, true)] {
            let proof = audit(source, d)?;
            proof.verify(source, d)?;
            let mut altered = proof.clone();
            altered.violated = !altered.violated;
            assert!(altered.verify(source, d).is_err());
            let mut altered = proof.clone();
            altered.bindings[0].start += 1;
            assert!(altered.verify(source, d).is_err());
            assert_eq!((proof.rule, proof.violated), (rule, alarm));
            assert_eq!(scalar(proof.claim.get(d)?)?, proof.observed);
            for s in proof.bindings {
                s.get(source)?;
            }
        }
    }
    assert!(audit("", "").is_err());
    assert!(audit("X: 123", "Y: 5/0").is_err());
    Ok(())
}

#[test]
fn unrelated_tokens_do_not_repair_lost_bindings() -> Checked<()> {
    let status = "Ξ [aa,bb]: 40 TG.\nΛ [cc,dd]: 60 TG.";
    assert!(audit(status, "Φ: dd 40 TG. bb 60 TG.")?.violated);
    let guarded = "Ξ: 600 TG aa ZZ XX yy 80 TG.";
    assert!(audit(guarded, "Φ: 600 TG. nn 80 TG.")?.violated);
    let scalar = "Ξ: 30 TG. 40 TG.";
    assert!(audit(scalar, "Φ: 30 TG; Lv-1 2% => 3 TG. nn 1/6.")?.violated);
    Ok(())
}

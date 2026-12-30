use super::*;
use crate::kernel::{
    Answer, Rat,
    origin_mus::{Conflict, Relation, Row, System},
};
use Why::{All, Any, Seed};

fn pairs(n: usize) -> Vec<Why> {
    let mut rules: Vec<_> = (0..2 * n).map(|i| Seed(i as u32)).collect();
    rules.extend((0..n).map(|i| Any(vec![i, i + n])));
    rules.push(All((2 * n..3 * n).collect()));
    rules
}
#[test]
fn t4_exponential_dnf_caps_before_enumeration() -> Checked<()> {
    let rules = pairs(28);
    let mut b = Budget::new(30_000, 10_000);
    let t = std::time::Instant::now();
    let mut index = Origins::compile(&rules, &mut b)?;
    assert_eq!(
        index.query(rules.len() - 1, 16, &mut b)?,
        OriginSets::AtLeast {
            k: 1 << 28,
            smallest: (0..28).collect()
        }
    );
    let elapsed = t.elapsed();
    eprintln!(
        "2^28 supports, {elapsed:?}, {} metered cells",
        10_000 - b.cells
    );
    assert!(elapsed < std::time::Duration::from_millis(50));
    assert!(b.cells > 5000);
    Ok(())
}

#[test]
fn layered_thirty_choices_have_one_small_proof_and_a_billion_alternatives() -> Checked<()> {
    let mut why = vec![Seed(0)];
    for i in 0..30 {
        let j = why.len();
        why.extend([
            Seed(2 * i + 1),
            Seed(2 * i + 2),
            All(vec![j - 1, j]),
            All(vec![j - 1, j + 1]),
            Any(vec![j + 2, j + 3]),
        ]);
    }
    let prior = why.len() - 1;
    why.extend([Seed(61), All(vec![prior, prior + 1])]);
    let target = why.len() - 1;
    let b = &mut Budget::default();
    let mut index = Origins::compile(&why, b)?;
    let OriginSets::AtLeast { k, smallest } = index.query(target, 1, b)? else {
        panic!()
    };
    assert_eq!((k, smallest.len()), (1 << 30, 32));
    let system = System {
        vars: 0,
        roots: (0..62).collect(),
        why,
        rows: vec![Row::sparse(
            0,
            &[],
            Relation::Equal,
            Rat::ONE,
            Some(target),
        )?],
    };
    let answer = system.core(b);
    system.verify(&answer, &mut Budget::default())?;
    let Answer::Refuted(Conflict::Core(c)) = answer else {
        panic!()
    };
    assert_eq!(c.keep.len(), 32);
    assert_eq!(c.without.len(), 32);
    assert!(c.keep.contains(&0) && c.keep.contains(&61));
    Ok(())
}

#[test]
fn ten_thousand_forward_references_use_a_worklist_not_the_call_stack() -> Checked<()> {
    let mut why: Vec<_> = (1..10_000).map(|i| All(vec![i])).collect();
    why.push(Seed(42));
    let system = System {
        vars: 0,
        roots: vec![42],
        why,
        rows: vec![Row::sparse(0, &[], Relation::Equal, Rat::ONE, Some(0))?],
    };
    let proof = system.core(&mut Budget::default());
    assert!(matches!(&proof, Answer::Refuted(Conflict::Core(c)) if c.keep==[42]));
    system.verify(&proof, &mut Budget::default())?;
    Ok(())
}

#[test]
fn saturated_count_and_shared_prefix_do_not_wrap_or_overcount() -> Checked<()> {
    let mut rules = vec![Seed(0)];
    for i in 0..64 {
        let j = rules.len();
        rules.extend([
            Seed(i * 2 + 1),
            Seed(i * 2 + 2),
            All(vec![j - 1, j]),
            All(vec![j - 1, j + 1]),
            Any(vec![j + 2, j + 3]),
        ]);
    }
    let b = &mut Budget::default();
    let mut index = Origins::compile(&rules, b)?;
    let OriginSets::AtLeast { k, smallest } = index.query(rules.len() - 1, 32, b)? else {
        panic!()
    };
    assert_eq!((k, smallest.len()), (1_u128 << 64, 65));
    let rules = pairs(128);
    let mut index = Origins::compile(&rules, b)?;
    assert!(matches!(
        index.query(rules.len() - 1, 1, b)?,
        OriginSets::AtLeast { k: u128::MAX, .. }
    ));
    Ok(())
}

#[test]
fn t5_query_q_then_p_and_unseeded_cycle() -> Checked<()> {
    let rules = [
        All(vec![1]),
        Any(vec![0, 2]),
        Seed(17),
        All(vec![4]),
        Any(vec![3]),
    ];
    let b = &mut Budget::default();
    let mut index = Origins::compile(&rules, b)?;
    for target in [1, 0, 1] {
        assert_eq!(
            index.query(target, 1, b)?,
            OriginSets::Exact(vec![vec![17]])
        );
    }
    assert_eq!(index.query(4, 1, b)?, OriginSets::Exact(vec![]));
    let system = System {
        vars: 0,
        roots: vec![17],
        why: rules.to_vec(),
        rows: vec![Row::sparse(0, &[], Relation::Equal, Rat::ONE, Some(0))?],
    };
    let result = system.core(b);
    system.verify(&result, b)?;
    assert!(matches!(result,Answer::Refuted(Conflict::Core(c)) if c.keep==[17]));
    Ok(())
}
#[test]
fn absorbed_and_aliased_derivations_are_not_new_origins() -> Checked<()> {
    let rules = [
        Seed(2),
        Seed(1),
        Seed(3),
        Any(vec![0, 1]),
        Any(vec![0, 2]),
        All(vec![3, 4]),
        Any(vec![5, 5]),
        All(vec![0, 1]),
        Any(vec![7, 0]),
    ];
    let b = &mut Budget::default();
    let mut index = Origins::compile(&rules, b)?;
    assert_eq!(
        index.query(6, 2, b)?,
        OriginSets::Exact(vec![vec![1, 3], vec![2]])
    );
    assert_eq!(
        index.query(6, 1, b)?,
        OriginSets::AtLeast {
            k: 2,
            smallest: vec![2]
        }
    );
    assert_eq!(index.query(8, 1, b)?, OriginSets::Exact(vec![vec![2]]));
    assert!(Origins::compile(&[Any(vec![1])], b).is_err());
    assert!(matches!(
        Origins::compile(&rules, &mut Budget::new(10, 1)),
        Err(Stop::Limit)
    ));
    Ok(())
}
#[test]
fn monotone_diagrams_match_brute_force_including_cycles() -> Checked<()> {
    for case in 0..128usize {
        let mut rules: Vec<_> = (0..5).map(Seed).collect();
        for j in 0..7 {
            let refs = vec![
                (case + j) % 5,
                (case / 3 + j * 5) % 12,
                (case + j * 7 + 1) % 12,
            ];
            rules.push(if case & (1 << j) == 0 {
                Any(refs)
            } else {
                All(refs)
            });
        }
        let b = &mut Budget::default();
        let mut index = Origins::compile(&rules, b)?;
        let mut table = Vec::new();
        for mask in 0..32 {
            let mut v = [false; 12];
            for _ in 0..12 {
                for (i, r) in rules.iter().enumerate() {
                    v[i] = match r {
                        Seed(s) => mask & (1 << s) != 0,
                        All(js) => js.iter().all(|&j| v[j]),
                        Any(js) => js.iter().any(|&j| v[j]),
                    };
                }
            }
            table.push(v);
        }
        for (i, _) in rules.iter().enumerate().skip(5) {
            let mut expected = vec![];
            for mask in 0..32usize {
                let support: Vec<u32> = (0..5).filter(|j| mask & (1usize << j) != 0).collect();
                if table[mask][i] && support.iter().all(|j| !table[mask ^ (1usize << j)][i]) {
                    expected.push(support);
                }
            }
            expected.sort_unstable();
            assert_eq!(index.query(i, 32, b)?, OriginSets::Exact(expected));
        }
    }
    Ok(())
}

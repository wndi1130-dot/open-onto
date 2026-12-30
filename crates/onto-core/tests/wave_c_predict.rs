#![forbid(unsafe_code)]
use onto_core::{
    predict::{self, Example, Port},
    rat::{BoxQ, Rat, Stop},
};
use std::collections::BTreeSet;

fn b(i: i128) -> BoxQ {
    BoxQ::point(Rat::integer(i))
}
#[test]
fn normalization_is_scale_invariant() {
    let z = predict::energy(b(7), b(7), Rat::ONE).unwrap();
    assert!(z.degenerate && z.direction.is_none());
    let a = predict::energy(b(7), b(8), Rat::ONE).unwrap();
    let c = predict::energy(b(70), b(80), Rat::integer(10)).unwrap();
    assert_eq!((a.parallax, a.e_exact), (c.parallax, c.e_exact));
    assert_eq!(a.direction, Some(-1));
    assert_eq!(predict::energy(b(0), b(1), Rat::ZERO), Err(Stop::Invalid));
}

fn designs(copy: bool) -> Vec<Example> {
    (0..128)
        .map(|i| {
            let mut y: Port = [0; 16];
            y[(i / 4) % 16] = if i < 64 { 4 } else { -4 };
            let x = if copy { y } else { y.map(|a| a * 2) };
            Example {
                target: y,
                context: x,
                shared: [false; 16],
                origins: BTreeSet::from([format!("o{i}")]),
            }
        })
        .collect()
}
#[test]
fn copy_and_mean_collapse_are_withheld_at_full_rank() {
    let mut rows = designs(true);
    let r = predict::jepa(&rows, true);
    assert_eq!(r.r_eff, Some(Rat::integer(16)));
    assert!(r.held_out_r2.unwrap().n > 0);
    assert_eq!(r.ablated_r2, Some(Rat::ZERO));
    assert!(r.hints.is_empty() && r.reason.is_some());
    for r in &mut rows {
        r.context = [0; 16];
    }
    assert_eq!(predict::jepa(&rows, true).held_out_r2, Some(Rat::ZERO));
}
#[test]
fn held_out_skill_survives_ablation_and_is_deterministic() {
    let rows = designs(false);
    let r = predict::jepa(&rows, true);
    assert!(r.reason.is_none(), "{r:?}");
    assert!(r.ablated_r2.unwrap().n > 0);
    assert_eq!(r.hints.len(), 128);
    assert_eq!(r, predict::jepa(&rows, true));
    assert!(
        predict::jepa(&rows[..31], true)
            .reason
            .unwrap()
            .contains("32")
    );
    assert_eq!(
        predict::jepa(&rows, false).reason.as_deref(),
        Some("disabled")
    );
}
#[test]
fn overlapping_ancestry_is_transitive() {
    let mut rows = designs(false);
    rows[0].origins.insert("ancestor".into());
    rows[1].origins.extend(["ancestor".into(), "bridge".into()]);
    rows[2].origins.insert("bridge".into());
    let f = predict::origin_folds(&rows).unwrap();
    assert_eq!(f[0], f[1]);
    assert_eq!(f[1], f[2]);
    for r in &mut rows {
        r.origins.insert("same".into());
    }
    assert!(predict::jepa(&rows, true).hints.is_empty());
}

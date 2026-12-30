use onto_core::complex::{Complex, Witness};
use onto_core::rat::Stop;

#[test]
fn witnessed_cells_and_dual_cochains() {
    let edges = vec![vec![0, 1], vec![0, 2], vec![1, 2]];
    let mut k4 = edges.clone();
    k4.extend([vec![0, 3], vec![1, 3], vec![2, 3]]);
    let shell = vec![vec![0, 1, 2], vec![0, 1, 3], vec![0, 2, 3], vec![1, 2, 3]];
    for (facets, expected, ranks) in [
        (edges, (1, 0), [2, 0, 0]),
        (vec![vec![0, 1, 2]], (0, 0), [2, 1, 0]),
        (k4, (3, 0), [3, 0, 0]),
        (shell, (0, 1), [3, 3, 0]),
        (vec![vec![0, 1, 2, 3]], (0, 0), [3, 3, 1]),
    ] {
        let c = Complex::from_facets(&facets).unwrap();
        let h = c.homology().unwrap();
        assert_eq!((h.beta1, h.beta2), expected);
        assert_eq!(h.ranks, ranks);
        assert_eq!(h.witnesses.len(), expected.0 + expected.1);
        for w in &h.witnesses {
            assert!(c.verify(w));
            let mut bad = w.clone();
            bad.cochain.clear();
            assert!(!c.verify(&bad));
            bad = w.clone();
            bad.cycle.pop();
            assert!(!c.verify(&bad));
        }
    }
    let solid = Complex::from_facets(&[vec![0, 1, 2, 3]]).unwrap();
    assert!(!solid.verify(&Witness {
        dimension: 2,
        cycle: vec![0, 1, 2, 3],
        cochain: vec![0]
    }));
}

#[test]
fn rejects_missing_faces_and_packs_multiple_words() {
    assert_eq!(Complex::new(&[vec![0, 1, 2]]).unwrap_err(), Stop::Missing);
    assert!(Complex::from_facets(&[vec![1, 1]]).is_err());
    let ring: Vec<_> = (0..131).map(|i| vec![i, (i + 1) % 131]).collect();
    let c = Complex::from_facets(&ring).unwrap();
    let h = c.homology().unwrap();
    assert_eq!(h.beta1, 1);
    assert_eq!(h.witnesses[0].cycle.len(), 131);
    assert!(c.verify(&h.witnesses[0]));
}

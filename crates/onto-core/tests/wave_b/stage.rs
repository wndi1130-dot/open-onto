use super::{Ledger, conservation};

fn stage_ledger(rows: &[[i32; 3]]) -> Ledger {
    let mut ledger = Ledger::default();
    for (i, row) in rows.iter().enumerate() {
        let year = 2020 + i;
        for (name, value) in ["blorx", "skarn", "velm"].into_iter().zip(row) {
            ledger.reading(
                &format!("{name}{year}"),
                &format!("Zara reported {name} of {value}.00 kg in {year}."),
                &format!("Zara|{name}|stock|{year}|{value}.00 kg|reported|none|none|reported"),
            );
        }
    }
    ledger
}

#[test]
fn held_out_prediction_is_not_a_hard_finding() {
    let ledger = stage_ledger(&[[1, 10, 11], [2, 30, 32], [4, 20, 24], [8, 51, 57]]);
    let report = conservation::conserve(&ledger.state, None, &ledger.texts).unwrap();
    let [p] = report.balances.stage_predictions.as_slice() else {
        panic!("{:?}", report.balances.stage_predictions);
    };
    assert_eq!(p.assumption_cost, 1);
    assert_eq!(p.training.len(), 9);
    assert_eq!(p.residual.sign(), 1);
    assert_eq!(p.stressed.sign(), 1);
    assert!(report.balances.findings.is_empty());
}

#[test]
fn collinear_or_mutated_training_cannot_license_a_prediction() {
    for rows in [
        [[1, 2, 3], [2, 4, 6], [3, 6, 9], [4, 8, 11]],
        [[1, 10, 11], [2, 30, 33], [4, 20, 24], [8, 51, 57]],
    ] {
        let ledger = stage_ledger(&rows);
        let report = conservation::conserve(&ledger.state, None, &ledger.texts).unwrap();
        assert!(report.balances.stage_predictions.is_empty());
    }
}

#[test]
fn independent_observers_need_a_consistent_in_document_witness() {
    for (second, expected) in [(17, 1), (25, 0)] {
        let mut ledger = Ledger::default();
        let body = format!("Zara reported blorx in 2020 by krel 17 kg and by plim {second} kg.");
        ledger.add(
            "paired",
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\n\
                 M|Zara|blorx|stock|2020|17 kg|krel|none|none|reported\n\
                 M|Zara|blorx|stock|2020|{second} kg|plim|none|none|reported"
            ),
        );
        for (basis, value) in [("krel", 15), ("plim", 27)] {
            ledger.reading(
                basis,
                &format!("Zara reported blorx in 2021 by {basis} as {value} kg."),
                &format!("Zara|blorx|stock|2021|{value} kg|{basis}|none|none|reported"),
            );
        }
        let report = conservation::conserve(&ledger.state, None, &ledger.texts).unwrap();
        let found: Vec<_> = report
            .balances
            .findings
            .iter()
            .filter(|f| f.title.starts_with("ProvenanceParallax"))
            .collect();
        assert_eq!(found.len(), expected);
        for f in found {
            assert_eq!(f.assumption_cost, 1);
            assert_eq!(f.statements.len(), 3);
        }
    }
}

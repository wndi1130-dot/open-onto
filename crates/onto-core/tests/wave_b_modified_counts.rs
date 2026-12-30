#![forbid(unsafe_code)]

use onto_core::{model::CellValue, units::parse_measure};

#[test]
fn modified_counts_require_a_concrete_head_and_a_non_metric_modifier() {
    for raw in [
        "30.0 metric units",
        "31 discontinued unit",
        "31 metric patients",
    ] {
        assert!(parse_measure(raw).is_err(), "{raw}");
    }
    let CellValue::Measure { unit, .. } = parse_measure("31 discontinued patients").unwrap() else {
        panic!("expected a count");
    };
    assert_eq!(unit.as_deref(), Some("patients"));
}

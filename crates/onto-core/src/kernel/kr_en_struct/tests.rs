use super::*;
use ParseError::*;
const I: fn(i128) -> Rat = Rat::integer;

#[test]
fn manjin_staircase_exact_gap_certificate() -> Parse<()> {
    let runs = parse_manjin("1조 5,000억 3,200만원")?;
    assert_eq!(runs.len(), 1);
    let c = &runs[0];
    c.verify()?;
    assert_eq!(
        c.terms.iter().map(|t| t.exponent).collect::<Vec<_>>(),
        [12, 8, 4]
    );
    assert_eq!(c.unit.as_deref(), Some("원"));
    assert_eq!(c.value, I(1_500_032_000_000));
    assert_eq!(
        parse_cell("1경 2조 3억 4만 5원")?.value(),
        I(10_002_000_300_040_005)
    );
    Ok(())
}
#[test]
fn ascent_repeated_and_spliced_fields_segment() -> Parse<()> {
    let runs = parse_manjin("5,000억 1조")?;
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].value, I(500_000_000_000));
    assert_eq!(runs[1].value, I(1_000_000_000_000));
    assert_eq!(runs[1].boundary_before, Some(Boundary::Ascent));
    assert_eq!(parse_manjin("2만3억")?.len(), 2);
    assert_eq!(
        parse_manjin("1억2억")?[1].boundary_before,
        Some(Boundary::RepeatedPlace)
    );
    assert_eq!(parse_cell("2만3억"), Err(AdjacentQuantities));
    Ok(())
}
#[test]
fn strict_relative_gap_is_not_a_fixed_four_digit_rule() -> Parse<()> {
    assert_eq!(parse_manjin("1조 99,999,999만")?.len(), 1);
    assert_eq!(
        parse_manjin("1조 100,000,000만")?[1].boundary_before,
        Some(Boundary::CoefficientGap)
    );
    assert_eq!(
        parse_manjin("1조 10,000억")?[1].boundary_before,
        Some(Boundary::CoefficientGap)
    );
    assert_eq!(parse_cell("15,000억")?.value(), I(1_500_000_000_000));
    Ok(())
}
#[test]
fn reject_forged_manjin_values_order_and_multipliers() -> Parse<()> {
    let good = &parse_manjin("4조9억")?[0];
    let mut c = good.clone();
    c.value = I(2);
    assert_eq!(c.verify(), Err(InvalidCertificate));
    c.terms[1].coefficient = I(10000);
    assert_eq!(c.verify(), Err(CoefficientGap));
    c.terms.swap(0, 1);
    assert_eq!(c.verify(), Err(Order));
    assert_eq!(parse_cell("5백억천만"), Err(Order));
    Ok(())
}
#[test]
fn composite_scales_fractions_and_hanja() -> Parse<()> {
    for (s, n) in [
        ("5천만원", 50_000_000),
        ("1억5천만원", 150_000_000),
        ("1조2천억원", 1_200_000_000_000),
        ("3兆2,500億", 3_250_000_000_000),
        ("0.125억", 12_500_000),
        ("0.2 million", 200_000),
    ] {
        assert_eq!(parse_cell(s)?.value(), I(n), "{s}");
    }
    Ok(())
}
#[test]
fn small_places_form_one_bounded_coefficient_before_a_large_place() -> Parse<()> {
    for (text, plain) in [
        ("1조 2천3백4십5억원", "1조 2,345억원"),
        ("1億2千3百萬元", "1億2,300萬元"),
        ("△2천3만원", "△2,003만원"),
        ("1억 2천3백4십5원", "1억 2,345원"),
        ("1만 2천 3백 4십 5원", "12,345원"),
    ] {
        assert_eq!(parse_cell(text)?, parse_cell(plain)?, "{text}");
    }
    let c = &parse_manjin("1조2천3백4십5억")?[0];
    c.verify()?;
    assert_eq!(c.terms.len(), 2);
    assert_eq!(
        c.terms[1],
        Term {
            coefficient: I(2345),
            exponent: 8
        }
    );
    assert_eq!(parse_cell("1조10천2백억"), Err(AdjacentQuantities));
    assert_eq!(parse_cell("1조2천10백억"), Err(AdjacentQuantities));
    Ok(())
}
#[test]
fn an_attached_exponent_cannot_silently_become_a_unit() -> Parse<()> {
    for text in ["1e3", "2E-4", "3.5e+20", "5e9원", "3.1E1%"] {
        assert_eq!(parse_cell(text), Err(BadNumber));
    }
    assert_eq!(
        parse_cell("1 e3")?,
        Quantity::Amount {
            value: I(1),
            unit: Some("e3".into())
        }
    );
    Ok(())
}
#[test]
fn equivalent_width_jamo_and_format_controls() -> Parse<()> {
    assert_eq!(
        parse_cell("１，２３４억５００만")?,
        parse_cell("1,234억500만")?
    );
    assert_eq!(
        parse_cell("5\u{200b}\u{110b}\u{1165}\u{11a8}")?,
        parse_cell("5억")?
    );
    assert_eq!(parse_cell("1\u{2060}2,3\u{feff}00")?.value(), I(12300));
    assert_eq!(parse_rate("２％\u{200b}ｐ")?, parse_rate("2%p")?);
    assert_eq!(parse_unit_declaration("단위: \u{3164}"), Err(InvalidUnit));
    Ok(())
}
#[test]
fn grouping_decimal_and_overflow_are_fail_closed() {
    for s in [
        "1,23원",
        "1,000,00억",
        "10,",
        "1.0,0",
        "1..0",
        "3.4.0",
        "1,.5",
    ] {
        assert!(parse_cell(s).is_err(), "{s}");
    }
    assert_eq!(parse_cell("1,23원"), Err(CommaGroup));
    assert_eq!(
        parse_cell(&format!("{}경", i128::MAX)),
        Err(Arithmetic(Stop::Overflow))
    );
    assert_eq!(parse_cell(&"9".repeat(129)), Err(TooLong));
}
#[test]
fn glyphs_negate_the_full_staircase() -> Parse<()> {
    for glyph in ["△", "▲", "−", "-"] {
        let q = parse_cell(&format!("{glyph} 1조 2,500억"))?;
        assert_eq!(q.value(), I(-1_250_000_000_000));
    }
    assert_eq!(parse_cell("(1,234)")?.value(), I(-1234));
    assert_eq!(parse_rate("△3%p")?.value(), Rat::new(-3, 100)?);
    Ok(())
}
#[test]
fn conflicting_or_unbound_sign_is_not_a_value() {
    assert_eq!(parse_cell("△"), Err(MissingMagnitude));
    for s in ["▲-2", "▼−4", "△▲7", "(-7)", "--3", "(+)"] {
        assert_eq!(parse_cell(s), Err(SignConflict));
    }
    assert!(parse_cell("—").is_err());
}
#[test]
fn percent_point_and_basis_point_are_three_incompatible_kinds() -> Parse<()> {
    let rate = parse_rate("1%")?;
    let pp = parse_rate("1%p")?;
    let bp = parse_rate("100 bp")?;
    for (x, y) in [(rate, pp), (rate, bp), (bp, pp)] {
        assert_eq!(x.value(), y.value());
        assert_eq!(x.checked_add(y), Err(RateMismatch));
        assert_eq!(y.cmp_checked(x), Err(RateMismatch));
    }
    assert_eq!(
        bp.checked_add(parse_rate("▲25bp")?)?,
        RateDelta::BasisPointDelta(Rat::new(3, 400)?)
    );
    assert_eq!(parse_rate("2%CI"), Err(RateMismatch));
    Ok(())
}
#[test]
fn inner_unit_overrides_caption_without_double_scale() -> Parse<()> {
    let mut scope = TableScope::default();
    scope.declare(Scope::Table, "(단위：백만원)")?;
    assert_eq!(scope.parse_cell("1,234")?.value(), I(1_234_000_000));
    assert_eq!(scope.parse_cell("1,234천원")?.value(), I(1_234_000));
    assert_eq!(scope.parse_cell("△2억원")?.value(), I(-200_000_000));
    scope.declare(Scope::Column, "단위: 천원")?;
    assert_eq!(scope.parse_cell("5")?.value(), I(5000));
    Ok(())
}
#[test]
fn incomparable_declarations_need_a_deeper_cell() -> Parse<()> {
    let mut scope = TableScope::default();
    scope.declare(Scope::Table, "in USD millions")?;
    let q = scope.parse_cell("3.25")?;
    assert_eq!(
        q,
        Quantity::Amount {
            value: I(3_250_000),
            unit: Some("USD".into())
        }
    );
    scope.declare(Scope::Column, "in USD thousands")?;
    scope.declare(Scope::Row, "단위: 천원")?;
    assert_eq!(scope.parse_cell("2"), Err(ScopeConflict));
    assert_eq!(scope.parse_cell("2천원")?.value(), I(2000));
    scope.declare(Scope::Cell, "in USD billions")?;
    assert_eq!(scope.parse_cell("2")?.value(), I(2_000_000_000));
    assert_eq!(
        scope.declare(Scope::Cell, "in USD millions"),
        Err(ScopeConflict)
    );
    Ok(())
}
#[test]
fn suffix_and_same_cell_annotation_must_agree_on_dimension() -> Parse<()> {
    let mut scope = TableScope::default();
    scope.declare(Scope::Cell, "in QX millions")?;
    assert_eq!(scope.parse_cell("1천QX")?.value(), I(1_000));
    assert_eq!(
        scope.parse_cell("1조2천3백억QX")?.value(),
        I(1_230_000_000_000)
    );
    for bad in ["2MX", "2천MX", "2%", "2bp", "4 qx"] {
        assert_eq!(scope.parse_cell(bad), Err(ScopeConflict));
    }
    let mut rate = TableScope::default();
    rate.declare(Scope::Cell, "단위: %p")?;
    assert_eq!(rate.parse_cell("2%p")?, rate.parse_cell("2")?);
    for bad in ["2%", "2bp", "2천원", "2 ZQ"] {
        assert_eq!(rate.parse_cell(bad), Err(ScopeConflict));
    }
    Ok(())
}
#[test]
fn percent_table_inheritance_applies_scaling_once() -> Parse<()> {
    let mut scope = TableScope::default();
    scope.declare(Scope::Table, "단위: %")?;
    let q = scope.parse_cell("15.0")?;
    assert_eq!(q, scope.parse_cell("15%")?);
    assert_eq!(q.value(), Rat::new(3, 20)?);
    assert_eq!(
        scope.parse_cell("15%p")?,
        Quantity::Rate(RateDelta::PercentagePointDelta(Rat::new(3, 20)?))
    );
    assert!(scope.parse_cell("15%p%").is_err());
    Ok(())
}
#[test]
fn fx_direction_is_structural_and_reversible() -> Parse<()> {
    let q = parse_fx("1 USD = 1,380.50 KRW")?;
    assert_eq!(q, parse_fx("1,380.50 KRW/USD")?);
    assert_eq!(q.convert("USD", "KRW", I(2))?, I(2761));
    assert_eq!(q.convert("KRW", "USD", I(2761))?, I(2));
    assert_eq!(q.convert("KRW", "Z", I(0)), Err(IncompatibleUnits));
    assert_eq!(FxQuote::disambiguate("USD/KRW", q.rate, &q)?, q);
    assert_eq!(FxQuote::disambiguate("KRW/USD", q.rate, &q)?, q);
    assert_eq!(parse_fx("1달러 = 1,300원")?.rate, I(1300));
    Ok(())
}
#[test]
fn fx_ambiguity_no_default_or_magnitude_heuristic() -> Parse<()> {
    let pair = "X/Y";
    assert_eq!(parse_fx("X/Y = 1500"), Err(AmbiguousFx));
    let unit = FxQuote::slash(pair, I(1), SlashConvention::UnitsPerBase)?;
    assert_eq!(FxQuote::disambiguate(pair, I(1), &unit), Err(AmbiguousFx));
    assert_eq!(
        FxQuote::disambiguate(pair, I(99), &unit),
        Err(IncompatibleUnits)
    );
    for s in ["1 X = 0 Y", "0 X = 5 Y", "1 X = 1 X", "1 A/B/C", "2 X /"] {
        assert!(parse_fx(s).is_err());
    }
    Ok(())
}
#[test]
fn fx_exact_period_kind_no_chains_or_conflicting_declarations() -> Parse<()> {
    let tagged = |kind, s| -> Parse<_> {
        Ok(TaggedQuote {
            period: 2,
            kind,
            fx: parse_fx(s)?,
        })
    };
    let mut quotes = vec![
        tagged(1, "2 Y/X")?,
        tagged(2, "3 Y/X")?,
        tagged(1, "5 Z/Y")?,
    ];
    assert_eq!(convert_at(&quotes, 2, 2, "X", "Y", I(7))?, I(21));
    assert_eq!(convert_at(&quotes, 2, 1, "X", "Z", I(1)), Err(AmbiguousFx));
    assert_eq!(convert_at(&quotes, 1, 1, "X", "Y", I(7)), Err(AmbiguousFx));
    quotes.push(tagged(1, "9 Y/X")?);
    assert_eq!(convert_at(&quotes, 2, 1, "X", "Y", I(0)), Err(AmbiguousFx));
    Ok(())
}
#[test]
fn opaque_symbol_renaming_invariance() -> Parse<()> {
    for symbol in ["원", "뷁", "믜하", "USD", "Zyx", "弗"] {
        let mut scope = TableScope::default();
        scope.declare(Scope::Table, &format!("단위: 백만{symbol}"))?;
        assert_eq!(scope.parse_cell("7.25")?.value(), I(7_250_000));
        assert_eq!(scope.parse_cell(&format!("7천{symbol}"))?.value(), I(7000));
        assert_eq!(
            parse_fx(&format!("2 {symbol} = 3 Q"))?.rate,
            Rat::new(3, 2)?
        );
    }
    Ok(())
}
#[test]
fn mixed_radix_matches_independent_horner_sum() -> Parse<()> {
    for a in 0..10 {
        for b in [0, 1, 75, 9999] {
            for c in [0, 2, 100, 9999] {
                for d in [1, 4567, 9999] {
                    let s = format!("{a}조{b}억{c}만{d}뷁");
                    assert_eq!(
                        parse_cell(&s)?.value(),
                        I(((a * 10000 + b) * 10000 + c) * 10000 + d)
                    );
                }
            }
        }
    }
    Ok(())
}

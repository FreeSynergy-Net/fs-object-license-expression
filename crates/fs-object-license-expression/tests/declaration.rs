//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head. Plus the accept and refuse rows of the foreign reader.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_license_expression::{
    EXPRESSION_MAX, LicenseExpression, LicenseExpressionKind, LicenseExpressionProblem,
};

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_license_expression_kind() {
    assert_eq!(
        declaration_of::<LicenseExpressionKind>(),
        Declaration::new(Marking::Open, Sight::Everyone, AiCeiling::Read)
    );
    assert_eq!(LicenseExpressionKind::VERSION, 1);
    assert_eq!(LicenseExpressionKind::NAME, "license-expression");
}

#[test]
fn the_kind_makes_an_object_from_a_good_text_and_refuses_a_bad_one() {
    assert!(Object::<LicenseExpressionKind>::make(id(), "MIT OR Apache-2.0").is_ok());
    assert!(Object::<LicenseExpressionKind>::make(id(), "").is_err());
    assert!(Object::<LicenseExpressionKind>::make(id(), "MIT OR").is_err());
}

#[test]
fn good_expressions_are_accepted_and_trimmed() {
    for good in [
        "MIT",
        "Apache-2.0 OR MIT",
        "(MIT AND BSD-3-Clause) OR GPL-2.0-only",
        "GPL-3.0-or-later WITH GCC-exception-3.1",
    ] {
        let parsed = LicenseExpression::parse(&format!("  {good} ")).expect(good);
        assert_eq!(parsed.as_str(), good);
    }
}

#[test]
fn what_the_foreign_reader_refuses_is_refused() {
    for bad in [
        "MIT OR",
        "(MIT",
        "MIT AND AND ISC",
        "NotALicense-9.9",
        "mit license",
        "MIT/Apache-2.0",
    ] {
        assert_eq!(
            LicenseExpression::parse(bad),
            Err(LicenseExpressionProblem::Syntax),
            "{bad}"
        );
    }
}

#[test]
fn an_empty_or_huge_text_is_refused_before_parsing() {
    assert_eq!(
        LicenseExpression::parse("   "),
        Err(LicenseExpressionProblem::Empty)
    );
    let huge = "MIT OR ".repeat(EXPRESSION_MAX);
    assert_eq!(
        LicenseExpression::parse(&huge),
        Err(LicenseExpressionProblem::TooLong)
    );
}

#[test]
fn the_licenses_are_named_by_id_once_each_and_without_the_exception() {
    let parsed = LicenseExpression::parse(
        "(MIT OR Apache-2.0) AND MIT AND GPL-3.0-or-later WITH GCC-exception-3.1",
    )
    .expect("valid");
    assert_eq!(
        parsed.license_ids(),
        ["MIT", "Apache-2.0", "GPL-3.0-or-later"]
    );
}

#[test]
fn one_expression_has_one_spelling() {
    let plain = LicenseExpression::parse("(MIT OR Apache-2.0) AND ISC").expect("valid");
    for spelled in [
        "(MIT  OR Apache-2.0)\tAND   ISC",
        "( MIT OR Apache-2.0 ) AND ISC",
        " (MIT OR Apache-2.0) AND ISC\n",
    ] {
        assert_eq!(
            LicenseExpression::parse(spelled).expect(spelled),
            plain,
            "{spelled}"
        );
    }
}

#[test]
fn a_bracket_after_a_word_has_one_spelling() {
    let spaced = LicenseExpression::parse("MIT AND (ISC OR Apache-2.0)").expect("valid");
    assert_eq!(
        LicenseExpression::parse("MIT AND(ISC OR Apache-2.0)").expect("valid"),
        spaced
    );
    assert_eq!(
        LicenseExpression::parse("MIT AND( ISC OR Apache-2.0 )").expect("valid"),
        spaced
    );
}

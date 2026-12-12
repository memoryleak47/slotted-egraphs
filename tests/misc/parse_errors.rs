use crate::*;

#[test]
fn truncated_patterns_are_errors_not_panics() {
    for text in [
        "",
        "(add",
        "(add ?a",
        "(add ?a ?b",
        "?a[",
        "(add ?a ?b)[?x",
        "(add ?a ?b)[?x :=",
        "(add ?a ?b)[?x := ?y",
    ] {
        assert!(Pattern::<Arith>::parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn parse_errors_can_be_named_outside_the_crate() {
    assert!(matches!(
        Pattern::<Arith>::parse("("),
        Err(slotted_egraphs::ParseError::UnexpectedEnd)
    ));
}

#[test]
fn an_overflowing_slot_name_is_not_a_panic_and_not_slot_zero() {
    for text in ["(var $1073741824)", "(var $4294967295)", "(var $f1073741824)"] {
        let parsed = Pattern::<Arith>::parse(text).expect(text);
        assert_ne!(parsed, Pattern::<Arith>::parse("(var $0)").unwrap(), "{text}");
    }
}

fn nested(depth: usize) -> String {
    format!("{}?a{}", "(app ?b ".repeat(depth), ")".repeat(depth))
}

#[test]
fn moderately_deep_patterns_parse() {
    assert!(Pattern::<Arith>::parse(&nested(100)).is_ok());
}

#[test]
fn absurdly_deep_patterns_are_an_error_not_a_stack_overflow() {
    assert!(matches!(
        Pattern::<Arith>::parse(&nested(100_000)),
        Err(slotted_egraphs::ParseError::TooDeep)
    ));
}

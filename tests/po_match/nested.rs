use super::*;

#[test]
fn parse_po_builds_an_order_pattern_from_an_ellipsis() {
    let p = Pattern::<PoLang>::parse_po("(po ... 5 ...)", po_of).unwrap();
    let Pattern::Po { tokens, .. } = &p else {
        panic!("expected Pattern::Po, got {p:?}");
    };
    assert!(matches!(
        tokens.as_slice(),
        [PoToken::Ellipsis, PoToken::Elem(_), PoToken::Ellipsis]
    ));
    assert_eq!(p.to_string(), "(po ... 5 ...)");
}

#[test]
fn plain_parse_still_rejects_an_ellipsis() {
    assert!(Pattern::<PoLang>::parse("(po ... 5)").is_err());
}

#[test]
fn an_order_pattern_without_an_ellipsis_stays_an_enode() {
    let p = Pattern::<PoLang>::parse_po("(po 5 6)", po_of).unwrap();
    assert!(matches!(p, Pattern::ENode(..)));
}

#[test]
fn an_ellipsis_outside_an_order_is_an_error() {
    match Pattern::<PoLang>::parse_po("(pair ... 5)", po_of) {
        Err(ParseError::EllipsisNotInOrder(op)) => assert_eq!(op, "pair"),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_bare_ellipsis_is_an_error() {
    assert!(Pattern::<PoLang>::parse_po("...", po_of).is_err());
}

fn count(first: &str, pattern: &str) -> usize {
    let mut eg = EGraph::<PoLang>::default();
    let inner = add_po(&mut eg, &["5", "6", "7"], &[(0, 1)]);
    let first = eg.add_expr(RecExpr::parse(first).unwrap());
    eg.add(PoLang::Pair(first, inner));
    let pattern = Pattern::parse_po(pattern, po_of).unwrap();
    ematch_all(&eg, &pattern).len()
}

#[test]
fn a_variable_bound_outside_constrains_the_tokens_inside() {
    assert_eq!(count("7", "(pair ?c (po ... ?c ...))"), 1);
    assert_eq!(count("8", "(pair ?c (po ... ?c ...))"), 0);
}

#[test]
fn the_order_of_the_node_is_respected() {
    assert_eq!(count("7", "(pair ?c (po ... 5 ... 6 ...))"), 1);
    assert_eq!(count("7", "(pair ?c (po ... 6 ... 5 ...))"), 0);
}

#[test]
fn a_pattern_without_enough_elements_matches_nothing() {
    assert_eq!(count("7", "(pair ?c (po ... 5 ... 6 ... 7 ... 8 ...))"), 0);
}

#[test]
fn adjacent_ellipses_equal_one() {
    let one = count("7", "(pair ?c (po ... 5 ...))");
    assert_eq!(one, 1);
    assert_eq!(count("7", "(pair ?c (po ... ... 5 ...))"), one);
}

#[test]
fn a_leading_token_must_be_available_first() {
    assert_eq!(count("7", "(pair ?c (po 5 ...))"), 1);
    assert_eq!(count("7", "(pair ?c (po 6 ...))"), 0);
}

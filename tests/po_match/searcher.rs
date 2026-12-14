use super::*;

fn po_search(eg: &EGraph<PoLang>, tokens: &[&str]) -> Vec<PoMatch> {
    let searcher = PoSearcher {
        pattern: po_tokens(tokens),
        get_po: po_of,
    };
    searcher.search(eg)
}

fn sorted_assignments(ms: &[PoMatch]) -> Vec<Vec<usize>> {
    let mut out: Vec<_> = ms.iter().map(|m| m.assignment.clone()).collect();
    out.sort();
    out
}

#[test]
fn po_search_respects_order() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["5", "7"], &[(0, 1)]);
    assert_eq!(po_search(&eg, &["5", "7"]).len(), 1);
    assert_eq!(po_search(&eg, &["7", "5"]).len(), 0);
}

#[test]
fn po_search_slot_consistency() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["(inc $x)", "(inc $y)"], &[]);
    assert_eq!(po_search(&eg, &["(inc $a)", "(inc $a)"]).len(), 0);

    let mut eg = EGraph::default();
    add_po(&mut eg, &["(inc $x)", "(inc $x)"], &[]);
    let ms = po_search(&eg, &["(inc $a)", "(inc $a)"]);
    assert_eq!(sorted_assignments(&ms), vec![vec![0, 1], vec![1, 0]]);
}

#[test]
fn po_search_same_class_different_lines() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["(inc $x)", "(inc $x)"], &[]);
    let ms = po_search(&eg, &["(inc $a)", "..."]);
    assert_eq!(sorted_assignments(&ms), vec![vec![0], vec![1]]);
}

#[test]
fn repeated_pvar_requires_same_class() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["5", "7", "5"], &[]);
    assert_eq!(po_search(&eg, &["?v", "?v", "..."]).len(), 2);

    let mut eg = EGraph::default();
    add_po(&mut eg, &["5", "7"], &[]);
    assert_eq!(po_search(&eg, &["?v", "?v"]).len(), 0);
}

#[test]
fn nested_element_pattern() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["(pair 5 (inc $x))", "7"], &[]);
    let five = eg.add_expr(RecExpr::parse("5").unwrap());
    let ms = po_search(&eg, &["(pair ?n (inc $a))", "..."]);
    assert_eq!(ms.len(), 1);
    assert!(eg.eq(&ms[0].subst["n"], &five));
}

#[test]
fn search_sees_all_po_nodes_in_class() {
    let mut eg = EGraph::default();
    let a = add_po(&mut eg, &["5", "7"], &[(0, 1)]);
    let b = add_po(&mut eg, &["7", "5"], &[(0, 1)]);
    eg.union(&a, &b);
    let class = eg.find_applied_id(&a).id;

    for tokens in [["7", "5"], ["5", "7"]] {
        let ms = po_search(&eg, &tokens);
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0].class, class);
    }
}

#[test]
fn po_search_with_no_edges_ignores_element_order() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["5", "7", "9"], &[]);

    for tokens in [["5", "7", "9"], ["9", "5", "7"], ["7", "9", "5"]] {
        assert_eq!(po_search(&eg, &tokens).len(), 1, "{tokens:?}");
    }
}

#[test]
fn po_search_with_no_edges_matches_any_subset_through_an_ellipsis() {
    let mut eg = EGraph::default();
    add_po(&mut eg, &["5", "7", "9"], &[]);

    assert_eq!(po_search(&eg, &["9", "..."]).len(), 1);
    assert_eq!(po_search(&eg, &["9", "5", "..."]).len(), 1);
    // Without `...` the pattern must account for every element.
    assert_eq!(po_search(&eg, &["9", "5"]).len(), 0);
    assert_eq!(po_search(&eg, &["9", "11", "..."]).len(), 0);
}

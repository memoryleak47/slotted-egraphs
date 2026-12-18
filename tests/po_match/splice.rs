use super::*;

fn leaves(eg: &mut EGraph<PoLang>, names: &[&str]) -> Vec<AppliedId> {
    names
        .iter()
        .map(|n| eg.add_expr(RecExpr::parse(n).unwrap()))
        .collect()
}

fn part(elements: &[AppliedId], edges: &[(usize, usize)]) -> Part {
    Part {
        elements: elements.to_vec(),
        order: edges
            .iter()
            .map(|&(before, after)| LineOrder { before, after })
            .collect(),
    }
}

fn pairs(po: &PartialOrder) -> Vec<(usize, usize)> {
    let mut v: Vec<_> = po.order.iter().map(|e| (e.before, e.after)).collect();
    v.sort();
    v
}

#[test]
fn try_new_is_none_on_a_cycle() {
    let mut eg = EGraph::<PoLang>::default();
    let e = leaves(&mut eg, &["1", "2"]);
    assert!(PartialOrder::try_new(e.clone(), vec![(0, 1), (1, 0)]).is_none());
    assert!(PartialOrder::try_new(e, vec![(0, 1)]).is_some());
}

#[test]
fn run_replaces_one_element_and_inherits_its_edges() {
    let mut eg = EGraph::<PoLang>::default();
    let l = leaves(&mut eg, &["1", "2", "3", "4", "5", "6"]);
    let (a, b, c, b2, e1, e2) = (&l[0], &l[1], &l[2], &l[3], &l[4], &l[5]);
    let old = PartialOrder::new(vec![a.clone(), b.clone(), c.clone()], vec![(0, 1), (1, 2)]);

    let new = splice_po(
        &old,
        &[(
            vec![1],
            vec![part(&[b2.clone()], &[]), part(&[e1.clone(), e2.clone()], &[(0, 1)])],
        )],
    )
    .unwrap();

    assert_eq!(
        new.elements,
        vec![a.clone(), b2.clone(), e1.clone(), e2.clone(), c.clone()]
    );
    // A < B' < E1 < E2 < C, as a transitive closure.
    let chain: Vec<_> = (0..5).flat_map(|i| (i + 1..5).map(move |j| (i, j))).collect();
    assert_eq!(pairs(&new), chain);
}

#[test]
fn unrelated_elements_stay_unordered() {
    let mut eg = EGraph::<PoLang>::default();
    let l = leaves(&mut eg, &["1", "2", "3", "4", "5"]);
    let old = PartialOrder::new(l[0..3].to_vec(), vec![(1, 2)]);

    let new = splice_po(
        &old,
        &[(vec![1], vec![part(&l[3..4], &[]), part(&l[4..5], &[])])],
    )
    .unwrap();

    // [A, B', E, C]: only B' < E < C.
    assert_eq!(pairs(&new), vec![(1, 2), (1, 3), (2, 3)]);
}

#[test]
fn an_empty_run_deletes_the_matched_element() {
    let mut eg = EGraph::<PoLang>::default();
    let l = leaves(&mut eg, &["1", "2", "3"]);
    let old = PartialOrder::new(l.clone(), vec![(0, 1), (1, 2)]);

    let new = splice_po(&old, &[(vec![1], vec![])]).unwrap();

    assert_eq!(new.elements, vec![l[0].clone(), l[2].clone()]);
    assert_eq!(pairs(&new), vec![(0, 1)]);
}

#[test]
fn two_segments_replace_independently() {
    let mut eg = EGraph::<PoLang>::default();
    let l = leaves(&mut eg, &["1", "2", "3", "4", "5", "6", "7"]);
    let old = PartialOrder::new(l[0..4].to_vec(), vec![]);

    let new = splice_po(
        &old,
        &[
            (vec![0], vec![part(&l[4..5], &[])]),
            (vec![3], vec![part(&l[5..6], &[]), part(&l[6..7], &[])]),
        ],
    )
    .unwrap();

    // [A', B, C, D1, D2]: only D1 < D2.
    assert_eq!(new.elements.len(), 5);
    assert_eq!(pairs(&new), vec![(3, 4)]);
}

#[test]
fn a_remap_that_would_be_cyclic_is_none() {
    let mut eg = EGraph::<PoLang>::default();
    let l = leaves(&mut eg, &["1", "2", "3", "4"]);
    let old = PartialOrder::new(l[0..3].to_vec(), vec![(0, 1), (1, 2)]);

    // A and B are matched as one run, but U sits between them.
    assert!(splice_po(&old, &[(vec![0, 2], vec![part(&l[3..4], &[])])]).is_none());
}

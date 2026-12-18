use crate::*;

use crate::EGraph;
use crate::PartialOrder;

/// A match of a partial-order pattern against one [`PartialOrder`] node of an e-class.
#[derive(Clone, Debug)]
pub struct PoMatch {
    /// The e-class containing the matched node.
    pub class: Id,
    /// The matched node.
    pub node: PartialOrder,
    pub subst: Subst,
    /// Maps the e-graph slots of `class` to the slots of the pattern.
    pub slotmap: SlotMap,
    /// `assignment[k]` is the index in `node.elements` matched by the k-th non-`...` token.
    pub assignment: Vec<Index>,
}

impl PoMatch {
    /// Extends `slotmap` with a fresh pattern slot for every e-graph slot it does not yet cover.
    pub(super) fn complete_slotmap(&self, class: &AppliedId) -> SlotMap {
        let mut map = self.slotmap.clone();
        let used = self.node.elements.iter().flat_map(|e| e.slots()).chain(class.slots());

        for s in used.collect::<Vec<Slot>>() {
            if !map.contains_key(s) {
                map.insert(s, Slot::fresh());
            }
        };
        
        map
    }
}

/// Finds every [`PartialOrder`] node whose elements match a pattern of element patterns and `...`.
///
/// `get_po` extracts the `PartialOrder` from an e-node of the language, if it is one.
pub struct PoSearcher<L: Language> {
    pub pattern: Vec<PoToken<Pattern<L>>>,
    pub get_po: fn(&L) -> Option<&PartialOrder>,
}

impl<L: Language, N: Analysis<L>> Searcher<L, N> for PoSearcher<L> {
    type Match = PoMatch;

    fn search(&self, eg: &EGraph<L, N>) -> Vec<Self::Match> {
        eg.ids()
            .into_iter()
            .flat_map(|id| self.search_eclass(eg, id))
            .collect()
    }

    fn search_eclass(&self, eg: &EGraph<L, N>, id: Id) -> Vec<Self::Match> {
        let mut out = Vec::new();
        for node in eg.enodes_applied(&eg.mk_sem_identity_applied_id(id)) {
            let Some(po) = (self.get_po)(&node) else {
                continue;
            };
            let results = po_match_all(
                &self.pattern,
                &po.elements,
                &po.order,
                State::default(),
                state_key,
                |p: &Pattern<L>, e: &AppliedId, s: &State| ematch_from(p, s.clone(), e.clone(), eg),
            );
            for po_match in results {
                let (subst, slotmap) = final_subst_with_map(po_match.state);
                out.push(PoMatch {
                    class: id,
                    node: po.clone(),
                    subst,
                    slotmap,
                    assignment: po_match.assignment,
                });
            }
        }
        out
    }

    fn vars(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();

        for tok in &self.pattern {
            if let PoToken::Elem(p) = tok {
                for v in <Pattern<L> as Searcher<L, N>>::vars(p) {
                    if !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
        }

        out
    }
}

/// Computes the `(before, after)` edges of a new partial order from its elements.
pub type EdgeFn<L, N> = Box<dyn Fn(&EGraph<L, N>, &[AppliedId]) -> Vec<(usize, usize)>>;

/// Replaces each matched element by its right-hand side pattern and unions the resulting
/// [`PartialOrder`] node with the matched e-class.
///
/// `mk_po` wraps a `PartialOrder` into an e-node, and `edges` computes the edges of the new node.
pub struct PoApplier<L: Language, N: Analysis<L>> {
    pub rewrite: Vec<PoToken<Pattern<L>>>,
    pub mk_po: fn(PartialOrder) -> L,
    pub edges: EdgeFn<L, N>,
}

impl<L: Language, N: Analysis<L>> PoApplier<L, N> {
    /// The element patterns of `rewrite`, skipping `...` tokens.
    fn collect_pattern_elems(&self) -> Vec<&Pattern<L>> {
        self.rewrite
            .iter()
            .filter_map(|t| match t {
                PoToken::Elem(p) => Some(p),
                PoToken::Ellipsis => None,
            })
            .collect()
    }

    /// Adds a [`PartialOrder`] node over `elems`, with edges computed by `self.edges`.
    fn add_po_node(&self, eg: &mut EGraph<L, N>, elems: Vec<AppliedId>) -> AppliedId {
        let edges = (self.edges)(eg, &elems);
        eg.add((self.mk_po)(PartialOrder::new(elems, edges)))
    }
}

impl<L: Language, N: Analysis<L>> Applier<L, N> for PoApplier<L, N> {
    type Match = PoMatch;

    fn apply(&self, eg: &mut EGraph<L, N>, matches: Vec<Self::Match>) -> Vec<Id> {
        let rewrite_elements = self.collect_pattern_elems();

        let mut touched = Vec::new();
        for m in matches {
            let class = eg.mk_sem_identity_applied_id(m.class);
            let to_pattern = m.complete_slotmap(&class);

            let mut elems: Vec<AppliedId> = m
                .node
                .elements
                .iter()
                .map(|e| e.apply_slotmap(&to_pattern))
                .collect();

            for (k, rewrite) in rewrite_elements.iter().enumerate() {
                elems[m.assignment[k]] = pattern_subst(eg, rewrite, &m.subst);
            }

            let new_po = self.add_po_node(eg, elems);
            eg.union(&class.apply_slotmap(&to_pattern), &new_po);
            touched.push(eg.find_applied_id(&new_po).id);
        }
        touched
    }
}

/// Parses each token as `...` or as a [`Pattern`].
pub(super) fn generate_pattern<L: Language>(tokens: &[&str]) -> Vec<PoToken<Pattern<L>>> {
    tokens
        .iter()
        .map(|t| match *t {
            "..." => PoToken::Ellipsis,
            t => PoToken::Elem(Pattern::parse(t).unwrap()),
        })
        .collect()
}

/// Builds a rewrite that replaces matched elements of a [`PartialOrder`] node in place.
///
/// Each token of `lhs` and `rhs` is `"..."` or a [`Pattern`] string. Panics if `lhs` and `rhs`
/// do not have `...` at the same positions.
pub fn po_rewrite<L: Language + 'static, N: Analysis<L> + 'static>(
    lhs: &[&str],
    rhs: &[&str],
    get_po: fn (&L) -> Option<&PartialOrder>,
    mk_po: fn(PartialOrder) -> L,
    edges: EdgeFn<L, N>,
) -> Rewrite<L, N> {
    let ellipses = |ts: &[&str]| ts.iter().map(|t| *t == "...").collect::<Vec<bool>>();
    assert_eq!(
        ellipses(lhs),
        ellipses(rhs),
        "po_rewrite: lhs and rhs must have `...` at the same positions"
    );

    let searcher = PoSearcher {
        pattern: generate_pattern(lhs),
        get_po,
    };

    let applier = PoApplier {
        rewrite: generate_pattern(rhs),
        mk_po,
        edges,
    };

    Rewrite::from_parts(searcher, applier)
}
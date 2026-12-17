use std::collections::HashSet;
use std::hash::Hash;

use crate::{LineOrder, PartialOrder};

pub(crate) type Index = usize;

/// A token of a partial-order pattern: an element pattern or `...`.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum PoToken<P> {
    /// Matches exactly one element.
    Elem(P),
    /// Matches any number of elements, including none.
    Ellipsis,
}

/// A function that exposes the partial order of a node; it takes no part in pattern equality or hashing.
pub struct PoGetter<L>(pub fn(&L) -> Option<&PartialOrder>);

impl<L> Clone for PoGetter<L> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<L> Copy for PoGetter<L> {}

impl<L> PartialEq for PoGetter<L> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<L> Eq for PoGetter<L> {}

impl<L> std::hash::Hash for PoGetter<L> {
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}

/// A successful match of a partial-order pattern.
#[derive(Clone, Debug)]
pub struct PoResult<S> {
    pub state: S,
    /// `assignment[k]` is the index of the element matched by the k-th `Elem` token.
    pub assignment: Vec<Index>,
}

/// A fixed-capacity set of element indices.
#[derive(Clone, Hash, PartialEq, Eq)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(n: usize) -> Self {
        Bits(vec![0; n.div_ceil(64)])
    }

    fn insert(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }

    fn contains(&self, i: &usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 == 1
    }

    fn len(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
}

type Memo<K> = HashSet<(usize, Bits, K, Vec<Index>)>;

struct Dfs<'a, Q, E, S, K> {
    pattern: &'a [PoToken<Q>],
    elements: &'a [E],
    predecessors: Vec<Vec<Index>>,
    key: &'a dyn Fn(&S) -> K,
    elem_match: &'a dyn Fn(&Q, &E, &S) -> Vec<S>,
}

impl<'a, Q, E, S: Clone, K: Hash + Eq> Dfs<'a, Q, E, S, K> {
    /// Unconsumed elements whose predecessors have all been consumed.
    fn avail(&self, consumed: &Bits) -> Vec<Index> {
        (0..self.elements.len())
            .filter(|i| {
                !consumed.contains(i) && self.predecessors[*i].iter().all(|p| consumed.contains(p))
            })
            .collect()
    }

    /// Matches `pattern[idx..]` against the remaining elements, pushing each complete match to `out`.
    fn dfs(
        &self,
        idx: Index,
        consumed: Bits,
        state: S,
        assignment: Vec<Index>,
        memo: &mut Memo<K>,
        out: &mut Vec<PoResult<S>>,
    ) {
        let key = (
            idx,
            consumed.clone(),
            (self.key)(&state),
            assignment.clone(),
        );
        if !memo.insert(key) {
            return;
        }

        if idx == self.pattern.len() {
            if consumed.len() == self.elements.len() {
                out.push(PoResult { state, assignment });
            }
            return;
        }

        let next_elements = self.avail(&consumed);

        match &self.pattern[idx] {
            PoToken::Elem(q) => {
                for i in next_elements {
                    for next in (self.elem_match)(q, &self.elements[i], &state) {
                        let mut consumed = consumed.clone();
                        consumed.insert(i);
                        let mut assignment = assignment.clone();
                        assignment.push(i);
                        self.dfs(idx + 1, consumed, next, assignment, memo, out);
                    }
                }
            }
            PoToken::Ellipsis => {
                self.dfs(
                    idx + 1,
                    consumed.clone(),
                    state.clone(),
                    assignment.clone(),
                    memo,
                    out,
                );

                for i in next_elements {
                    let mut consumed = consumed.clone();
                    consumed.insert(i);
                    self.dfs(idx, consumed, state.clone(), assignment.clone(), memo, out);
                }
            }
        }
    }
}

/// Matches `pattern` against every linear extension of the partial order `(elements, edges)`.
///
/// `elem_match` extends a state by matching one pattern token against one element, and `key`
/// fingerprints a state. Returns each distinct (state, assignment) pair once.
pub fn po_match_all<Q, E, S: Clone, K: Hash + Eq>(
    pattern: &[PoToken<Q>],
    elements: &[E],
    edges: &[LineOrder],
    init: S,
    key: impl Fn(&S) -> K,
    elem_match: impl Fn(&Q, &E, &S) -> Vec<S>,
) -> Vec<PoResult<S>> {
    let dfs = Dfs {
        pattern,
        elements,
        predecessors: predecessors(elements.len(), edges),
        key: &key,
        elem_match: &elem_match,
    };

    let mut out = Vec::new();
    let mut memo = Memo::new();

    dfs.dfs(
        0,
        Bits::new(elements.len()),
        init,
        Vec::new(),
        &mut memo,
        &mut out,
    );
    out
}

/// For each of `n` elements, the indices of the elements that must come before it.
fn predecessors(n: usize, edges: &[LineOrder]) -> Vec<Vec<Index>> {
    let mut preds = vec![Vec::new(); n];

    for &LineOrder {before, after} in edges {
        preds[after].push(before as Index);
    }

    preds
}

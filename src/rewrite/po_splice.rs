use crate::*;
use super::po_rewrite::generate_pattern;
use itertools::iproduct;

/// The elements one right-hand-side token expands to, with their order among themselves.
#[derive(Clone, Debug)]
pub struct Part {
    pub elements: Vec<AppliedId>,
    pub order: Vec<LineOrder>,
}

/// The new element list, the edges internal to the new runs, and where each old index went.
struct Emitted {
    elements: Vec<AppliedId>,
    edges: Vec<(usize, usize)>,
    image: Vec<Vec<usize>>,
}

/// Builds the order that results from replacing matched elements of `old` by new runs.
///
/// Each segment is the old indices it matched and the parts that replace them; returns
/// `None` when the remapped constraints would contain a cycle.
pub fn splice_po(old: &PartialOrder, replaced: &[(Vec<usize>, Vec<Part>)]) -> Option<PartialOrder> {
    let segment_of = segment_map(old.elements.len(), replaced);
    let Emitted {
        elements,
        mut edges,
        image,
    } = emit_elements(old, replaced, &segment_of);
    edges.extend(remap_old_edges(old, &segment_of, &image));
    PartialOrder::try_new(elements, edges)
}

/// Maps each old index to the segment that matched it, if any.
fn segment_map(len: usize, replaced: &[(Vec<usize>, Vec<Part>)]) -> Vec<Option<usize>> {
    let mut segment_of = vec![None; len];
    for (s, (matched, _)) in replaced.iter().enumerate() {
        for &i in matched {
            segment_of[i] = Some(s);
        }
    }
    segment_of
}

/// Walks the old elements, copying untouched ones and expanding each segment once.
fn emit_elements(
    old: &PartialOrder,
    replaced: &[(Vec<usize>, Vec<Part>)],
    segment_of: &[Option<usize>],
) -> Emitted {
    let mut elements = Vec::new();
    let mut edges = Vec::new();
    let mut image = vec![Vec::new(); old.elements.len()];
    let mut run_of = vec![Vec::new(); replaced.len()];

    for i in 0..old.elements.len() {
        match segment_of[i] {
            None => {
                image[i] = vec![elements.len()];
                elements.push(old.elements[i].clone());
            }
            Some(s) if replaced[s].0.iter().min() == Some(&i) => {
                run_of[s] = emit_run(&replaced[s].1, &mut elements, &mut edges);
            }
            Some(_) => {}
        }
    }
    for (i, seg) in segment_of.iter().enumerate() {
        if let Some(s) = seg {
            image[i] = run_of[*s].clone();
        }
    }

    Emitted {
        elements,
        edges,
        image,
    }
}

/// Appends the parts to `elements` and returns their new indices.
///
/// Each part keeps its own order and every earlier part precedes every later one.
fn emit_run(
    parts: &[Part],
    elements: &mut Vec<AppliedId>,
    edges: &mut Vec<(usize, usize)>,
) -> Vec<usize> {
    let mut run: Vec<usize> = Vec::new();
    for part in parts {
        let base = elements.len();
        let indices: Vec<usize> = (base..base + part.elements.len()).collect();
        elements.extend(part.elements.iter().cloned());
        edges.extend(part.order.iter().map(|e| (base + e.before, base + e.after)));
        for &b in &run {
            edges.extend(indices.iter().map(|&a| (b, a)));
        }
        run.extend(indices);
    }
    run
}

/// Turns every old edge into edges between all of its endpoints' new indices.
///
/// Edges between two elements of the same segment are dropped: the run defines them.
fn remap_old_edges<'a>(
    old: &'a PartialOrder,
    segment_of: &'a [Option<usize>],
    image: &'a [Vec<usize>],
) -> impl Iterator<Item = (usize, usize)> + 'a {
    old.order
        .iter()
        .filter(|e| segment_of[e.before].is_none() || segment_of[e.before] != segment_of[e.after])
        .flat_map(|e| iproduct!(&image[e.before], &image[e.after]))
        .map(|(&x, &y)| (x, y))
}

/// A token of a splice rewrite: an element pattern, a `?name*` splice, or `...`.
#[derive(Clone, Debug)]
pub enum SpliceToken<P> {
    Elem(P),
    Splice(String),
    Ellipsis,
}

/// Rebuilds a matched [`PartialOrder`] node with each matched segment replaced by the
/// right-hand side tokens, splicing in the statements of every `?name*` body.
///
/// `lhs_segments[s]` is the number of element tokens of the s-th `...`-delimited segment of
/// the left-hand side, and `get_splice` extracts a spliceable body from an e-node.
pub struct PoSpliceApplier<L: Language> {
    pub rewrite: Vec<SpliceToken<Pattern<L>>>,
    pub lhs_segments: Vec<usize>,
    pub mk_po: fn(PartialOrder) -> L,
    pub get_splice: fn(&L) -> Option<&PartialOrder>,
}

impl<L: Language> PoSpliceApplier<L> {
    /// The number of right-hand side tokens in each `...`-delimited segment.
    fn rhs_segment_sizes(&self) -> Vec<usize> {
        segment_sizes(&self.rewrite, |t| matches!(t, SpliceToken::Ellipsis))
    }

    /// For each non-`...` rhs token, the parts it can expand to under match `m`.
    ///
    /// An element has one alternative; a splice has one per spliceable body of its class,
    /// so a splice bound to a class with no such body has none.
    fn alternatives<N: Analysis<L>>(&self, eg: &mut EGraph<L, N>, m: &PoMatch) -> Vec<Vec<Part>> {
        let mut out = Vec::new();
        for token in &self.rewrite {
            match token {
                SpliceToken::Ellipsis => {}
                SpliceToken::Elem(p) => out.push(vec![Part {
                    elements: vec![pattern_subst(eg, p, &m.subst)],
                    order: Vec::new(),
                }]),
                SpliceToken::Splice(name) => out.push(match m.subst.get(name) {
                    None => Vec::new(),
                    Some(id) => eg
                        .enodes_applied(id)
                        .iter()
                        .filter_map(|n| (self.get_splice)(n))
                        .map(|po| Part {
                            elements: po.elements.clone(),
                            order: po.order.clone(),
                        })
                        .collect(),
                }),
            }
        }
        out
    }

    /// Groups one choice of parts per token into the replaced segments of the match.
    fn replaced_segments(&self, m: &PoMatch, choice: Vec<Part>) -> Vec<(Vec<usize>, Vec<Part>)> {
        let mut choice = choice.into_iter();
        let mut next_matched = 0;
        let mut replaced = Vec::new();
        for (size, parts) in self.lhs_segments.iter().zip(self.rhs_segment_sizes()) {
            let matched = m.assignment[next_matched..next_matched + size].to_vec();
            next_matched += size;
            let parts: Vec<Part> = choice.by_ref().take(parts).collect();
            if !matched.is_empty() {
                replaced.push((matched, parts));
            }
        }
        replaced
    }
}

/// Every way of picking one alternative per token, in token order.
///
/// No tokens gives a single empty choice; a token with no alternatives gives no choice.
fn combinations(options: Vec<Vec<Part>>) -> Vec<Vec<Part>> {
    options
        .into_iter()
        .fold(vec![Vec::new()], |partials, alternatives| {
            partials
                .iter()
                .flat_map(|prefix| {
                    alternatives.iter().map(move |part| {
                        let mut choice = prefix.clone();
                        choice.push(part.clone());
                        choice
                    })
                })
                .collect()
        })
}

impl<L: Language, N: Analysis<L>> Applier<L, N> for PoSpliceApplier<L> {
    type Match = PoMatch;

    fn apply(&self, eg: &mut EGraph<L, N>, matches: Vec<Self::Match>) -> Vec<Id> {
        let mut touched = Vec::new();
        for m in matches {
            let class = eg.mk_sem_identity_applied_id(m.class);
            let to_pattern = m.complete_slotmap(&class);
            let old = PartialOrder::new(
                m.node.elements.iter().map(|e| e.apply_slotmap(&to_pattern)).collect(),
                m.node.order.iter().map(|e| (e.before, e.after)).collect(),
            );

            for choice in combinations(self.alternatives(eg, &m)) {
                let replaced = self.replaced_segments(&m, choice);
                let Some(po) = splice_po(&old, &replaced) else {
                    continue;
                };
                let new_po = eg.add((self.mk_po)(po));
                eg.union(&class.apply_slotmap(&to_pattern), &new_po);
                touched.push(eg.find_applied_id(&new_po).id);
            }
        }
        touched
    }
}

/// The name of a `?name*` splice token, if `token` is one.
fn splice_name(token: &str) -> Option<&str> {
    let name = token.strip_prefix('?')?.strip_suffix('*')?;
    let bad = |c: char| c == '(' || c == ')' || c.is_whitespace();
    (!name.is_empty() && !name.contains(bad)).then_some(name)
}

/// Splits a token list at `...` and returns the token count of each segment.
fn segment_sizes<T>(tokens: &[T], is_ellipsis: impl Fn(&T) -> bool) -> Vec<usize> {
    let mut sizes = vec![0];
    for t in tokens {
        if is_ellipsis(t) {
            sizes.push(0);
        } else {
            *sizes.last_mut().unwrap() += 1;
        }
    }
    sizes
}

/// Builds a rewrite that replaces matched elements of a [`PartialOrder`] node and may splice
/// in the elements of another body.
///
/// Each token is `"..."`, a [`Pattern`], or (rhs only) `"?name*"`. Panics if the sides have a
/// different number of `...`, or an rhs segment is non-empty where its lhs segment is empty.
pub fn po_splice_rewrite<L: Language + 'static, N: Analysis<L> + 'static>(
    lhs: &[&str],
    rhs: &[&str],
    get_po: fn(&L) -> Option<&PartialOrder>,
    mk_po: fn(PartialOrder) -> L,
) -> Rewrite<L, N> {
    let lhs_segments = segment_sizes(lhs, |t| *t == "...");
    let rhs_segments = segment_sizes(rhs, |t| *t == "...");
    assert_eq!(
        lhs_segments.len(),
        rhs_segments.len(),
        "po_splice_rewrite: lhs and rhs must have the same number of `...`"
    );
    for (l, r) in lhs_segments.iter().zip(&rhs_segments) {
        assert!(
            *l > 0 || *r == 0,
            "po_splice_rewrite: an rhs segment needs a non-empty lhs segment to anchor it"
        );
    }

    let rewrite = rhs
        .iter()
        .map(|t| match (*t, splice_name(t)) {
            ("...", _) => SpliceToken::Ellipsis,
            (_, Some(name)) => SpliceToken::Splice(name.to_string()),
            (t, None) => SpliceToken::Elem(Pattern::parse(t).unwrap()),
        })
        .collect();

    let searcher = PoSearcher {
        pattern: generate_pattern(lhs),
        get_po,
    };
    let applier = PoSpliceApplier {
        rewrite,
        lhs_segments,
        mk_po,
        get_splice: get_po,
    };
    Rewrite::from_parts(searcher, applier)
}

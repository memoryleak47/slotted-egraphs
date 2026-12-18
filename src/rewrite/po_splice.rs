use crate::*;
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

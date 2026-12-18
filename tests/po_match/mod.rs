use crate::*;

mod complex;
mod dfs;
mod language;
mod nested;
mod rewrite;
mod searcher;
mod splice;

define_language! {
    pub enum PoLang {
        Num(i32),
        Inc(Slot) = "inc",
        Dec(Slot) = "dec",
        Pair(AppliedId, AppliedId) = "pair",
        Po(PartialOrder) = "po",
    }
}

pub fn po_of(n: &PoLang) -> Option<&PartialOrder> {
    match n {
        PoLang::Po(p) => Some(p),
        _ => None,
    }
}

pub fn add_po(eg: &mut EGraph<PoLang>, elems: &[&str], edges: &[(usize, usize)]) -> AppliedId {
    let elems = elems
        .iter()
        .map(|e| eg.add_expr(RecExpr::parse(e).unwrap()))
        .collect();
    eg.add(PoLang::Po(PartialOrder::new(elems, edges.to_vec())))
}

pub fn po_nodes(eg: &EGraph<PoLang>, i: &AppliedId) -> Vec<PartialOrder> {
    eg.enodes_applied(&eg.find_applied_id(i))
        .iter()
        .filter_map(|n| po_of(n).cloned())
        .collect()
}

pub fn po_tokens(tokens: &[&str]) -> Vec<PoToken<Pattern<PoLang>>> {
    tokens
        .iter()
        .map(|t| match *t {
            "..." => PoToken::Ellipsis,
            t => PoToken::Elem(Pattern::parse(t).unwrap()),
        })
        .collect()
}

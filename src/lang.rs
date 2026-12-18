use crate::*;

#[derive(Debug, Clone)]
pub enum SyntaxElem {
    String(String), // used for identitifers and payloads
    AppliedId(AppliedId),
    Slot(Slot),
}

pub trait LanguageChildren: Debug + Clone + Hash + Eq {
    // TODO: add private_slot_occurrences aswell!
    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot>;
    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot>;
    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId>;

    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot>;
    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot>;
    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId>;

    fn to_syntax(&self) -> Vec<SyntaxElem>;
    fn from_syntax(_: &[SyntaxElem]) -> Option<Self>;

    fn weak_shape_impl(&mut self, _m: &mut (SlotMap, u32)) {
        todo!()
    }
}

fn on_see_slot(s: &mut Slot, m: &mut (SlotMap, u32)) {
    if let Some(s2) = m.0.get(*s) {
        *s = s2;
    } else {
        add_slot(s, m);
    }
}

fn add_slot(s: &mut Slot, m: &mut (SlotMap, u32)) {
    let s2 = Slot::numeric(m.1);
    m.1 += 1;
    m.0.insert(*s, s2);
    *s = s2;
}

impl LanguageChildren for AppliedId {
    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.m.values_mut()
    }
    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.m.values_mut()
    }
    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId> {
        std::iter::once(self)
    }

    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.m.values_immut()
    }
    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.m.values_immut()
    }
    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId> {
        std::iter::once(self)
    }

    fn to_syntax(&self) -> Vec<SyntaxElem> {
        vec![SyntaxElem::AppliedId(self.clone())]
    }
    fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
        match elems {
            [SyntaxElem::AppliedId(x)] => Some(x.clone()),
            _ => None,
        }
    }

    fn weak_shape_impl(&mut self, m: &mut (SlotMap, u32)) {
        for x in self.m.values_mut() {
            on_see_slot(x, m);
        }
    }
}

impl LanguageChildren for Slot {
    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        std::iter::once(self)
    }
    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        std::iter::once(self)
    }
    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId> {
        std::iter::empty()
    }

    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        std::iter::once(self)
    }
    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        std::iter::once(self)
    }
    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId> {
        std::iter::empty()
    }

    fn to_syntax(&self) -> Vec<SyntaxElem> {
        vec![SyntaxElem::Slot(*self)]
    }
    fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
        match elems {
            [SyntaxElem::Slot(x)] => Some(x.clone()),
            _ => None,
        }
    }

    fn weak_shape_impl(&mut self, m: &mut (SlotMap, u32)) {
        on_see_slot(self, m);
    }
}

/// Implements [LanguageChildren] for payload types that are independent of Slots. For example u32, String etc.
#[macro_export]
macro_rules! bare_language_child {
    ($($id:ident),*) => {
        $(
        impl LanguageChildren for $id {
            fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item=&mut Slot> { std::iter::empty() }
            fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item=&mut Slot> { std::iter::empty() }
            fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item=&mut AppliedId> { std::iter::empty() }

            fn all_slot_occurrences_iter(&self) -> impl Iterator<Item=&Slot> { std::iter::empty() }
            fn public_slot_occurrences_iter(&self) -> impl Iterator<Item=&Slot> { std::iter::empty() }
            fn applied_id_occurrences_iter(&self) -> impl Iterator<Item=&AppliedId> { std::iter::empty() }

            fn to_syntax(&self) -> Vec<SyntaxElem> { vec![SyntaxElem::String(self.to_string())] }
            fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
                match elems {
                    [SyntaxElem::String(x)] => x.parse().ok(),
                    _ => None,
                }
            }

            fn weak_shape_impl(&mut self, _m: &mut (SlotMap, u32)) {}
        }
        )*
    }
}

bare_language_child!(
    u128, u64, u32, u16, u8, i128, i64, i32, i16, i8, usize, isize, bool, char, Symbol
);

// --------- Added Vec<AppliedId> ---------

impl LanguageChildren for Vec<AppliedId> {
    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.iter_mut().flat_map(|a| a.m.values_mut())
    }

    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.iter_mut().flat_map(|a| a.m.values_mut())
    }

    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId> {
        self.iter_mut()
    }

    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.iter().flat_map(|a| a.m.values_immut())
    }

    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.iter().flat_map(|a| a.m.values_immut())
    }

    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId> {
        self.iter()
    }

    fn to_syntax(&self) -> Vec<SyntaxElem> {
        self.iter().flat_map(|a| a.to_syntax()).collect()
    }

    fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
        elems
            .iter()
            .map(|e| match e {
                SyntaxElem::AppliedId(x) => Some(x.clone()),
                _ => None,
            })
            .collect()
    }

    fn weak_shape_impl(&mut self, m: &mut (SlotMap, u32)) {
        for a in self.iter_mut() {
            a.weak_shape_impl(m);
        }
    }
}

// ----------------------------------

#[derive(Hash, PartialEq, Eq, Debug, Clone, PartialOrd, Ord)]
pub struct Bind<T> {
    pub slot: Slot,
    pub elem: T,
}

impl<L: LanguageChildren> LanguageChildren for Bind<L> {
    // mut:
    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        std::iter::once(&mut self.slot).chain(self.elem.all_slot_occurrences_iter_mut())
    }

    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.elem
            .public_slot_occurrences_iter_mut()
            .filter(|x| **x != self.slot)
    }

    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId> {
        self.elem.applied_id_occurrences_iter_mut()
    }

    // immut:
    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        std::iter::once(&self.slot).chain(self.elem.all_slot_occurrences_iter())
    }

    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.elem
            .public_slot_occurrences_iter()
            .filter(|x| **x != self.slot)
    }

    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId> {
        self.elem.applied_id_occurrences_iter()
    }

    // syntax:
    fn to_syntax(&self) -> Vec<SyntaxElem> {
        let mut v = vec![SyntaxElem::Slot(self.slot)];
        v.extend(self.elem.to_syntax());

        v
    }

    fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
        let SyntaxElem::Slot(slot) = elems.get(0)? else {
            return None;
        };
        let elem = L::from_syntax(&elems[1..])?;

        Some(Bind { slot: *slot, elem })
    }

    fn weak_shape_impl(&mut self, m: &mut (SlotMap, u32)) {
        // This needs to canonize `let $x := $x in $x` to `let $0 := $1 in $0`.
        // We want binders to not have slot collisions within a node.

        let s = self.slot;
        // We remove the old meaning of `s` and re-add it afterwards.
        // This way the "bound s" can work in isolation from any previously defined occurrences of s.
        let old_s_val = m.0.remove(s);
        add_slot(&mut self.slot, m);
        self.elem.weak_shape_impl(m);
        m.0.remove(s);
        if let Some(v) = old_s_val {
            m.0.insert(s, v);
        }
    }
}

// --------- Added MultiBind ---------

#[derive(Hash, PartialEq, Eq, Debug, Clone, PartialOrd, Ord)]
pub struct MultiBind<T> {
    pub slots: Vec<Slot>,
    pub elem: T,
}

impl<L: LanguageChildren> LanguageChildren for MultiBind<L> {
    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.slots
            .iter()
            .chain(self.elem.all_slot_occurrences_iter())
    }

    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.slots
            .iter_mut()
            .chain(self.elem.all_slot_occurrences_iter_mut())
    }

    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        let bound: Vec<Slot> = self.slots.clone();
        self.elem
            .public_slot_occurrences_iter()
            .filter(move |s| !bound.contains(s))
    }

    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        let bound = self.slots.clone();
        self.elem
            .public_slot_occurrences_iter_mut()
            .filter(move |s| !bound.contains(*s))
    }

    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId> {
        self.elem.applied_id_occurrences_iter()
    }

    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId> {
        self.elem.applied_id_occurrences_iter_mut()
    }

    fn to_syntax(&self) -> Vec<SyntaxElem> {
        let mut v: Vec<SyntaxElem> = self.slots.iter().map(|s| SyntaxElem::Slot(*s)).collect();
        v.extend(self.elem.to_syntax());
        v
    }

    fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
        let mut slots = Vec::new();
        let mut i = 0;
        while i < elems.len() {
            if let SyntaxElem::Slot(s) = &elems[i] {
                slots.push(*s);
                i += 1;
            } else {
                break;
            }
        }
        let elem = L::from_syntax(&elems[i..])?;
        Some(MultiBind { slots, elem })
    }

    fn weak_shape_impl(&mut self, m: &mut (SlotMap, u32)) {
        let originals: Vec<Slot> = self.slots.clone();

        for slot in self.slots.iter_mut() {
            let fresh = Slot::numeric(m.1);
            m.1 += 1;
            m.0.insert(*slot, fresh);
            *slot = fresh;
        }

        self.elem.weak_shape_impl(m);
        for s in originals {
            m.0.remove(s);
        }
    }
}

// ----------------------------------

// --------- Added PartialOrder ---------

type LineIndex = usize;

/// An ordering constraint stating that the element at index `before` precedes the one at `after`.
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct LineOrder {
    pub before: LineIndex,
    pub after: LineIndex,
}

/// A list of elements together with the precedence constraints between them,
/// stored as the transitive closure of the constraints.
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct PartialOrder {
    pub elements: Vec<AppliedId>,
    pub order: Vec<LineOrder>,
}

impl PartialOrder {
    /// Builds a `PartialOrder` from `elements` and `(before, after)` edges.
    ///
    /// Sorts and deduplicates the edges, then stores their transitive closure.
    /// Panics if an edge index is out of bounds or the edges contain a cycle.
    pub fn new(elements: Vec<AppliedId>, edges: Vec<(LineIndex, LineIndex)>) -> Self {
        Self::try_new(elements, edges).expect("PartialOrder edges contain a cycle")
    }

    /// Like `new`, but returns `None` instead of panicking when the edges contain a cycle.
    ///
    /// Still panics if an edge index is out of bounds.
    pub fn try_new(elements: Vec<AppliedId>, mut edges: Vec<(LineIndex, LineIndex)>) -> Option<Self> {
        edges.sort();
        edges.dedup();

        let n = elements.len();
        assert!(
            edges.iter().all(|&(before, after)| before < n && after < n),
            "PartialOrder index out of bounds"
        );

        if !Self::are_acyclic(n, edges.clone()) {
            return None;
        }

        let order = Self::transitive_closure(n, edges)
            .into_iter()
            .map(|(before, after)| LineOrder { before, after })
            .collect();

        Some(PartialOrder { elements, order })
    }

    /// Returns whether `edges` over `cardinality` elements contain no cycle (Kahn's algorithm).
    fn are_acyclic(cardinality: usize, edges: Vec<(LineIndex, LineIndex)>) -> bool {
        let mut indegree = vec![0; cardinality];

        for &(_, after) in &edges {
            indegree[after] += 1;
        }

        let mut ready: Vec<usize> = (0..cardinality).filter(|&i| indegree[i] == 0).collect();
        let mut removed = 0;

        while let Some(node) = ready.pop() {
            removed += 1;
            for &(_, after) in edges.iter().filter(|&&(x, _)| x == node) {
                indegree[after] -= 1;
                if indegree[after] == 0 {
                    ready.push(after);
                }
            }
        }
        removed == cardinality
    }

    /// Returns `edges` extended with every implied edge, sorted (Warshall's algorithm).
    fn transitive_closure(
        cardinality: usize,
        edges: Vec<(LineIndex, LineIndex)>,
    ) -> Vec<(LineIndex, LineIndex)> {
        let mut closure = vec![vec![false; cardinality]; cardinality];

        for &(before, after) in &edges {
            closure[before][after] = true;
        }

        for k in 0..cardinality {
            for i in 0..cardinality {
                for j in 0..cardinality {
                    closure[i][j] = closure[i][j] || (closure[i][k] && closure[k][j]);
                }
            }
        }

        let mut result = Vec::new();
        for i in 0..cardinality {
            for j in 0..cardinality {
                if closure[i][j] {
                    result.push((i, j));
                }
            }
        }
        result
    }

    /// Returns the minimal set of edges whose transitive closure equals `self.order`.
    pub fn transitive_reduction(&self) -> Vec<(LineIndex, LineIndex)> {
        let n = self.elements.len();
        let mut reach = vec![vec![false; n]; n];
        let mut successors = vec![Vec::new(); n];
        for e in &self.order {
            reach[e.before][e.after] = true;
            successors[e.before].push(e.after);
        }

        // `order` is transitively closed, so an edge is implied iff a successor reaches its target.
        self.order
            .iter()
            .filter(|e| !successors[e.before].iter().any(|&w| reach[w][e.after]))
            .map(|e| (e.before, e.after))
            .collect()
    }
}

impl LanguageChildren for PartialOrder {
    fn all_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.elements.all_slot_occurrences_iter_mut()
    }

    fn public_slot_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.elements.public_slot_occurrences_iter_mut()
    }

    fn applied_id_occurrences_iter_mut(&mut self) -> impl Iterator<Item = &mut AppliedId> {
        self.elements.applied_id_occurrences_iter_mut()
    }

    fn all_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.elements.all_slot_occurrences_iter()
    }

    fn public_slot_occurrences_iter(&self) -> impl Iterator<Item = &Slot> {
        self.elements.public_slot_occurrences_iter()
    }

    fn applied_id_occurrences_iter(&self) -> impl Iterator<Item = &AppliedId> {
        self.elements.applied_id_occurrences_iter()
    }

    fn to_syntax(&self) -> Vec<SyntaxElem> {
        let mut out = self.elements.to_syntax();
        out.extend(
            self.transitive_reduction()
                .into_iter()
                .map(|(before, after)| SyntaxElem::String(format!("{} < {}", before, after))),
        );
        out
    }

    fn from_syntax(elems: &[SyntaxElem]) -> Option<Self> {
        let elements = Vec::<AppliedId>::from_syntax(elems)?;
        Some(PartialOrder::new(elements, Vec::new()))
    }

    fn weak_shape_impl(&mut self, m: &mut (SlotMap, u32)) {
        self.elements.weak_shape_impl(m);
    }
}

// ----------------------------------

/// A trait to define your Language (i.e. your E-Node type).
pub trait Language: Debug + Clone + Hash + Eq + Ord {
    /// List the mutable references of all child [Slot]s in your E-Node, in order of occurrence.
    fn all_slot_occurrences_mut(&mut self) -> Vec<&mut Slot>;

    /// List the mutable references to all *public* child [Slot]s in your E-Node, in order of occurrence.
    ///
    /// Public Slots are those, which are visible from the outside of that e-node.
    /// * A typical example would be a `(var $x)` e-node, which has a *public* slot `$x`.
    /// * A typical counter-example would be the `(lam $x body)` e-node, which has a *private* slot `$x`.
    fn public_slot_occurrences_mut(&mut self) -> Vec<&mut Slot>;

    /// List the mutable references to all child [AppliedId]s in your E-Node, in the order of occurrence.
    fn applied_id_occurrences_mut(&mut self) -> Vec<&mut AppliedId>;

    fn all_slot_occurrences(&self) -> Vec<Slot>;
    fn public_slot_occurrences(&self) -> Vec<Slot>;
    fn applied_id_occurrences(&self) -> Vec<&AppliedId>;

    /// This function will be used to display your E-Node.
    fn to_syntax(&self) -> Vec<SyntaxElem>;

    /// This function will be used to parse your E-Node.
    fn from_syntax(_: &[SyntaxElem]) -> Option<Self>;

    fn slots(&self) -> SmallHashSet<Slot>;
    fn weak_shape_inplace(&mut self) -> Bijection;

    #[track_caller]
    #[doc(hidden)]
    fn check(&self) {
        let mut c = self.clone();
        let all: HashSet<*mut Slot> = c
            .all_slot_occurrences_mut()
            .into_iter()
            .map(|x| x as *mut Slot)
            .collect();
        let public: HashSet<*mut Slot> = c
            .public_slot_occurrences_mut()
            .into_iter()
            .map(|x| x as *mut Slot)
            .collect();
        let private: HashSet<*mut Slot> = c
            .private_slot_occurrences_mut()
            .into_iter()
            .map(|x| x as *mut Slot)
            .collect();

        assert!(public.is_disjoint(&private));

        // This also catches errors, where different Slot-addresses have the same slot names. This also counts as a collision!
        let f = |x: Vec<Slot>| x.into_iter().collect::<HashSet<_>>();
        assert!(f(c.public_slot_occurrences()).is_disjoint(&f(c.private_slot_occurrences())));

        let all2: HashSet<*mut Slot> = public.union(&private).copied().collect();
        assert_eq!(all2, all);
    }

    // generated methods:

    #[doc(hidden)]
    fn private_slot_occurrences_mut(&mut self) -> Vec<&mut Slot> {
        let public = self.public_slot_occurrences();
        let mut out = self.all_slot_occurrences_mut();
        out.retain(|x| !public.contains(x));
        out
    }

    #[doc(hidden)]
    fn private_slot_occurrences(&self) -> Vec<Slot> {
        let public = self.public_slot_occurrences();
        let mut out = self.all_slot_occurrences();
        out.retain(|x| !public.contains(x));
        out
    }

    #[doc(hidden)]
    fn private_slots(&self) -> SmallHashSet<Slot> {
        self.private_slot_occurrences().into_iter().collect()
    }

    #[doc(hidden)]
    fn map_applied_ids(&self, mut f: impl FnMut(AppliedId) -> AppliedId) -> Self {
        let mut c = self.clone();
        for x in c.applied_id_occurrences_mut() {
            *x = f(x.clone());
        }
        c
    }

    // TODO m.values() might collide with your private slot names.
    // Should we rename our private slots to be safe?
    #[doc(hidden)]
    fn apply_slotmap_partial(&self, m: &SlotMap) -> Self {
        let mut prv = vec![].into();
        if CHECKS {
            prv = self.private_slots();
        }

        let mut c = self.clone();
        for x in c.public_slot_occurrences_mut() {
            let y = m[*x];

            // If y collides with a private slot, we have a problem.
            if CHECKS {
                assert!(!prv.contains(&y));
            }

            *x = y;
        }
        c
    }

    #[track_caller]
    #[doc(hidden)]
    fn apply_slotmap(&self, m: &SlotMap) -> Self {
        if CHECKS {
            assert!(
                m.keys().is_superset(&self.slots()),
                "Language::apply_slotmap: The SlotMap doesn't map all free slots!"
            );
        }
        self.apply_slotmap_partial(m)
    }

    #[doc(hidden)]
    fn apply_slotmap_fresh(&self, m: &SlotMap) -> Self {
        let mut prv = vec![].into();
        if CHECKS {
            prv = self.private_slots();
        }

        let mut c = self.clone();
        for x in c.public_slot_occurrences_mut() {
            let y = m.get(*x).unwrap_or_else(Slot::fresh);

            // If y collides with a private slot, we have a problem.
            if CHECKS {
                assert!(!prv.contains(&y));
            }

            *x = y;
        }
        c
    }

    #[doc(hidden)]
    fn ids(&self) -> Vec<Id> {
        self.applied_id_occurrences()
            .into_iter()
            .map(|x| x.id)
            .collect()
    }

    // let n.weak_shape() = (sh, bij); then
    // - sh.apply_slotmap(bij) is equivalent to n (excluding lambda variable renames)
    // - bij.slots() == n.slots(). Note that these would also include redundant slots.
    // - sh is the lexicographically lowest equivalent version of n, reachable by bijective renaming of slots (including redundant ones).
    #[doc(hidden)]
    fn weak_shape(&self) -> (Self, Bijection) {
        let mut c = self.clone();
        let bij = c.weak_shape_inplace();
        (c, bij)
    }

    #[doc(hidden)]
    fn refresh_private(&self) -> Self {
        let mut c = self.clone();
        let prv: SmallHashSet<Slot> = c.private_slot_occurrences().into_iter().collect();
        let fresh = SlotMap::bijection_from_fresh_to(&prv).inverse();
        for x in c.private_slot_occurrences_mut() {
            *x = fresh[*x];
        }
        c
    }

    #[doc(hidden)]
    fn refresh_slots(&self, set: SmallHashSet<Slot>) -> Self {
        let mut c = self.clone();
        let fresh = SlotMap::bijection_from_fresh_to(&set).inverse();
        for x in c.all_slot_occurrences_mut() {
            if set.contains(x) {
                *x = fresh[*x];
            }
        }
        c
    }

    // refreshes private and redundant slots.
    // The public slots are given by `public`.
    #[doc(hidden)]
    fn refresh_internals(&self, public: SmallHashSet<Slot>) -> Self {
        let mut c = self.clone();
        let internals = &c
            .all_slot_occurrences()
            .into_iter()
            .collect::<SmallHashSet<_>>()
            - &public;
        let fresh = SlotMap::bijection_from_fresh_to(&internals).inverse();
        for x in c.all_slot_occurrences_mut() {
            if internals.contains(x) {
                *x = fresh[*x];
            }
        }
        c
    }
}

#[cfg(test)]
mod partial_order_tests {
    use super::*;

    fn elements(n: usize) -> Vec<AppliedId> {
        (0..n)
            .map(|i| AppliedId::new(Id(i), SlotMap::new()))
            .collect()
    }

    fn closure_of(po: &PartialOrder) -> Vec<(usize, usize)> {
        po.order.iter().map(|e| (e.before, e.after)).collect()
    }

    #[test]
    fn chain_closure_and_reduction() {
        let po = PartialOrder::new(elements(3), vec![(0, 1), (1, 2)]);
        assert_eq!(closure_of(&po), vec![(0, 1), (0, 2), (1, 2)]);
        assert_eq!(po.transitive_reduction(), vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn diamond_reduction_drops_implied_edge() {
        let po = PartialOrder::new(elements(4), vec![(0, 1), (0, 2), (1, 3), (2, 3), (0, 3)]);
        assert_eq!(
            closure_of(&po),
            vec![(0, 1), (0, 2), (0, 3), (1, 3), (2, 3)]
        );
        assert_eq!(
            po.transitive_reduction(),
            vec![(0, 1), (0, 2), (1, 3), (2, 3)]
        );
    }

    #[test]
    fn more_edges_than_nodes() {
        // 3 nodes, 3 edges where node indices reach edges.len() - 1.
        let po = PartialOrder::new(elements(3), vec![(0, 1), (1, 2), (0, 2)]);
        assert_eq!(po.transitive_reduction(), vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn fewer_edges_than_nodes() {
        // Used to index out of bounds when sizes came from edges.len().
        let po = PartialOrder::new(elements(4), vec![(0, 3)]);
        assert_eq!(closure_of(&po), vec![(0, 3)]);
        assert_eq!(po.transitive_reduction(), vec![(0, 3)]);
    }

    #[test]
    fn empty_order() {
        let po = PartialOrder::new(elements(3), vec![]);
        assert!(po.order.is_empty());
        assert!(po.transitive_reduction().is_empty());
    }

    #[test]
    fn duplicate_edges_are_deduplicated() {
        let po = PartialOrder::new(elements(2), vec![(0, 1), (0, 1)]);
        assert_eq!(closure_of(&po), vec![(0, 1)]);
    }

    #[test]
    #[should_panic(expected = "cycle")]
    fn cycle_panics() {
        PartialOrder::new(elements(3), vec![(0, 1), (1, 2), (2, 0)]);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn out_of_bounds_panics() {
        PartialOrder::new(elements(2), vec![(0, 2)]);
    }
}

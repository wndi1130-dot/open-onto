//! Positive provenance over a finite lattice. We compute a least fixed point
//! of monotone Boolean functions, then extract the antichain of minimal models.
//! Counting derivations instead would overcount repeated and absorbed proofs.
use super::{Budget, Checked, Root, Stop, Why, require};
use std::collections::{BTreeMap, VecDeque};

fn children(node: &Why) -> &[usize] {
    match node {
        Why::Seed(_) => &[],
        Why::Any(v) | Why::All(v) => v,
    }
}

/// Entries start at bottom, never at "true because currently visiting".
/// Each change schedules only rules which read that entry.
pub(super) fn kleene<T: Copy + Default + Eq>(
    nodes: &[Why],
    b: &mut Budget,
    mut evaluate: impl FnMut(&Why, &[T], &mut Budget) -> Checked<T>,
) -> Checked<Vec<T>> {
    b.reserve(nodes.len(), 5)?;
    let mut users = vec![Vec::new(); nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        let deps = children(node);
        require(!deps.is_empty() || matches!(node, Why::Seed(_)))?;
        b.reserve(1, deps.len())?;
        for &j in deps {
            users.get_mut(j).ok_or(Stop::Invalid)?.push(i);
        }
    }
    let mut values = vec![T::default(); nodes.len()];
    let mut queued = vec![true; nodes.len()];
    let mut work: VecDeque<_> = (0..nodes.len()).collect();
    while let Some(i) = work.pop_front() {
        queued[i] = false;
        b.spend(1 + children(&nodes[i]).len())?;
        let next = evaluate(&nodes[i], &values, b)?;
        if next != values[i] {
            values[i] = next;
            b.spend(users[i].len())?;
            for &j in &users[i] {
                if !queued[j] {
                    queued[j] = true;
                    work.push_back(j);
                }
            }
        }
    }
    Ok(values)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OriginSets {
    Exact(Vec<Vec<Root>>),
    /// A proved lower bound and one globally minimum-cardinality model.
    /// Counts saturate at u128::MAX. No family is expanded past the cap.
    AtLeast {
        k: u128,
        smallest: Vec<Root>,
    },
}

type Id = usize;
const EMPTY: Id = 0;
const UNIT: Id = 1;
// Bound recursion by the source count, independently of rule graph depth.
const MAX_VARIABLES: usize = super::MAX_ROOTS;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Branch {
    var: usize,
    lo: Id,
    hi: Id,
}

#[derive(Debug)]
struct Diagram {
    nodes: Vec<Branch>,
    unique: BTreeMap<Branch, Id>,
    apply: BTreeMap<(bool, Id, Id), Id>,
    minimal: BTreeMap<Id, Id>,
    avoid: BTreeMap<(Id, Id), Id>,
}
impl Diagram {
    fn new() -> Self {
        Self {
            nodes: vec![
                Branch {
                    var: usize::MAX,
                    lo: 0,
                    hi: 0
                };
                2
            ],
            unique: BTreeMap::new(),
            apply: BTreeMap::new(),
            minimal: BTreeMap::new(),
            avoid: BTreeMap::new(),
        }
    }
    fn intern(&mut self, var: usize, lo: Id, hi: Id, b: &mut Budget) -> Checked<Id> {
        let branch = Branch { var, lo, hi };
        if let Some(&id) = self.unique.get(&branch) {
            return Ok(id);
        }
        b.reserve(1, 8)?;
        let id = self.nodes.len();
        self.nodes.push(branch);
        self.unique.insert(branch, id);
        Ok(id)
    }
    // Reduced ordered BDD. Both arguments are monotone and the operator
    // commutes, so either argument can be used as the split variable.
    fn join(&mut self, and: bool, x: Id, y: Id, b: &mut Budget) -> Checked<Id> {
        b.spend(1)?;
        let (x, y) = (x.min(y), x.max(y));
        if x == y {
            return Ok(x);
        }
        if x == EMPTY {
            return Ok(if and { EMPTY } else { y });
        }
        if x == UNIT {
            return Ok(if and { y } else { UNIT });
        }
        let key = (and, x, y);
        if let Some(&r) = self.apply.get(&key) {
            return Ok(r);
        }
        let v = self.nodes[x].var.min(self.nodes[y].var);
        let pair = |i: Id| {
            let p = self.nodes[i];
            if p.var == v { (p.lo, p.hi) } else { (i, i) }
        };
        let ((xl, xh), (yl, yh)) = (pair(x), pair(y));
        let lo = self.join(and, xl, yl, b)?;
        let hi = self.join(and, xh, yh, b)?;
        let r = if lo == hi {
            lo
        } else {
            self.intern(v, lo, hi, b)?
        };
        b.reserve(1, 4)?;
        self.apply.insert(key, r);
        Ok(r)
    }
    // The following nodes represent exact sets (ZDD semantics). Missing
    // variables are absent, not free. Exclude every set satisfying f.
    fn exclude(&mut self, z: Id, f: Id, b: &mut Budget) -> Checked<Id> {
        b.spend(1)?;
        if f == UNIT || z == EMPTY {
            return Ok(EMPTY);
        }
        if f == EMPTY || z == UNIT {
            return Ok(z);
        }
        if let Some(&r) = self.avoid.get(&(z, f)) {
            return Ok(r);
        }
        let (p, q) = (self.nodes[z], self.nodes[f]);
        let r = if q.var < p.var {
            self.exclude(z, q.lo, b)?
        } else {
            let (fl, fh) = if q.var == p.var { (q.lo, q.hi) } else { (f, f) };
            let lo = self.exclude(p.lo, fl, b)?;
            let hi = self.exclude(p.hi, fh, b)?;
            if hi == EMPTY {
                lo
            } else {
                self.intern(p.var, lo, hi, b)?
            }
        };
        b.reserve(1, 3)?;
        self.avoid.insert((z, f), r);
        Ok(r)
    }
    fn models(&mut self, f: Id, b: &mut Budget) -> Checked<Id> {
        if f <= UNIT {
            return Ok(f);
        }
        if let Some(&z) = self.minimal.get(&f) {
            return Ok(z);
        }
        let p = self.nodes[f];
        let lo = self.models(p.lo, b)?;
        let all_hi = self.models(p.hi, b)?;
        // A set using v is minimal only if dropping v disables the low branch.
        let hi = self.exclude(all_hi, p.lo, b)?;
        let z = if hi == EMPTY {
            lo
        } else {
            self.intern(p.var, lo, hi, b)?
        };
        b.reserve(1, 2)?;
        self.minimal.insert(f, z);
        Ok(z)
    }
}

/// Reusable, query-order-independent index. The rule graph may contain cycles.
#[derive(Debug)]
pub struct Origins {
    diagram: Diagram,
    values: Vec<Id>,
    roots: Vec<Root>,
}
impl Origins {
    pub fn compile(nodes: &[Why], b: &mut Budget) -> Checked<Self> {
        b.reserve(nodes.len(), 3)?;
        // First occurrence in a depth-first walk keeps sibling choices
        // adjacent, even when source numbers or definition order are shuffled.
        let mut used = vec![false; nodes.len()];
        for node in nodes {
            b.spend(children(node).len())?;
            for &j in children(node) {
                *used.get_mut(j).ok_or(Stop::Invalid)? = true;
            }
        }
        let mut seen = vec![false; nodes.len()];
        let mut vars = BTreeMap::new();
        let mut roots = Vec::new();
        let mut stack = Vec::new();
        for start in (0..nodes.len()).filter(|&i| !used[i]).chain(0..nodes.len()) {
            stack.push(start);
            while let Some(i) = stack.pop() {
                if seen[i] {
                    continue;
                }
                seen[i] = true;
                if let Why::Seed(s) = nodes[i] {
                    if let std::collections::btree_map::Entry::Vacant(entry) = vars.entry(s) {
                        if roots.len() == MAX_VARIABLES {
                            return Err(Stop::Limit);
                        }
                        entry.insert(roots.len());
                        roots.push(s);
                    }
                } else {
                    b.reserve(1, children(&nodes[i]).len())?;
                    stack.extend(children(&nodes[i]).iter().rev().copied());
                }
            }
        }
        let mut diagram = Diagram::new();
        let values = kleene(nodes, b, |node, values, b| {
            if let Why::Seed(s) = node {
                return diagram.intern(vars[s], EMPTY, UNIT, b);
            }
            let and = matches!(node, Why::All(_));
            // Reverse order shares the accumulated suffix of an ordered product.
            children(node)
                .iter()
                .rev()
                .try_fold(usize::from(and), |x, &i| diagram.join(and, x, values[i], b))
        })?;
        Ok(Self {
            diagram,
            values,
            roots,
        })
    }
    pub fn query(&mut self, target: usize, cap: usize, b: &mut Budget) -> Checked<OriginSets> {
        let f = *self.values.get(target).ok_or(Stop::Invalid)?;
        let z = self.diagram.models(f, b)?;
        let mut stats = BTreeMap::new();
        let (count, _) = self.stats(z, &mut stats, b)?;
        if count > cap as u128 {
            let mut smallest = Vec::new();
            let mut i = z;
            while i > UNIT {
                let p = self.diagram.nodes[i];
                if stats[&p.lo].1 > stats[&p.hi].1 {
                    smallest.push(self.roots[p.var]);
                    i = p.hi;
                } else {
                    i = p.lo;
                }
            }
            smallest.sort_unstable();
            return Ok(OriginSets::AtLeast { k: count, smallest });
        }
        b.reserve(count as usize, 1)?;
        let mut out = Vec::new();
        self.expand(z, &mut Vec::new(), &mut out, b)?;
        out.sort_unstable();
        Ok(OriginSets::Exact(out))
    }
    fn stats(
        &self,
        i: Id,
        memo: &mut BTreeMap<Id, (u128, usize)>,
        b: &mut Budget,
    ) -> Checked<(u128, usize)> {
        if let Some(&r) = memo.get(&i) {
            return Ok(r);
        }
        b.reserve(1, 4)?;
        let result = match i {
            EMPTY => (0, usize::MAX),
            UNIT => (1, 0),
            _ => {
                let p = self.diagram.nodes[i];
                let (a, x) = self.stats(p.lo, memo, b)?;
                let (b, y) = self.stats(p.hi, memo, b)?;
                (a.saturating_add(b), x.min(y.saturating_add(1)))
            }
        };
        memo.insert(i, result);
        Ok(result)
    }
    fn expand(
        &self,
        z: Id,
        prefix: &mut Vec<Root>,
        out: &mut Vec<Vec<Root>>,
        b: &mut Budget,
    ) -> Checked<()> {
        b.spend(1)?;
        if z == UNIT {
            b.reserve(1, prefix.len())?;
            let mut copy = prefix.clone();
            copy.sort_unstable();
            out.push(copy);
        } else if z != EMPTY {
            let p = self.diagram.nodes[z];
            self.expand(p.lo, prefix, out, b)?;
            prefix.push(self.roots[p.var]);
            self.expand(p.hi, prefix, out, b)?;
            prefix.pop();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

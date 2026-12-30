use super::{Binding, Fact, Id, Source, Version};
use crate::kernel::{Checked, Rat, Stop, lin::Budget, rat::require};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof {
    Copy(Id),
    All(Vec<Id>),
    Any(Vec<Id>),
}
impl Proof {
    fn parents(&self) -> &[Id] {
        match self {
            Self::Copy(i) => std::slice::from_ref(i),
            Self::All(v) | Self::Any(v) => v,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assertion {
    pub id: Id,
    pub fact: Fact,
    pub proof: Proof,
    pub claimed_weight: Rat,
    pub claims_primary: bool,
    pub citation: Option<Binding>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Source(Source),
    Assert(Assertion),
}
impl Entry {
    fn id(&self) -> Id {
        match self {
            Self::Source(s) => s.id,
            Self::Assert(a) => a.id,
        }
    }
    fn fact(&self) -> &Fact {
        match self {
            Self::Source(s) => &s.fact,
            Self::Assert(a) => &a.fact,
        }
    }
    fn parents(&self) -> &[Id] {
        match self {
            Self::Source(_) => &[],
            Self::Assert(a) => a.proof.parents(),
        }
    }
    fn size(&self) -> usize {
        match self {
            Self::Source(s) => s.bytes.len().saturating_add(s.binding.quote.len()),
            Self::Assert(a) => a.citation.as_ref().map_or(0, |x| x.quote.len()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Primary,
    Derived,
    Retracted,
    Untrusted,
    Laundered,
    Invalid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Manifest,
    Live,
    Withdrawn,
    NoLiveProof,
    SelfPrimary,
    Binding,
    Overclaim,
    Cycle,
    MissingParent,
    BadOperation,
}
impl Reason {
    pub fn status(self) -> Status {
        match self {
            Self::Manifest => Status::Primary,
            Self::Live => Status::Derived,
            Self::Withdrawn => Status::Retracted,
            Self::NoLiveProof => Status::Untrusted,
            Self::SelfPrimary | Self::Binding | Self::Overclaim => Status::Laundered,
            Self::Cycle | Self::MissingParent | Self::BadOperation => Status::Invalid,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub fact: Fact,
    pub reason: Reason,
    pub weight: Rat,
    pub winning_roots: Vec<Vec<Version>>,
    pub stale_ancestors: Vec<Version>,
}
impl Assessment {
    pub fn status(&self) -> Status {
        self.reason.status()
    }
}
pub type Snapshot = BTreeMap<Id, Assessment>;

#[derive(Clone, Debug)]
struct Record {
    entry: Entry,
    /// Only parents present at issue. Future records cannot heal a dangling ID.
    parents: Vec<Id>,
    quarantine: Option<Reason>,
}
#[derive(Clone, Debug)]
struct Support {
    roots: BTreeSet<Version>,
    weight: Rat,
}
type Alternatives = Vec<Support>;

fn insert(out: &mut Alternatives, x: Support, b: &mut Budget) -> Checked<()> {
    if x.roots.len() > 32 {
        return Err(Stop::Limit);
    }
    b.spend(1 + out.len() * 2)?;
    if x.weight.n == 0 {
        return Ok(());
    }
    for y in out.iter_mut() {
        b.spend(1 + y.roots.len() + x.roots.len())?;
        if y.roots == x.roots {
            y.weight = y.weight.max(x.weight)?;
            return Ok(());
        }
    }
    if out.len() >= 128 {
        return Err(Stop::Limit);
    }
    b.reserve(1, x.roots.len() + 1)?;
    out.push(x);
    Ok(())
}
fn prune(mut proofs: Alternatives, b: &mut Budget) -> Checked<Alternatives> {
    proofs.sort_by_key(|x| x.roots.len());
    let mut minimal = Alternatives::new();
    'next: for x in proofs {
        for y in &minimal {
            b.spend(y.roots.len() + x.roots.len() + 2)?;
            if y.roots.is_subset(&x.roots) && !y.weight.cmp_checked(x.weight)?.is_lt() {
                continue 'next;
            }
        }
        minimal.push(x);
    }
    Ok(minimal)
}
fn combine(
    a: &Assertion,
    by_id: &BTreeMap<Id, Alternatives>,
    b: &mut Budget,
) -> Checked<Alternatives> {
    let mut proofs = Vec::new();
    let mut choices = 0;
    if let Proof::Any(ids) = &a.proof {
        for id in ids {
            for x in &by_id[id] {
                choices += 1;
                if choices > 4096 {
                    return Err(Stop::Limit);
                }
                insert(&mut proofs, x.clone(), b)?;
            }
        }
    } else {
        proofs.push(Support {
            roots: BTreeSet::new(),
            weight: Rat::ONE,
        });
        for id in a.proof.parents() {
            let mut product = Vec::new();
            for x in &proofs {
                for y in &by_id[id] {
                    choices += 1;
                    if choices > 4096 {
                        return Err(Stop::Limit);
                    }
                    b.spend(x.roots.len() + y.roots.len() + 2)?;
                    let roots = x.roots.union(&y.roots).copied().collect();
                    insert(
                        &mut product,
                        Support {
                            roots,
                            weight: x.weight.min(y.weight)?,
                        },
                        b,
                    )?;
                }
            }
            proofs = prune(product, b)?;
        }
    }
    prune(proofs, b)
}

/// Entries are immutable after admission. Recompute all support sets for each
/// atomic turn, including stale ancestors of a still-live alternative.
#[derive(Clone, Debug, Default)]
pub struct History {
    records: BTreeMap<Id, Record>,
    versions: BTreeMap<Version, Id>,
    retracted: BTreeSet<Version>,
    projection: Snapshot,
    bytes: usize,
}
impl History {
    pub fn snapshot(&self) -> &Snapshot {
        &self.projection
    }
    pub fn source(&self, id: Id) -> Checked<&Source> {
        match self.records.get(&id).map(|r| &r.entry) {
            Some(Entry::Source(s)) if !self.retracted.contains(&s.binding.version) => Ok(s),
            _ => Err(Stop::Stale),
        }
    }
    pub fn cost_zero(&self, binding: &Binding, fact: &Fact) -> Checked<&Source> {
        let id = self.versions.get(&binding.version).ok_or(Stop::Invalid)?;
        let root = self.source(*id)?;
        require(&root.binding == binding && &root.fact == fact)?;
        root.validate()?;
        Ok(root)
    }
    pub fn turn(
        &mut self,
        withdraw: &[Version],
        batch: &[Entry],
        b: &mut Budget,
    ) -> Checked<&Snapshot> {
        if withdraw.len() > 512 || batch.len() > 512 {
            return Err(Stop::Limit);
        }
        b.spend(self.bytes)?;
        b.reserve(1, self.records.len() * 8 + batch.len() * 8)?;
        let mut next = self.clone();
        for v in withdraw {
            require(next.versions.contains_key(v))?;
            next.retracted.insert(*v);
        }
        let mut fresh = BTreeSet::new();
        for entry in batch {
            let id = entry.id();
            b.spend(entry.size().saturating_add(entry.parents().len()))?;
            if let Some(old) = next.records.get(&id) {
                if &old.entry != entry {
                    return Err(Stop::Stale);
                }
                continue;
            }
            next.bytes = next.bytes.checked_add(entry.size()).ok_or(Stop::Limit)?;
            if next.records.len() >= 512
                || next.bytes > 8 * 1024 * 1024
                || entry.parents().len() > 128
            {
                return Err(Stop::Limit);
            }
            match entry {
                Entry::Source(s) => {
                    s.validate()?;
                    require(next.versions.insert(s.binding.version, id).is_none())?;
                }
                Entry::Assert(a) => {
                    a.fact.validate()?;
                    require(
                        a.claimed_weight.n >= 0 && !a.claimed_weight.cmp_checked(Rat::ONE)?.is_gt(),
                    )?;
                }
            }
            next.records.insert(
                id,
                Record {
                    entry: entry.clone(),
                    parents: vec![],
                    quarantine: None,
                },
            );
            fresh.insert(id);
        }
        for id in &fresh {
            let parents = next.records[id].entry.parents();
            let resolved = parents
                .iter()
                .copied()
                .filter(|p| next.records.contains_key(p))
                .collect::<Vec<_>>();
            let missing = resolved.len() != parents.len();
            let r = next.records.get_mut(id).ok_or(Stop::Invalid)?;
            r.parents = resolved;
            if missing {
                r.quarantine = Some(Reason::MissingParent);
            }
        }
        let projection = next.evaluate(&fresh, b)?;
        for id in fresh {
            let assessment = &projection[&id];
            if matches!(assessment.status(), Status::Invalid | Status::Laundered) {
                next.records.get_mut(&id).ok_or(Stop::Invalid)?.quarantine =
                    Some(assessment.reason);
            }
        }
        next.projection = projection;
        *self = next;
        Ok(&self.projection)
    }

    fn ancestors(&self, id: Id, b: &mut Budget) -> Checked<BTreeSet<Id>> {
        let mut stack = self.records[&id].parents.clone();
        let mut seen = BTreeSet::new();
        while let Some(p) = stack.pop() {
            b.spend(12)?;
            if seen.insert(p) {
                let parents = &self.records[&p].parents;
                b.reserve(1, parents.len() + 1)?;
                stack.extend_from_slice(parents);
            }
        }
        Ok(seen)
    }
    fn issue(&self, id: Id, ancestors: &BTreeSet<Id>) -> Option<Reason> {
        let r = &self.records[&id];
        if ancestors.contains(&id) {
            return Some(Reason::Cycle);
        }
        if let Some(reason) = r.quarantine {
            return Some(reason);
        }
        let Entry::Assert(a) = &r.entry else {
            return None;
        };
        if r.parents.is_empty() {
            return Some(Reason::BadOperation);
        }
        if a.claims_primary {
            return Some(Reason::SelfPrimary);
        }
        if r.parents
            .iter()
            .any(|p| self.records[p].entry.fact() != &a.fact)
        {
            return Some(Reason::Binding);
        }
        if let Some(binding) = &a.citation {
            let valid=self.versions.get(&binding.version).is_some_and(|p|ancestors.contains(p)
                && matches!(&self.records[p].entry,Entry::Source(s) if s.binding==*binding && s.fact==a.fact));
            if !valid {
                return Some(Reason::Binding);
            }
        }
        None
    }
    fn evaluate(&self, fresh: &BTreeSet<Id>, b: &mut Budget) -> Checked<Snapshot> {
        let mut states = Snapshot::new();
        let mut proofs = BTreeMap::new();
        let mut pending = BTreeSet::new();
        for (&id, r) in &self.records {
            let ancestors = self.ancestors(id, b)?;
            let stale = ancestors
                .iter()
                .filter_map(|p| match &self.records[p].entry {
                    Entry::Source(s) if self.retracted.contains(&s.binding.version) => {
                        Some(s.binding.version)
                    }
                    _ => None,
                })
                .collect::<BTreeSet<_>>();
            let mut state = Assessment {
                fact: r.entry.fact().clone(),
                reason: Reason::NoLiveProof,
                weight: Rat::ZERO,
                winning_roots: vec![],
                stale_ancestors: stale.into_iter().collect(),
            };
            let mut paths = vec![];
            if let Some(reason) = self.issue(id, &ancestors) {
                state.reason = reason;
            } else if let Entry::Source(s) = &r.entry {
                let v = s.binding.version;
                if self.retracted.contains(&v) {
                    state.reason = Reason::Withdrawn;
                } else {
                    state.reason = Reason::Manifest;
                    state.weight = s.weight;
                    state.winning_roots = vec![vec![v]];
                    paths.push(Support {
                        roots: BTreeSet::from([v]),
                        weight: s.weight,
                    });
                }
            } else {
                pending.insert(id);
            }
            if !pending.contains(&id) {
                proofs.insert(id, paths);
            }
            states.insert(id, state);
        }
        while !pending.is_empty() {
            let start = pending.len();
            b.reserve(1, start)?;
            for id in pending.iter().copied().collect::<Vec<_>>() {
                let r = &self.records[&id];
                b.spend(1 + r.parents.len() * 10)?;
                if !r.parents.iter().all(|p| proofs.contains_key(p)) {
                    continue;
                }
                let Entry::Assert(a) = &r.entry else {
                    return Err(Stop::Invalid);
                };
                let mut paths = combine(a, &proofs, b)?;
                let best = paths.iter().try_fold(Rat::ZERO, |q, p| q.max(p.weight))?;
                let state = states.get_mut(&id).ok_or(Stop::Invalid)?;
                if fresh.contains(&id) && a.claimed_weight.cmp_checked(best)?.is_gt() {
                    state.reason = Reason::Overclaim;
                    paths.clear();
                } else {
                    state.weight = best.min(a.claimed_weight)?;
                    if state.weight.n == 0 {
                        paths.clear();
                    } else {
                        state.reason = Reason::Live;
                        for p in &mut paths {
                            p.weight = p.weight.min(a.claimed_weight)?;
                        }
                        paths = prune(paths, b)?;
                        state.winning_roots = paths
                            .iter()
                            .filter(|p| p.weight == state.weight)
                            .map(|p| p.roots.iter().copied().collect())
                            .collect();
                        state.winning_roots.sort();
                    }
                }
                proofs.insert(id, paths);
                pending.remove(&id);
            }
            require(pending.len() < start)?;
        }
        Ok(states)
    }
}

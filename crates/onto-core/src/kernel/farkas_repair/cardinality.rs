use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimumSet {
    pub rows: Vec<usize>,
    /// Minimum weighted L1 on this particular cardinality-optimal set.
    pub repair: Repair,
    /// Mask of allowed edits -> IIS still present. These cuts rule out all
    /// smaller supports, including supports never visited by the search.
    pub cuts: BTreeMap<u128, Farkas>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cardinality {
    Minimum(MinimumSet),
    Irreparable(Farkas),
}

fn subset(indices: &[usize]) -> u128 {
    indices.iter().fold(0, |mask, &i| mask | (1u128 << i))
}
fn branch(mask: u128, mut choices: u128, pending: &mut Vec<u128>, b: &mut Budget) -> Checked<()> {
    b.reserve(choices.count_ones() as usize, 1)?;
    while choices != 0 {
        let bit = 1u128 << (127 - choices.leading_zeros());
        pending.push(mask | bit);
        choices ^= bit;
    }
    Ok(())
}

impl Problem {
    /// Iterative deepening on IIS hitting sets. At any infeasible node an
    /// extension must edit at least one row of its ray. Memoization removes
    /// order duplicates. No intermediate upper bound is called a minimum.
    pub fn minimum_cardinality(
        &self,
        mut max_nodes: usize,
        b: &mut Budget,
    ) -> Checked<Cardinality> {
        let editable = self.validate(b)?;
        let mut cuts = BTreeMap::new();
        for depth in 0..=editable.count_ones() {
            let mut stack = vec![0u128];
            let mut seen = BTreeSet::new();
            while let Some(mask) = stack.pop() {
                b.spend(1)?;
                if !seen.insert(mask) {
                    continue;
                }
                b.reserve(1, 2)?;
                let cert = match cuts.entry(mask) {
                    std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        max_nodes = max_nodes.checked_sub(1).ok_or(Stop::Limit)?;
                        match self.optimize(mask, b)? {
                            Optimum::Repaired(repair) => {
                                let rows = repair.support();
                                require(subset(&rows) == mask)?;
                                cuts.retain(|m, _| m.count_ones() < depth);
                                let result =
                                    Cardinality::Minimum(MinimumSet { rows, repair, cuts });
                                self.verify_cardinality(&result, b)?;
                                return Ok(result);
                            }
                            Optimum::Irreparable(cert) => entry.insert(cert),
                        }
                    }
                };
                let support = cert
                    .y
                    .iter()
                    .enumerate()
                    .fold(0u128, |s, (i, q)| s | (u128::from(q.n != 0) << i));
                let choices = support & editable;
                if choices == 0 {
                    self.verify_iis(editable, cert, b)?;
                    return Ok(Cardinality::Irreparable(cert.clone()));
                }
                if mask.count_ones() < depth {
                    branch(mask, choices, &mut stack, b)?;
                }
            }
        }
        Err(Stop::Invalid)
    }

    /// Check the upper bound with a primal repair and the lower bound by
    /// replaying the covering proof. Does not invoke simplex or an LP solver.
    pub fn verify_cardinality(&self, answer: &Cardinality, b: &mut Budget) -> Checked<()> {
        let editable = self.validate(b)?;
        let c = match answer {
            Cardinality::Irreparable(f) => return self.verify_iis(editable, f, b).map(|_| ()),
            Cardinality::Minimum(c) => c,
        };
        require(c.rows.len() <= self.rows.len() && c.rows.iter().all(|&i| i < self.rows.len()))?;
        let mask = subset(&c.rows);
        require(mask & !editable == 0)?;
        self.verify_repair(mask, &c.repair, b)?;
        require(c.rows == c.repair.support())?;
        if c.rows.is_empty() {
            return require(c.cuts.is_empty());
        }
        let mut stack = vec![0u128];
        let mut visited = BTreeSet::new();
        while let Some(partial) = stack.pop() {
            if !visited.insert(partial) {
                continue;
            }
            b.reserve(1, 2)?;
            let cert = c.cuts.get(&partial).ok_or(Stop::Invalid)?;
            let options = self.verify_iis(partial, cert, b)? & editable;
            require(options != 0)?;
            if (partial.count_ones() as usize) + 1 < c.rows.len() {
                branch(partial, options, &mut stack, b)?;
            }
        }
        require(visited.len() == c.cuts.len())
    }
}

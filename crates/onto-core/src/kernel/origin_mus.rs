//! One inclusion-minimal set of supporting roots, with independent evidence
//! for both infeasibility and each possible single-root omission.
use crate::kernel::{
    Answer, Checked, Rat, Stop,
    lin::{self, Budget, Linear},
    rat::require,
    sheaf_h1::{Edge, Graph, Kind},
};
mod origins;
pub use origins::{OriginSets, Origins};

pub type Root = u32;
const MAX_ROOTS: usize = 256;
const MAX_RULES: usize = 16_384;
const MAX_REFERENCES: usize = 65_536;
const MAX_VARS: usize = 32;
const MAX_ROWS: usize = 96;
const MAX_PIVOTS: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    Seed(Root),
    All(Vec<usize>),
    Any(Vec<usize>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Equal,
    AtMost,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub a: Vec<Rat>,
    pub relation: Relation,
    pub b: Rat,
    /// None is an immutable background axiom.
    pub when: Option<usize>,
}
impl Row {
    pub fn sparse(
        vars: usize,
        terms: &[(usize, Rat)],
        relation: Relation,
        b: Rat,
        when: Option<usize>,
    ) -> Checked<Self> {
        if vars > MAX_VARS || terms.len() > 8192 {
            return Err(Stop::Limit);
        }
        b.validate()?;
        let mut a = vec![Rat::ZERO; vars];
        for &(j, q) in terms {
            let v = a.get_mut(j).ok_or(Stop::Invalid)?;
            *v = v.add(q)?;
        }
        Ok(Self {
            a,
            relation,
            b,
            when,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    pub vars: usize,
    /// Distinct, sorted source IDs. The full inventory survives every activation.
    pub roots: Vec<Root>,
    pub why: Vec<Why>,
    pub rows: Vec<Row>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dual {
    /// Original row indices, including active rows whose weights are zero.
    pub row_ids: Vec<usize>,
    /// Signed for equalities, nonnegative for upper bounds.
    pub y: Vec<Rat>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OriginCore {
    pub keep: Vec<Root>,
    pub dual: Dual,
    pub without: Vec<(Root, Vec<Rat>)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conflict {
    BackgroundConflict(Dual),
    Core(OriginCore),
}
pub type Outcome = Answer<Vec<Rat>, Conflict>;
enum Feasibility {
    Point(Vec<Rat>),
    Infeasible(Dual),
}

fn sorted<T: Ord>(xs: &[T]) -> bool {
    xs.windows(2).all(|w| w[0] < w[1])
}

impl System {
    fn validate(&self, b: &mut Budget) -> Checked<()> {
        if self.vars > MAX_VARS
            || self.rows.len() > MAX_ROWS
            || self.roots.len() > MAX_ROOTS
            || self.why.len() > MAX_RULES
        {
            return Err(Stop::Limit);
        }
        require(sorted(&self.roots))?;
        b.spend(self.roots.len() + self.why.len())?;
        let mut refs = 0usize;
        let mut declared = [false; MAX_ROOTS];
        for node in &self.why {
            match node {
                Why::Seed(s) => {
                    b.spend(6)?;
                    let i = self.roots.binary_search(s).map_err(|_| Stop::Invalid)?;
                    declared[i] = true;
                }
                Why::All(v) | Why::Any(v) => {
                    refs = refs.checked_add(v.len()).ok_or(Stop::Limit)?;
                    if refs > MAX_REFERENCES {
                        return Err(Stop::Limit);
                    }
                    b.spend(v.len())?;
                    require(!v.is_empty() && v.iter().all(|&j| j < self.why.len()))?;
                }
            }
        }
        require(declared[..self.roots.len()].iter().all(|&seeded| seeded))?;
        b.spend(self.rows.len() * (self.vars + 2))?;
        for row in &self.rows {
            require(row.a.len() == self.vars && row.when.is_none_or(|i| i < self.why.len()))?;
            row.b.validate()?;
            for q in &row.a {
                q.validate()?;
            }
        }
        Ok(())
    }
    fn active(&self, roots: &[Root], b: &mut Budget) -> Checked<Vec<usize>> {
        // Nonempty positive clauses without a live seed have bottom as
        // their least fixed point, including every unseeded cyclic SCC.
        if roots.is_empty() {
            b.reserve(self.rows.len(), 1)?;
            return Ok(self
                .rows
                .iter()
                .enumerate()
                .filter_map(|(i, row)| row.when.is_none().then_some(i))
                .collect());
        }
        b.reserve(1, self.why.len() + self.rows.len())?;
        let enabled = origins::kleene(&self.why, b, |node, values, _| {
            Ok(match node {
                Why::Seed(s) => roots.binary_search(s).is_ok(),
                Why::All(v) => v.iter().all(|&j| values[j]),
                Why::Any(v) => v.iter().any(|&j| values[j]),
            })
        })?;
        Ok(self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| row.when.is_none_or(|j| enabled[j]).then_some(i))
            .collect())
    }
    fn point(&self, ids: &[usize], point: &[Rat], b: &mut Budget) -> Checked<()> {
        require(point.len() == self.vars)?;
        for q in point {
            q.validate()?;
        }
        for &i in ids {
            let row = &self.rows[i];
            let value = lin::dot(&row.a, point, b)?;
            require(match row.relation {
                Relation::Equal => value == row.b,
                Relation::AtMost => !value.cmp_checked(row.b)?.is_gt(),
            })?;
        }
        Ok(())
    }
    fn dual(&self, ids: &[usize], dual: &Dual, b: &mut Budget) -> Checked<()> {
        require(ids == dual.row_ids && ids.len() == dual.y.len())?;
        b.reserve(1, self.vars)?;
        b.spend(ids.len() * (self.vars + 1) * 4)?;
        let mut sum = vec![Rat::ZERO; self.vars];
        let mut rhs = Rat::ZERO;
        for (&i, &q) in ids.iter().zip(&dual.y) {
            let row = &self.rows[i];
            q.validate()?;
            require(row.relation == Relation::Equal || q.n >= 0)?;
            for (s, c) in sum.iter_mut().zip(&row.a) {
                *s = s.add(q.mul(*c)?)?;
            }
            rhs = rhs.add(q.mul(row.b)?)?;
        }
        require(rhs.n < 0 && sum.iter().all(|q| q.n == 0))
    }
    /// Recognize incidence rows in original coordinates. A forest gives the
    /// same certificate interface without reducing a dense matrix per omission.
    fn differences(&self, ids: &[usize], b: &mut Budget) -> Checked<Option<Feasibility>> {
        b.reserve(ids.len(), 3)?;
        b.spend(ids.len() * self.vars)?;
        let mut edges = Vec::with_capacity(ids.len());
        for &i in ids {
            let row = &self.rows[i];
            let mut from = None;
            let mut to = None;
            for (j, &q) in row.a.iter().enumerate() {
                if q == Rat::ZERO {
                    continue;
                }
                if q == Rat::ONE && to.is_none() {
                    to = Some(j);
                } else if q == Rat::integer(-1) && from.is_none() {
                    from = Some(j);
                } else {
                    return Ok(None);
                }
            }
            let (Some(from), Some(to)) = (from, to) else {
                return Ok(None);
            };
            edges.push(Edge {
                from,
                to,
                value: row.b,
            });
        }
        let graph = Graph {
            kind: Kind::Additive,
            vertices: self.vars,
            edges,
        };
        Ok(Some(match graph.forest(b) {
            Answer::Proved(s) => Feasibility::Point(s.values),
            Answer::Refuted(cycle) => Feasibility::Infeasible(Dual {
                row_ids: ids.to_vec(),
                y: graph
                    .additive_dual(&cycle, b)?
                    .into_iter()
                    .map(Rat::neg)
                    .collect::<Checked<_>>()?,
            }),
            Answer::Unknown(stop) => return Err(stop),
        }))
    }
    fn solve(&self, roots: &[Root], b: &mut Budget) -> Checked<Feasibility> {
        let ids = self.active(roots, b)?;
        let equalities = ids
            .iter()
            .all(|&i| self.rows[i].relation == Relation::Equal);
        let answer = if equalities && let Some(proof) = self.differences(&ids, b)? {
            proof
        } else if equalities {
            b.reserve(ids.len(), self.vars + 3)?;
            let a = ids
                .iter()
                .map(|&i| self.rows[i].a.clone())
                .collect::<Vec<_>>();
            let rhs = ids.iter().map(|&i| self.rows[i].b).collect::<Vec<_>>();
            match lin::solve(&a, self.vars, &rhs, b)?.1 {
                Linear::Point(x) => Feasibility::Point(x),
                Linear::Dual(y) => Feasibility::Infeasible(Dual {
                    row_ids: ids.clone(),
                    y: y.into_iter().map(Rat::neg).collect::<Checked<_>>()?,
                }),
            }
        } else {
            self.phase_one(&ids, b)?
        };
        match &answer {
            Feasibility::Point(x) => self.point(&ids, x, b)?,
            Feasibility::Infeasible(y) => self.dual(&ids, y, b)?,
        }
        Ok(answer)
    }

    /// Exact Phase I. Split each free variable into positive and negative
    /// parts, orient each RHS nonnegative, add a slack to each inequality
    /// and start with all artificial columns basic. Last row stores c - π A
    /// and negative artificial mass. Bland's rule breaks both kinds of tie.
    fn phase_one(&self, ids: &[usize], b: &mut Budget) -> Checked<Feasibility> {
        let (n, m) = (self.vars, ids.len());
        let art = 2 * n + m;
        let rhs = art + m;
        b.reserve(m + 1, rhs + 1)?;
        b.reserve(m, 4)?;
        let mut t = vec![vec![Rat::ZERO; rhs + 1]; m + 1];
        let mut basis = (art..rhs).collect::<Vec<_>>();
        let mut signs = Vec::with_capacity(m);
        for (i, &idx) in ids.iter().enumerate() {
            b.spend(4 * (rhs + 1) + 4 * n)?;
            let row = &self.rows[idx];
            let sign = Rat::integer(if row.b.n < 0 { -1 } else { 1 });
            signs.push(sign);
            for (j, &q) in row.a.iter().enumerate() {
                t[i][j] = q.mul(sign)?;
                t[i][j + n] = t[i][j].neg()?;
            }
            if row.relation == Relation::AtMost {
                t[i][2 * n + i] = sign;
            }
            t[i][art + i] = Rat::ONE;
            t[i][rhs] = row.b.abs()?;
            t[m][art + i] = Rat::ONE;
            lin::eliminate(&mut t, m, i, Rat::ONE)?;
        }
        for step in 0..=MAX_PIVOTS {
            b.spend(rhs + 1)?;
            if t[m][rhs] == Rat::ZERO {
                b.reserve(1, n)?;
                let mut x = vec![Rat::ZERO; n];
                for (i, &col) in basis.iter().enumerate() {
                    if col < n {
                        x[col] = x[col].add(t[i][rhs])?;
                    } else if col < 2 * n {
                        x[col - n] = x[col - n].sub(t[i][rhs])?;
                    }
                }
                return Ok(Feasibility::Point(x));
            }
            let Some(col) = (0..rhs).find(|&j| t[m][j].n < 0) else {
                // π = c_B^T B^-1. Each artificial column started as e_i.
                let y = signs
                    .iter()
                    .enumerate()
                    .map(|(i, s)| t[m][art + i].sub(Rat::ONE)?.mul(*s))
                    .collect::<Checked<_>>()?;
                return Ok(Feasibility::Infeasible(Dual {
                    row_ids: ids.to_vec(),
                    y,
                }));
            };
            if step == MAX_PIVOTS {
                return Err(Stop::Limit);
            }
            require(lin::pivot(&mut t, &mut basis, col, b)?)?;
        }
        Err(Stop::Limit)
    }

    pub fn core(&self, b: &mut Budget) -> Outcome {
        self.search(b).unwrap_or_else(Answer::Unknown)
    }
    /// Lift a particular contradiction to its proposed leaf support. Every
    /// nonzero coordinate must still be active, and each omitted root must
    /// admit a point for *all* remaining active rows. If another conflict
    /// survives, the proposed roots cannot be certified as a minimal core.
    pub fn certify_origin(
        &self,
        keep: Vec<Root>,
        full_dual: &[Rat],
        b: &mut Budget,
    ) -> Checked<OriginCore> {
        self.validate(b)?;
        require(
            full_dual.len() == self.rows.len()
                && !keep.is_empty()
                && sorted(&keep)
                && keep.iter().all(|q| self.roots.binary_search(q).is_ok()),
        )?;
        let row_ids = self.active(&keep, b)?;
        b.reserve(self.rows.len(), 2)?;
        for (i, &q) in full_dual.iter().enumerate() {
            q.validate()?;
            require(q.n == 0 || row_ids.binary_search(&i).is_ok())?;
        }
        let y = row_ids.iter().map(|&j| full_dual[j]).collect();
        let dual = Dual { row_ids, y };
        self.dual(&dual.row_ids, &dual, b)?;
        let mut without = Vec::new();
        for (i, &key) in keep.iter().enumerate() {
            b.reserve(1, keep.len())?;
            let mut subset = keep.clone();
            subset.remove(i);
            let Feasibility::Point(point) = self.solve(&subset, b)? else {
                return Err(Stop::Unsupported);
            };
            without.push((key, point));
        }
        Ok(OriginCore {
            keep,
            dual,
            without,
        })
    }
    fn search(&self, b: &mut Budget) -> Checked<Outcome> {
        self.validate(b)?;
        if let Feasibility::Infeasible(y) = self.solve(&[], b)? {
            return Ok(Answer::Refuted(Conflict::BackgroundConflict(y)));
        }
        let mut keep = self.roots.clone();
        let mut dual = match self.solve(&keep, b)? {
            Feasibility::Point(x) => return Ok(Answer::Proved(x)),
            Feasibility::Infeasible(y) => y,
        };
        let mut without = Vec::new();
        for &root in &self.roots {
            b.reserve(1, keep.len())?;
            let trial = keep
                .iter()
                .copied()
                .filter(|&r| r != root)
                .collect::<Vec<_>>();
            match self.solve(&trial, b)? {
                Feasibility::Point(x) => without.push((root, x)),
                Feasibility::Infeasible(y) => {
                    keep = trial;
                    dual = y;
                }
            }
        }
        let result = Answer::Refuted(Conflict::Core(OriginCore {
            keep,
            dual,
            without,
        }));
        self.verify(&result, b)?;
        Ok(result)
    }

    /// Re-expand the frozen formula on the final roots and on each deletion.
    /// Does not rerun either feasibility solver.
    pub fn verify(&self, result: &Outcome, b: &mut Budget) -> Checked<()> {
        self.validate(b)?;
        match result {
            Answer::Unknown(_) => Err(Stop::Unsupported),
            Answer::Proved(x) => self.point(&self.active(&self.roots, b)?, x, b),
            Answer::Refuted(Conflict::BackgroundConflict(y)) => {
                self.dual(&self.active(&[], b)?, y, b)
            }
            Answer::Refuted(Conflict::Core(c)) => {
                require(
                    !c.keep.is_empty()
                        && c.keep.len() <= self.roots.len()
                        && sorted(&c.keep)
                        && c.keep.iter().all(|r| self.roots.binary_search(r).is_ok())
                        && c.without.len() == c.keep.len(),
                )?;
                self.dual(&self.active(&c.keep, b)?, &c.dual, b)?;
                for (&s, (key, x)) in c.keep.iter().zip(&c.without) {
                    require(s == *key)?;
                    b.reserve(1, c.keep.len())?;
                    let smaller = c
                        .keep
                        .iter()
                        .copied()
                        .filter(|&j| j != s)
                        .collect::<Vec<_>>();
                    self.point(&self.active(&smaller, b)?, x, b)?;
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Relation::{AtMost, Equal};
    const I: fn(i128) -> Rat = Rat::integer;
    fn row(a: &[i128], relation: Relation, rhs: i128, when: Option<usize>) -> Row {
        Row {
            a: a.iter().copied().map(I).collect(),
            relation,
            b: I(rhs),
            when,
        }
    }
    fn example() -> System {
        System {
            vars: 1,
            roots: vec![1, 2, 3, 4],
            why: vec![
                Why::Seed(1),
                Why::Seed(2),
                Why::Seed(3),
                Why::Seed(4),
                Why::Any(vec![0, 1]),
                Why::All(vec![2, 3]),
            ],
            rows: vec![
                row(&[1], AtMost, 1, Some(4)),
                row(&[-1], AtMost, -2, Some(5)),
            ],
        }
    }
    #[test]
    fn alternatives_and_conjunctive_authority() -> Checked<()> {
        let s = example();
        let b = &mut Budget::default();
        let result = s.core(b);
        s.verify(&result, b)?;
        let Answer::Refuted(Conflict::Core(c)) = result else {
            panic!()
        };
        assert_eq!(c.keep, [2, 3, 4]);
        assert_eq!(c.dual.y, [I(1), I(1)]);
        assert_eq!(c.without[0].1, [I(2)]);
        Ok(())
    }
    #[test]
    fn tampered_omission_weight_and_activation() {
        let s = example();
        let b = &mut Budget::default();
        let Answer::Refuted(Conflict::Core(c)) = s.core(b) else {
            panic!()
        };
        for mutation in 0..6 {
            let mut fake = c.clone();
            match mutation {
                0 => fake.dual.y[0] = I(-1),
                1 => fake.dual.row_ids.reverse(),
                2 => fake.without[0].1[0] = I(1),
                3 => fake.without[1].0 = 2,
                4 => fake.keep.push(4),
                _ => {
                    fake.without.pop();
                }
            }
            assert!(s.verify(&Answer::Refuted(Conflict::Core(fake)), b).is_err());
        }
    }
    #[test]
    fn signed_equality_circuit_and_merged_terms() -> Checked<()> {
        let mut s = System {
            vars: 2,
            roots: vec![1, 2, 3],
            why: (1..=3).map(Why::Seed).collect(),
            rows: vec![
                row(&[1, 0], Equal, 1, Some(0)),
                row(&[0, 1], Equal, 1, Some(1)),
                Row::sparse(2, &[(0, I(2)), (0, I(-1)), (1, I(1))], Equal, I(3), Some(2))?,
            ],
        };
        let b = &mut Budget::default();
        let result = s.core(b);
        s.verify(&result, b)?;
        let Answer::Refuted(Conflict::Core(c)) = result else {
            panic!()
        };
        assert_eq!(c.keep, s.roots);
        assert_eq!(c.dual.y, [I(1), I(1), I(-1)]);
        s.rows[2].b = I(2);
        assert!(matches!(s.core(b), Answer::Proved(_)));
        Ok(())
    }
    #[test]
    fn background_and_malformed_dag() {
        let mut s = example();
        let b = &mut Budget::default();
        for r in &mut s.rows {
            r.when = None;
        }
        assert!(matches!(
            s.core(b),
            Answer::Refuted(Conflict::BackgroundConflict(_))
        ));
        s.why[0] = Why::All(vec![1]);
        assert_eq!(s.core(b), Answer::Unknown(Stop::Invalid));
        s.why[0] = Why::Any(vec![]);
        assert_eq!(s.core(b), Answer::Unknown(Stop::Invalid));
        assert_eq!(
            example().core(&mut Budget::new(20, 20)),
            Answer::Unknown(Stop::Limit)
        );
    }
    #[test]
    fn unrestricted_variables_mixed_constraints() -> Checked<()> {
        let mut s = System {
            vars: 2,
            roots: vec![0, 1],
            why: vec![Why::Seed(0), Why::Seed(1)],
            rows: vec![
                row(&[1, 1], Equal, -3, None),
                row(&[1, 0], AtMost, -2, Some(0)),
                row(&[0, 1], AtMost, -2, Some(1)),
            ],
        };
        let b = &mut Budget::default();
        let p = s.core(b);
        s.verify(&p, b)?;
        assert!(matches!(p, Answer::Refuted(Conflict::Core(_))));
        s.rows[2].b = I(-1);
        assert_eq!(s.core(b), Answer::Proved(vec![I(-2), I(-1)]));
        Ok(())
    }
    #[test]
    fn mixed_planar_systems_against_half_integer_grid() -> Checked<()> {
        // Inside the closed square every nonempty feasible polytope has
        // a vertex. Determinants of the {-1,0,1} normals have magnitude at
        // most two, so this grid includes every possible vertex.
        let mut seed = 31_u64;
        let mut draw = |k: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 32) % k) as i128
        };
        for _ in 0..256 {
            let mut rows = vec![
                row(&[1, 0], AtMost, 2, None),
                row(&[-1, 0], AtMost, 2, None),
                row(&[0, 1], AtMost, 2, None),
                row(&[0, -1], AtMost, 2, None),
            ];
            for i in 0..5 {
                let a = [draw(3) - 1, draw(3) - 1];
                let relation = if draw(3) == 0 { Equal } else { AtMost };
                rows.push(row(&a, relation, draw(7) - 3, Some(i)));
            }
            let s = System {
                vars: 2,
                roots: vec![1, 2, 3],
                why: vec![
                    Why::Seed(1),
                    Why::Seed(2),
                    Why::Seed(3),
                    Why::All(vec![0, 1]),
                    Why::Any(vec![0, 2]),
                ],
                rows,
            };
            let grid = |roots: &[Root]| {
                let [a, b, c] = [1, 2, 3].map(|x| roots.contains(&x));
                let enabled = [a, b, c, a && b, a || c];
                (-4..=4).any(|x| {
                    (-4..=4).any(|y| {
                        s.rows[4..].iter().zip(enabled).all(|(r, on)| {
                            let left = r.a[0].n * x + r.a[1].n * y;
                            !on || if r.relation == Equal {
                                left == 2 * r.b.n
                            } else {
                                left <= 2 * r.b.n
                            }
                        })
                    })
                })
            };
            let b = &mut Budget::default();
            let answer = s.core(b);
            s.verify(&answer, b)?;
            assert_eq!(matches!(answer, Answer::Proved(_)), grid(&s.roots));
            if let Answer::Refuted(Conflict::Core(c)) = answer {
                assert!(!grid(&c.keep));
                for i in 0..c.keep.len() {
                    let mut smaller = c.keep.clone();
                    smaller.remove(i);
                    assert!(grid(&smaller));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn one_variable_grid_against_exact_endpoints() -> Checked<()> {
        for a in -2..=2 {
            for c in -2..=2 {
                for u in -3..=3 {
                    for v in -3..=3 {
                        let s = System {
                            vars: 1,
                            roots: vec![0, 1],
                            why: vec![Why::Seed(0), Why::Seed(1)],
                            rows: vec![
                                row(&[a], AtMost, u, Some(0)),
                                row(&[c], AtMost, v, Some(1)),
                            ],
                        };
                        let b = &mut Budget::default();
                        let answer = s.core(b);
                        s.verify(&answer, b)?;
                        let exists = (-6..=6).any(|k| a * k <= 2 * u && c * k <= 2 * v);
                        assert_eq!(matches!(answer, Answer::Proved(_)), exists);
                    }
                }
            }
        }
        Ok(())
    }
}

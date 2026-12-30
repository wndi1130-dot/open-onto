use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certified {
    pub dm: Decomposition,
    pub rank: usize,
    pub witness: Linear,
    /// Coordinate sensors sufficient for numerical uniqueness. A contradiction
    /// has no placement. Singular blocks may require more than the DM slack.
    pub numerical_sensors: Option<Vec<usize>>,
}

/// Try the causal order with the unmatched U columns fixed to zero. A
/// singular diagonal block or inconsistent residual requires global rank
/// revelation, as earlier free parameters might change downstream residuals.
fn triangular(
    a: &[Vec<Rat>],
    rhs: &[Rat],
    dm: &Decomposition,
    b: &mut Budget,
) -> Checked<Option<Vec<Rat>>> {
    let n = dm.matching.var_to_eq.len();
    b.reserve(n, 1)?;
    let mut x = vec![Rat::ZERO; n];
    for block in std::iter::once(&dm.over).chain(&dm.well).chain([&dm.under]) {
        if block.equations.is_empty() {
            continue;
        }
        b.reserve(block.variables.len(), 1)?;
        let vars: Vec<_> = block
            .variables
            .iter()
            .copied()
            .filter(|&j| dm.matching.var_to_eq[j].is_some())
            .collect();
        b.reserve(block.equations.len(), vars.len() + 2)?;
        let mut matrix = Vec::new();
        let mut residual = Vec::new();
        for &i in &block.equations {
            matrix.push(vars.iter().map(|&j| a[i][j]).collect());
            residual.push(rhs[i].sub(lin::dot(&a[i], &x, b)?)?);
        }
        let (rank, solution) = lin::solve(&matrix, vars.len(), &residual, b)?;
        let Linear::Point(values) = solution else {
            return Ok(None);
        };
        if rank < vars.len() {
            return Ok(None);
        }
        for (&j, q) in vars.iter().zip(values) {
            x[j] = q;
        }
    }
    Ok(Some(x))
}

pub fn certify(
    a: &[Vec<Rat>],
    variables: usize,
    rhs: &[Rat],
    b: &mut Budget,
) -> Checked<Certified> {
    require(a.len() == rhs.len())?;
    for q in rhs {
        q.validate()?;
    }
    let graph = Bipartite::from_matrix(a, variables, b)?;
    let dm = graph.decompose(b)?;
    let (rank, witness, numerical_sensors) = if let Some(x) = triangular(a, rhs, &dm, b)? {
        (
            dm.matching.size(),
            Linear::Point(x),
            Some(dm.sensors.clone()),
        )
    } else {
        let (rank, proof) = lin::solve(a, variables, rhs, b)?;
        let sensors = if matches!(proof, Linear::Point(_)) {
            let piv = lin::pivot_columns(a, variables, b)?;
            Some(
                (0..variables)
                    .filter(|j| piv.binary_search(j).is_err())
                    .collect(),
            )
        } else {
            None
        };
        (rank, proof, sensors)
    };
    let claim = Certified {
        dm,
        rank,
        witness,
        numerical_sensors,
    };
    claim.verify(a, variables, rhs, b)?;
    Ok(claim)
}

impl Certified {
    /// Check the original equations across O, every W block and U. A
    /// structural rank alone never licenses a numerical verdict.
    pub fn verify(
        &self,
        a: &[Vec<Rat>],
        variables: usize,
        rhs: &[Rat],
        b: &mut Budget,
    ) -> Checked<()> {
        require(a.len() == rhs.len())?;
        let pattern = Bipartite::from_matrix(a, variables, b)?;
        pattern.verify(&self.dm, b)?;
        lin::verify_rank(a, variables, self.rank, b)?;
        match (&self.witness, &self.numerical_sensors) {
            (Linear::Point(x), Some(sensors)) => {
                require(x.len() == variables && sensors.len() == variables - self.rank)?;
                require(
                    sensors.windows(2).all(|w| w[0] < w[1])
                        && sensors.last().is_none_or(|&i| i < variables),
                )?;
                for q in x {
                    q.validate()?;
                }
                for (row, &q) in a.iter().zip(rhs) {
                    require(lin::dot(row, x, b)? == q)?;
                }
                if !sensors.is_empty() {
                    // The unsensed columns must be independent. Each added
                    // coordinate functional can increase rank by at most one.
                    b.reserve(a.len(), self.rank + 1)?;
                    let remaining: Vec<Vec<_>> = a
                        .iter()
                        .map(|row| {
                            row.iter()
                                .enumerate()
                                .filter_map(|(j, &q)| {
                                    sensors.binary_search(&j).is_err().then_some(q)
                                })
                                .collect()
                        })
                        .collect();
                    lin::verify_rank(&remaining, self.rank, self.rank, b)?;
                }
                Ok(())
            }
            (Linear::Dual(y), None) => lin::verify_dual(a, variables, rhs, y, b),
            _ => Err(Stop::Invalid),
        }
    }
}

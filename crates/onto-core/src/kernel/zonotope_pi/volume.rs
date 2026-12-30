//! Relative volume of the sum of symmetric segments [-g_i, g_i].
//! A rational coordinate chart avoids asking Rat to represent sqrt(2).
use super::{Budget, Checked, Rat, Stop, TWO, lin};

pub const MAX_VOLUME_RANK: usize = 4;
pub const MAX_MINORS: usize = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Measure {
    /// Volume in the selected independent coordinate axes and the square of
    /// intrinsic Euclidean volume (independent of the choice of chart).
    Exact {
        projected: Rat,
        euclidean_squared: Rat,
    },
    /// Both entries are rational upper bounds in volume units.
    UpperBound { projected: Rat, euclidean: Rat },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Volume {
    pub dim: usize,
    pub axes: Vec<usize>,
    pub measure: Measure,
}

fn within_cap(n: usize, r: usize) -> bool {
    if r > MAX_VOLUME_RANK {
        return false;
    }
    let mut count = 1_u128;
    for j in 1..=r {
        count = count * (n + 1 - j) as u128 / j as u128;
        if count > MAX_MINORS as u128 {
            return false;
        }
    }
    true
}
fn product(xs: &[Rat]) -> Checked<Rat> {
    xs.iter().copied().try_fold(Rat::ONE, Rat::mul)
}

fn upper(g: &[Vec<Rat>], axes: &[usize], b: &mut Budget) -> Checked<Measure> {
    // Axis-aligned enclosing box in the chart. In the ambient metric use
    // Hadamard and e_r(2 ||g_i||_1), evaluated without enumerating subsets.
    let r = axes.len();
    b.reserve(2, r + 1)?;
    let mut widths = vec![Rat::ZERO; r];
    let mut sums = vec![Rat::ZERO; r + 1];
    sums[0] = Rat::ONE;
    for (i, row) in g.iter().enumerate() {
        b.spend(row.len().saturating_mul(2))?;
        b.spend(r.saturating_mul(6))?;
        for (w, &j) in widths.iter_mut().zip(axes) {
            *w = w.add(row[j].abs()?.mul(TWO)?)?;
        }
        let norm = row
            .iter()
            .try_fold(Rat::ZERO, |s, q| s.add(q.abs()?))?
            .mul(TWO)?;
        for j in (1..=r.min(i + 1)).rev() {
            sums[j] = sums[j].add(sums[j - 1].mul(norm)?)?;
        }
    }
    Ok(Measure::UpperBound {
        projected: product(&widths)?,
        euclidean: sums[r],
    })
}

fn exact(g: &[Vec<Rat>], axes: &[usize], b: &mut Budget) -> Checked<Measure> {
    let r = axes.len();
    if r == 0 {
        return Ok(Measure::Exact {
            projected: Rat::ONE,
            euclidean_squared: Rat::ONE,
        });
    }
    b.reserve(r, r + 2)?;
    let mut minor = vec![vec![Rat::ZERO; r]; r];
    let mut choice: Vec<_> = (0..r).collect();
    let mut jacobian_sq = None;
    let mut sum = Rat::ZERO;
    loop {
        b.spend(r * r)?;
        for (out, &i) in minor.iter_mut().zip(&choice) {
            for (a, &j) in out.iter_mut().zip(axes) {
                *a = g[i][j];
            }
        }
        let d = lin::determinant_in_place(&mut minor, b)?.abs()?;
        sum = sum.add(d)?;
        if d.n != 0 && jacobian_sq.is_none() {
            // For any spanning r rows B, the Jacobian of the inverse chart
            // is sqrt(det(B B^T)) / |det(B_axes)|. It is constant on the span.
            if g[0].len() == r {
                jacobian_sq = Some(Rat::ONE);
            } else {
                for (row, &i) in minor.iter_mut().zip(&choice) {
                    for (q, &j) in row.iter_mut().zip(&choice) {
                        *q = lin::dot(&g[i], &g[j], b)?;
                    }
                }
                let gram = lin::determinant_in_place(&mut minor, b)?;
                jacobian_sq = Some(gram.div(d)?.div(d)?);
            }
        }
        let Some(j) = (0..r).rev().find(|&j| choice[j] < g.len() - r + j) else {
            break;
        };
        choice[j] += 1;
        for k in j + 1..r {
            choice[k] = choice[k - 1] + 1;
        }
    }
    let projected = sum.mul(TWO.pow(r as i32)?)?;
    let jacobian_sq = jacobian_sq.ok_or(Stop::Invalid)?;
    Ok(Measure::Exact {
        projected,
        euclidean_squared: projected.mul(jacobian_sq)?.mul(projected)?,
    })
}

pub fn volume_with(g: &[Vec<Rat>], b: &mut Budget) -> Checked<Volume> {
    let axes = lin::pivot_columns(g, g.first().map_or(0, Vec::len), b)?;
    let dim = axes.len();
    let measure = if within_cap(g.len(), dim) {
        exact(g, &axes, b)?
    } else {
        upper(g, &axes, b)?
    };
    Ok(Volume { dim, axes, measure })
}

pub fn volume(g: &[Vec<Rat>]) -> Checked<Volume> {
    volume_with(g, &mut Budget::new(150_000_000, 2_000_000))
}

#[cfg(test)]
mod tests {
    use super::*;
    const I: fn(i128) -> Rat = Rat::integer;

    #[test]
    fn t6_rank_relative_coplanar_and_oblique_segments() -> Checked<()> {
        let g = [[1, 0, 0], [0, 1, 0], [1, 1, 0]].map(|row| row.map(I).to_vec());
        let v = volume(&g)?;
        assert_eq!(v.dim, 2);
        assert_eq!(v.axes, [0, 1]);
        assert_eq!(
            v.measure,
            Measure::Exact {
                projected: I(12),
                euclidean_squared: I(144)
            }
        );
        let v = volume(&[vec![I(0), I(1), I(1)]])?;
        assert_eq!(v.dim, 1);
        assert_eq!(
            v.measure,
            Measure::Exact {
                projected: I(2),
                euclidean_squared: I(8)
            }
        );
        assert_eq!(volume(&[vec![I(0); 5]])?.dim, 0);
        Ok(())
    }
    #[test]
    fn t7_both_caps_precede_minor_enumeration() -> Checked<()> {
        let generators = |n, r| {
            (0..n)
                .map(|i: usize| (0..r).map(|j| I(i128::from(i % r == j))).collect())
                .collect::<Vec<_>>()
        };
        let v = volume(&generators(5, 5))?;
        assert_eq!(
            v.measure,
            Measure::UpperBound {
                projected: I(32),
                euclidean: I(32)
            }
        );
        assert!(within_cap(71, 4));
        assert!(!within_cap(72, 4));
        let v = volume_with(&generators(72, 4), &mut Budget::new(20_000, 2000))?;
        let Measure::UpperBound {
            projected,
            euclidean,
        } = v.measure
        else {
            panic!()
        };
        assert_eq!(projected, I(36_i128.pow(4)));
        assert!(euclidean.cmp_checked(projected)?.is_ge());
        Ok(())
    }
    #[test]
    fn t8_fractional_rank_and_duplicate_dimensions() -> Checked<()> {
        let d = [
            vec![I(1); 3],
            vec![I(1), I(1), Rat::new((1 << 53) + 1, 1 << 53)?],
        ];
        let basis = crate::kernel::zonotope_pi::pi_basis_rational(&d)?;
        assert_eq!(basis.len(), 1);
        assert_eq!(basis[0].powers, [1, -1, 0]);
        let d = [[0, 0, 1, 1], [1, 1, 0, -2], [0, 0, 0, 0]].map(|r| r.map(I).to_vec());
        assert_eq!(crate::kernel::zonotope_pi::pi_basis_rational(&d)?.len(), 2);
        Ok(())
    }
    #[test]
    fn exact_minor_sign_permutation_overflow_and_shape() -> Checked<()> {
        let g = [[0, 1], [2, 0], [1, -1]].map(|r| r.map(I).to_vec());
        let v = volume(&g)?;
        assert_eq!(
            v.measure,
            Measure::Exact {
                projected: I(20),
                euclidean_squared: I(400)
            }
        );
        assert_eq!(volume(&[vec![I(i128::MAX)]]), Err(Stop::Overflow));
        assert_eq!(volume(&[vec![I(1)], vec![]]), Err(Stop::Invalid));
        Ok(())
    }
}

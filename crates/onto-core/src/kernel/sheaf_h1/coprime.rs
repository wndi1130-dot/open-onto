//! Positive monomial identities in a pairwise coprime integer basis.
//! No roots are taken. In log coordinates solvability over the positive
//! reals is equivalent to annihilating every rational left dependency.
use crate::kernel::{
    Checked, Rat, Stop,
    lin::{self, Budget, RequestMeter, scratch_bytes},
    rat::{gcd, require},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoprimeBase {
    pub generators: Vec<i128>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonomialRow {
    pub exponents: Vec<i32>,
    pub rhs: Rat,
    pub origin: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonomialCancellationCertificate {
    pub coprime_base: CoprimeBase,
    pub rhs_exponents: Vec<Vec<i32>>,
    pub row_multipliers: Vec<i128>,
    pub non_zero_base_idx: usize,
    pub net_exponent: i128,
    /// Sorted distinct origins of rows with nonzero multipliers.
    pub origins: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MonomialOutcome {
    Consistent,
    Contradiction(MonomialCancellationCertificate),
}

fn positive(value: Rat) -> Checked<()> {
    value.validate()?;
    require(value.n > 0)
}

fn common(a: i128, b: i128) -> i128 {
    gcd(a as u128, b as u128) as i128
}

impl CoprimeBase {
    pub fn from_rhs(values: &[Rat], meter: &mut RequestMeter) -> Checked<Self> {
        Self::refine(values.iter().copied(), meter)
    }

    fn refine(
        values: impl Iterator<Item = Rat> + Clone,
        meter: &mut RequestMeter,
    ) -> Checked<Self> {
        // A split (a, b) -> (g, a/g, b/g) strictly decreases the product
        // of entries. Its bit length bounds the number of live factors.
        let mut capacity = 0usize;
        for value in values.clone() {
            meter.charge_search(1)?;
            positive(value)?;
            for x in [value.n, value.d] {
                capacity = capacity
                    .checked_add(x.ilog2() as usize)
                    .ok_or(Stop::Limit)?;
            }
        }
        meter.with_scratch(scratch_bytes::<i128>(capacity)?, |m| {
            let mut factors = Vec::with_capacity(capacity);
            for v in values {
                factors.extend([v.n, v.d].into_iter().filter(|&x| x > 1));
            }
            'refine: loop {
                for i in 0..factors.len() {
                    for j in i + 1..factors.len() {
                        m.charge_search(1)?;
                        let g = common(factors[i], factors[j]);
                        if g > 1 {
                            let b = factors.swap_remove(j);
                            let a = factors.swap_remove(i);
                            factors.push(g);
                            for x in [a / g, b / g] {
                                if x > 1 {
                                    factors.push(x);
                                }
                            }
                            continue 'refine;
                        }
                    }
                }
                break;
            }
            factors.sort_unstable();
            Ok(Self {
                generators: factors.into_boxed_slice().into_vec(),
            })
        })
    }

    /// Divide the numerator and denominator separately. Neither intermediate
    /// ever exceeds the corresponding component of the input.
    pub fn decompose(&self, value: Rat, meter: &mut RequestMeter) -> Checked<Vec<i32>> {
        positive(value)?;
        meter.charge_search(1 + self.generators.len() as u64)?;
        let (mut num, mut den) = (value.n, value.d);
        let mut powers = Vec::with_capacity(self.generators.len());
        for &g in &self.generators {
            require(g > 1)?;
            let mut e = 0;
            while num % g == 0 {
                meter.charge_search(1)?;
                num /= g;
                e += 1;
            }
            while den % g == 0 {
                meter.charge_search(1)?;
                den /= g;
                e -= 1;
            }
            powers.push(e);
        }
        require(num == 1 && den == 1)?;
        Ok(powers)
    }
}

fn linear_sum(terms: impl Iterator<Item = (i128, i32)>) -> Checked<i128> {
    terms
        .map(|(z, e)| z.checked_mul(i128::from(e)).ok_or(Stop::Overflow))
        .try_fold(0_i128, |sum, term| {
            sum.checked_add(term?).ok_or(Stop::Overflow)
        })
}

fn integer_vector(v: &[Rat]) -> Checked<Vec<i128>> {
    let mut lcm = 1_i128;
    for x in v {
        lcm = (lcm / common(lcm, x.d))
            .checked_mul(x.d)
            .ok_or(Stop::Overflow)?;
    }
    v.iter()
        .map(|x| x.n.checked_mul(lcm / x.d).ok_or(Stop::Overflow))
        .collect()
}

fn support(rows: &[MonomialRow], z: &[i128]) -> Vec<u32> {
    let mut origins = Vec::with_capacity(rows.len());
    for (row, &multiplier) in rows.iter().zip(z) {
        if multiplier != 0 {
            origins.push(row.origin);
        }
    }
    origins.sort_unstable();
    origins.dedup();
    origins
}

fn dependency(
    n: usize,
    rows: &[MonomialRow],
    powers: &[Vec<i32>],
    b: &mut Budget,
) -> Checked<Option<(Vec<i128>, usize, i128)>> {
    let k = rows.len();
    b.reserve(n, k.checked_add(1).ok_or(Stop::Limit)?)?;
    b.reserve(k, 1)?;
    let transpose: Vec<_> = (0..n)
        .map(|i| {
            rows.iter()
                .map(|r| Rat::integer(i128::from(r.exponents[i])))
                .collect()
        })
        .collect();
    for v in lin::nullspace(&transpose, k, b)? {
        b.spend(k.saturating_mul(2))?;
        let z = integer_vector(&v)?;
        for j in 0..powers[0].len() {
            b.spend(k)?;
            let net = linear_sum(z.iter().zip(powers).map(|(&a, e)| (a, e[j])))?;
            if net != 0 {
                return Ok(Some((z, j, net)));
            }
        }
    }
    Ok(None)
}

pub fn check_monomial_cancellation(
    n_vars: usize,
    rows: &[MonomialRow],
    meter: &mut RequestMeter,
) -> Checked<MonomialOutcome> {
    meter.charge_search(1 + rows.len() as u64)?;
    require(rows.iter().all(|r| r.exponents.len() == n_vars))?;
    let base = CoprimeBase::refine(rows.iter().map(|r| r.rhs), meter)?;
    let width = base.generators.len();
    if width == 0 {
        return Ok(MonomialOutcome::Consistent);
    }
    let cells = width.checked_mul(rows.len()).ok_or(Stop::Limit)?;
    let bytes = scratch_bytes::<i32>(cells)?
        .checked_add(scratch_bytes::<Vec<i32>>(rows.len())?)
        .and_then(|x| x.checked_add(size_of_val(base.generators.as_slice())))
        .ok_or(Stop::Limit)?;
    let outcome = meter.with_scratch(bytes, |m| {
        let powers = rows
            .iter()
            .map(|r| base.decompose(r.rhs, m))
            .collect::<Checked<Vec<_>>>()?;
        let Some((z, j, net)) = m.with_budget(false, |b| dependency(n_vars, rows, &powers, b))?
        else {
            return Ok(MonomialOutcome::Consistent);
        };
        Ok(MonomialOutcome::Contradiction(
            MonomialCancellationCertificate {
                coprime_base: base,
                rhs_exponents: powers,
                origins: support(rows, &z),
                row_multipliers: z,
                non_zero_base_idx: j,
                net_exponent: net,
            },
        ))
    })?;
    if let MonomialOutcome::Contradiction(c) = &outcome {
        verify_monomial_cancellation(n_vars, rows, c, meter)?;
    }
    Ok(outcome)
}

/// Replay the supplied powers by exact division, independently of refinement
/// and nullspace construction. A forged enormous exponent fails at the first
/// non-divisible factor, even when it is i32::MIN.
pub fn verify_monomial_cancellation(
    n_vars: usize,
    rows: &[MonomialRow],
    cert: &MonomialCancellationCertificate,
    meter: &mut RequestMeter,
) -> Checked<()> {
    let g = &cert.coprime_base.generators;
    let powers = &cert.rhs_exponents;
    let z = &cert.row_multipliers;
    let j = cert.non_zero_base_idx;
    require(
        !rows.is_empty()
            && z.len() == rows.len()
            && powers.len() == rows.len()
            && j < g.len()
            && cert.net_exponent != 0
            && cert.origins.len() <= rows.len(),
    )?;
    let work = n_vars
        .checked_add(g.len())
        .and_then(|n| n.checked_add(3))
        .and_then(|n| n.checked_mul(rows.len()))
        .ok_or(Stop::Limit)?;
    meter.charge_replay(work as u64)?;
    for (i, &a) in g.iter().enumerate() {
        require(a > 1)?;
        meter.charge_replay(i as u64)?;
        for &b in &g[..i] {
            require(common(a, b) == 1)?;
        }
    }
    for (r, e) in rows.iter().zip(powers) {
        positive(r.rhs)?;
        require(r.exponents.len() == n_vars && e.len() == g.len())?;
        let (mut num, mut den) = (r.rhs.n, r.rhs.d);
        for (&factor, &power) in g.iter().zip(e) {
            let x = if power < 0 { &mut den } else { &mut num };
            for _ in 0..power.unsigned_abs() {
                meter.charge_replay(1)?;
                require(*x % factor == 0)?;
                *x /= factor;
            }
        }
        require(num == 1 && den == 1)?;
    }
    for p in 0..g.len() {
        require(powers.iter().any(|row| row[p] != 0))?;
    }
    for i in 0..n_vars {
        require(linear_sum(z.iter().zip(rows).map(|(&a, r)| (a, r.exponents[i])))? == 0)?;
    }
    let net = linear_sum(z.iter().zip(powers).map(|(&a, e)| (a, e[j])))?;
    require(net == cert.net_exponent)?;
    meter.with_scratch(scratch_bytes::<u32>(rows.len())?, |_| {
        require(support(rows, z) == cert.origins)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmGmCertificate {
    pub sum: Rat,
    pub product: Rat,
    pub four_product: Rat,
    pub sum_squared: Rat,
}

/// For real x,y, (x-y)^2 = s^2 - 4p cannot be negative. Inputs must be
/// exact equalities. Interval endpoints are not point observations.
pub fn check_amgm_contradiction(sum: Rat, product: Rat) -> Checked<Option<AmGmCertificate>> {
    sum.validate()?;
    product.validate()?;
    if product.n <= 0 {
        return Ok(None);
    }
    let four_product = Rat::integer(4).mul(product)?;
    let sum_squared = sum.mul(sum)?;
    if !four_product.cmp_checked(sum_squared)?.is_gt() {
        return Ok(None);
    }
    let cert = AmGmCertificate {
        sum,
        product,
        four_product,
        sum_squared,
    };
    verify_amgm(sum, product, &cert)?;
    Ok(Some(cert))
}

pub fn verify_amgm(sum: Rat, product: Rat, c: &AmGmCertificate) -> Checked<()> {
    require(c.sum == sum && c.product == product)?;
    require(c.sum_squared == sum.mul(sum)? && c.four_product == product.mul(Rat::integer(4))?)?;
    require(c.sum_squared.cmp_checked(c.four_product)?.is_lt())
}

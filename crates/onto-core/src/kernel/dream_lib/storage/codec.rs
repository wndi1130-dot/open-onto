//! Stable little-endian, length-delimited journal. Raw observations remain
//! outside the journal. Bind each referenced source to its byte-level digest.
use super::super::*;
use super::{MAX_BYTES, digest::sha256};

const HEADER: &[u8; 8] = b"ONTOLIB2";
fn count(out: &mut Vec<u8>, n: usize) -> Checked<()> {
    out.extend(u32::try_from(n).map_err(|_| Stop::Limit)?.to_le_bytes());
    Ok(())
}
fn rat(out: &mut Vec<u8>, q: Rat) -> Checked<()> {
    q.validate()?;
    out.extend(q.n.to_le_bytes());
    out.extend(q.d.to_le_bytes());
    Ok(())
}
fn examples(out: &mut Vec<u8>, rows: &[Vec<Id>]) -> Checked<()> {
    count(out, rows.len())?;
    for row in rows {
        count(out, row.len())?;
        for id in row {
            out.extend(id.to_le_bytes());
        }
    }
    Ok(())
}
fn source_digest(used: &Used) -> Checked<[u8; 32]> {
    let mut out = Vec::new();
    for (&id, s) in &used.roots {
        let v = s.binding.version;
        let f = &s.fact;
        for j in [
            id,
            v.origin,
            v.revision,
            f.definition,
            f.dimension,
            f.entity,
            f.reality,
            f.guard,
        ] {
            out.extend(j.to_le_bytes());
        }
        out.extend(f.orientation.to_le_bytes());
        out.extend(f.period[0].to_le_bytes());
        out.extend(f.period[1].to_le_bytes());
        rat(&mut out, f.value)?;
        rat(&mut out, s.weight)?;
        count(&mut out, s.binding.span.start)?;
        count(&mut out, s.binding.span.end)?;
        out.extend(sha256(s.bytes.as_bytes())?);
    }
    sha256(&out)
}

pub(super) fn encode(lib: &Library) -> Checked<Vec<u8>> {
    let mut out = HEADER.to_vec();
    count(&mut out, lib.generations.len())?;
    for g in &lib.generations {
        let pin = g.permit.base;
        out.extend(pin.epoch.to_le_bytes());
        out.extend(pin.snapshot);
        out.extend(pin.definitions);
        out.extend(pin.policy.to_le_bytes());
        out.extend(g.permit.request.to_le_bytes());
        out.extend(g.permit.allowance.to_le_bytes());
        for r in g.roles {
            out.extend(r.to_le_bytes());
        }
        let p = &g.record.verified.proposed.proposal;
        count(&mut out, p.law.terms.len())?;
        for &(id, q) in &p.law.terms {
            out.extend(id.to_le_bytes());
            rat(&mut out, q)?;
        }
        rat(&mut out, p.law.rhs)?;
        examples(&mut out, &p.training)?;
        let c = &g.record.challenge;
        examples(&mut out, &c.holdouts)?;
        count(&mut out, c.planted.len())?;
        for mutant in &c.planted {
            match mutant {
                Mutation::Shift {
                    holdout,
                    slot,
                    delta,
                } => {
                    out.push(0);
                    count(&mut out, *holdout)?;
                    count(&mut out, *slot)?;
                    rat(&mut out, *delta)?;
                }
                Mutation::Substitute { coefficients, rhs } => {
                    out.push(1);
                    count(&mut out, coefficients.len())?;
                    for &q in coefficients {
                        rat(&mut out, q)?;
                    }
                    rat(&mut out, *rhs)?;
                }
            }
        }
        out.extend(source_digest(&g.record.verified.used)?);
        out.extend(g.receipt.debit.to_le_bytes());
        if out.len() > MAX_BYTES - 32 {
            return Err(Stop::Limit);
        }
    }
    out.extend(sha256(&out)?);
    Ok(out)
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Checked<[u8; N]> {
        let (v, rest) = self.0.split_first_chunk::<N>().ok_or(Stop::Invalid)?;
        self.0 = rest;
        Ok(*v)
    }
    fn id(&mut self) -> Checked<Id> {
        Ok(Id::from_le_bytes(self.take()?))
    }
    fn word(&mut self) -> Checked<u64> {
        Ok(u64::from_le_bytes(self.take()?))
    }
    fn len(&mut self, cap: usize) -> Checked<usize> {
        let n = self.id()? as usize;
        if n > cap {
            return Err(Stop::Limit);
        }
        Ok(n)
    }
    fn rat(&mut self) -> Checked<Rat> {
        let q = Rat {
            n: i128::from_le_bytes(self.take()?),
            d: i128::from_le_bytes(self.take()?),
        };
        q.validate()?;
        Ok(q)
    }
    fn examples(&mut self) -> Checked<Vec<Vec<Id>>> {
        (0..self.len(128)?)
            .map(|_| (0..self.len(32)?).map(|_| self.id()).collect())
            .collect()
    }
    fn mutation(&mut self) -> Checked<Mutation> {
        match self.take::<1>()?[0] {
            0 => Ok(Mutation::Shift {
                holdout: self.len(127)?,
                slot: self.len(31)?,
                delta: self.rat()?,
            }),
            1 => Ok(Mutation::Substitute {
                coefficients: (0..self.len(32)?)
                    .map(|_| self.rat())
                    .collect::<Checked<_>>()?,
                rhs: self.rat()?,
            }),
            _ => Err(Stop::Invalid),
        }
    }
}

pub(super) fn decode(bytes: &[u8], history: &History) -> Checked<Library> {
    require(bytes.len() >= 44 && bytes.len() <= MAX_BYTES)?;
    let (payload, check) = bytes.split_at(bytes.len() - 32);
    require(sha256(payload)? == check)?;
    let mut src = Reader(payload);
    require(src.take::<8>()? == *HEADER)?;
    let mut lib = Library::default();
    for i in 0..src.len(256)? {
        let pin = Pin {
            epoch: src.id()?,
            snapshot: src.take()?,
            definitions: src.take()?,
            policy: src.id()?,
        };
        let permit = WritePermit::new(true, pin, i as u64, src.word()?, src.word()?)?;
        let roles = [src.id()?, src.id()?, src.id()?, src.id()?];
        let terms = (0..src.len(32)?)
            .map(|_| Ok((src.id()?, src.rat()?)))
            .collect::<Checked<_>>()?;
        let law = Law {
            pin,
            terms,
            rhs: src.rat()?,
        };
        let proposal = Proposal {
            law,
            training: src.examples()?,
        };
        let challenge = Challenge {
            holdouts: src.examples()?,
            planted: (0..src.len(256)?)
                .map(|_| src.mutation())
                .collect::<Checked<_>>()?,
        };
        let expected = src.take::<32>()?;
        let debit = src.word()?;
        let receipt = lib.commit(
            permit,
            pin,
            history,
            Submission {
                roles,
                proposal,
                challenge,
            },
        )?;
        require(receipt.debit == debit && lib.head() == i as u64 + 1)?;
        let current = source_digest(&lib.generations[i].record.verified.used)?;
        if current != expected {
            return Err(Stop::Stale);
        }
    }
    require(src.0.is_empty())?;
    Ok(lib)
}

#[test]
fn t12_bit_exact_rat_codec_rejects_noncanonical_encodings() -> Checked<()> {
    for q in [
        Rat::integer(i128::MIN),
        Rat::new(i128::MAX - 1, i128::MAX)?,
        Rat::ZERO,
        Rat::new(-1, 77)?,
    ] {
        let mut bytes = vec![];
        rat(&mut bytes, q)?;
        assert_eq!(bytes.len(), 32);
        let x = Reader(&bytes).rat()?;
        assert_eq!(
            (x.n.to_le_bytes(), x.d.to_le_bytes()),
            (q.n.to_le_bytes(), q.d.to_le_bytes())
        );
        assert!(Reader(&bytes[..31]).rat().is_err());
    }
    assert!(Reader(&[0; 32]).rat().is_err());
    Ok(())
}

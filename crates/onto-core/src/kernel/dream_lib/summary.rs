//! Exact first-moment summaries. They are never installed as observations.
use super::Id;
use crate::kernel::{Checked, Rat, Stop, lin::Budget, rat::require};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atom {
    pub id: Id,
    pub weight: Rat,
    pub value: Vec<Rat>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub sources: Vec<Id>,
    pub mass: Rat,
    pub mean: Vec<Rat>,
    pub radius: Rat,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub blocks: Vec<Block>,
    pub error_bound: Rat,
}

/// The cover consists of input indices, including singleton retained blocks.
pub fn consolidate(
    atoms: &[Atom],
    cover: &[Vec<usize>],
    lipschitz: Rat,
    b: &mut Budget,
) -> Checked<Summary> {
    lipschitz.validate()?;
    require(lipschitz.n >= 0 && !atoms.is_empty() && !cover.is_empty())?;
    let n = atoms[0].value.len();
    require(n != 0)?;
    if n > 32 || atoms.len() > 4096 || cover.len() > atoms.len() {
        return Err(Stop::Limit);
    }
    b.reserve(atoms.len(), 4)?;
    b.reserve(cover.len(), n)?;
    let mut ids = BTreeSet::new();
    for x in atoms {
        x.weight.validate()?;
        require(x.weight.n > 0 && x.value.len() == n && ids.insert(x.id))?;
    }
    let mut used = vec![false; atoms.len()];
    let mut blocks = Vec::new();
    let mut error = Rat::ZERO;
    for block in cover {
        require(!block.is_empty() && block.len() <= atoms.len())?;
        b.spend((n * 10 + 5) * block.len())?;
        let mut mean = vec![Rat::ZERO; n];
        let mut mass = Rat::ZERO;
        let mut sources = Vec::with_capacity(block.len());
        for &i in block {
            let x = atoms.get(i).ok_or(Stop::Invalid)?;
            require(!used[i])?;
            used[i] = true;
            sources.push(x.id);
            mass = mass.add(x.weight)?;
            for (s, v) in mean.iter_mut().zip(&x.value) {
                *s = s.add(x.weight.mul(*v)?)?;
            }
        }
        for s in &mut mean {
            *s = s.div(mass)?;
        }
        let mut radius = Rat::ZERO;
        for &i in block {
            for (&v, &m) in atoms[i].value.iter().zip(&mean) {
                radius = radius.max(v.sub(m)?.abs()?)?;
            }
        }
        error = error.add(mass.mul(radius)?)?;
        blocks.push(Block {
            sources,
            mass,
            mean,
            radius,
        });
    }
    require(used.iter().all(|x| *x))?;
    Ok(Summary {
        blocks,
        error_bound: lipschitz.mul(error)?,
    })
}

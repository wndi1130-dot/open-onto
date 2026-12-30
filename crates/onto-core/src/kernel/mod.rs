//! Checked synchronous proof kernels. I/O is confined to the optional
//! golden store and the separate local benchmark runner.
pub mod bridge;
pub mod dm_decomp;
pub mod dream_lib;
pub mod evalue_align;
pub mod farkas_repair;
mod graph_alg;
pub mod kr_en_struct;
pub mod lin;
pub mod origin_mus;
pub mod rat;
pub mod sheaf_h1;
pub mod tropical;
pub mod zonotope_pi;

pub use rat::{BoxQ, Checked, Rat, Stop};

/// A refusal is never evidence for either side of a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer<W, C> {
    Proved(W),
    Refuted(C),
    Unknown(Stop),
}

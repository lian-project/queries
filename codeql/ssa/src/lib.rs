//! CodeQL's C/C++ dataflow SSA core (`Ssa::Make<Location, IRCfg, SsaInput>` of
//! `cpp/ql/lib/semmle/code/cpp/ir/dataflow/internal/SsaImpl.qll`, shared `codeql/ssa` `Ssa.qll`,
//! CLI 2.25.5) as one SRDatalog `datalog!` program ([`ssa_engine!`], `program.rs`): liveness,
//! the SSA definition key sets (write definitions, the iterated-dominance-frontier phi SCC,
//! phi reads), def-reaches-rank / end-of-block / read, the adjacent-reference relations, and the
//! `DataFlowIntegration` value-step relation (`localFlowStep` and the `TNode` key sets).
//!
//! Inputs are exported from CodeQL (`GpuExport/ssa/qN.ql`, SsaPort) and encoded by
//! `codeql-ssa-encode` into u32 codes: entity / newtype ids (CSV columns `ID of …`) through one
//! dense dictionary, integer columns (block indices, ranks, reference kinds) as raw two's-complement
//! u32 (index −1 = `u32::MAX`) so `let` arithmetic on ranks is the integer arithmetic, booleans as
//! the two codes after the ids. Each relation is a file `<name>.u32` (row-major little-endian u32)
//! listed in `relations.tsv` (`name arity rows`). CodeQL's own values of every ported predicate
//! (`out_*`) are encoded with the same dictionary, so exactness is a set comparison of code rows
//! ([`codeql_io::compare`]).
#![recursion_limit = "4096"]
#![allow(non_snake_case)]

mod program;

use codeql_io::{Manifest, Result};
use std::path::Path;

/// Codes of the booleans and the integer constants the rules use. Reference kinds follow the
/// export (`RefKind.gpuCode()`): read 0, write (false) 1, write (true) 2, def 3.
#[derive(Clone, Copy, Debug)]
pub struct Consts {
    pub t: u32,
    pub f: u32,
    /// `Read()`.
    pub rd: u32,
    /// `Write(false)`.
    pub wf: u32,
    /// `Write(true)`.
    pub wt: u32,
    /// `Def()`.
    pub df: u32,
    /// Rank 1.
    pub one: u32,
    /// Block index −1 (phi nodes and phi reads).
    pub m1: u32,
}

macro_rules! facts {
    ($($name:ident: $arity:literal ($($c:tt),+)),+ $(,)?) => {
        /// The encoded input frontier.
        #[derive(Clone, Debug)]
        pub struct Facts {
            pub k: Consts,
            $(pub $name: Vec<($(facts!(@u32 $c),)+)>,)+
        }

        impl Facts {
            /// Load every input relation of an encoded export directory.
            pub fn load(dir: &Path) -> Result<Self> {
                let manifest = Manifest::read(dir)?;
                let consts = std::fs::read_to_string(dir.join("consts.tsv"))?;
                let mut t = None;
                let mut f = None;
                for line in consts.lines() {
                    match line.split_once('\t') {
                        Some(("true", v)) => t = Some(v.parse()?),
                        Some(("false", v)) => f = Some(v.parse()?),
                        _ => {}
                    }
                }
                Ok(Self {
                    k: Consts {
                        t: t.ok_or("consts.tsv: no true")?,
                        f: f.ok_or("consts.tsv: no false")?,
                        rd: 0,
                        wf: 1,
                        wt: 2,
                        df: 3,
                        one: 1,
                        m1: u32::MAX,
                    },
                    $($name: manifest.rows::<$arity>(dir, stringify!($name))?
                        .into_iter().map(|r| ($(r[$c],)+)).collect(),)+
                })
            }

            /// (relation, rows) of every input.
            pub fn sizes(&self) -> Vec<(&'static str, usize)> {
                vec![$((stringify!($name), self.$name.len()),)+]
            }
        }
    };
    (@u32 $c:tt) => { u32 };
}

facts! {
    sh_varRead: 4 (0, 1, 2, 3),
    sh_varWrite: 4 (0, 1, 2, 3),
    sh_succ: 2 (0, 1),
    sh_idom: 2 (0, 1),
    sh_df: 2 (0, 1),
    in_lvRank: 5 (0, 1, 2, 3, 4),
    in_sdRank: 5 (0, 1, 2, 3, 4),
    in_adRank: 5 (0, 1, 2, 3, 4),
    in_writeId: 4 (0, 1, 2, 3),
    in_phiId: 3 (0, 1, 2),
    in_phiReadId: 3 (0, 1, 2),
    sh_instr: 3 (0, 1, 2),
    sh_guardEdge: 2 (0, 1),
    sh_domEdge: 2 (0, 1),
    in_exprNodeId: 3 (0, 1, 2),
    in_defNodeId: 2 (0, 1),
    in_inputNodeId: 3 (0, 1, 2),
}

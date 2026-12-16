//! CodeQL data-flow Stage 1 for all configurations of a suite, batched with a configuration
//! column, as one SRDatalog `datalog!` program ([`stage1_engine!`], `program.rs`): the outer
//! `ImplStage1` predicates, the inner `Stage1` module, `Stage1NoState` and `Stage1WithState`.
//!
//! Inputs are the configurations' FullStateConfigSig predicates and the language's data-flow
//! predicates, exported from CodeQL (`Stage1ScaleExport.ql`, GpuScale) and encoded by
//! `codeql-stage1-encode` into u32 codes: one dense dictionary over every exported value (entity /
//! newtype ids, configuration, flow-state and model strings, booleans). Each relation is a file
//! `<name>.u32` (row-major little-endian u32) listed in `relations.tsv` (`name arity rows`).
//! CodeQL's own Stage 1 outputs (`out_*`) are encoded with the same dictionary, so exactness is a
//! set comparison of code rows ([`codeql_io::compare`]).
#![recursion_limit = "4096"]
#![allow(non_snake_case)]

mod program;

use codeql_io::{Manifest, Result};
use std::path::Path;

/// Codes of the two boolean values.
#[derive(Clone, Copy, Debug)]
pub struct Consts {
    pub t: u32,
    pub f: u32,
}

macro_rules! facts {
    ($($name:ident: $arity:literal ($($c:tt),+)),+ $(,)?) => {
        /// The encoded input frontier.
        #[derive(Clone, Debug)]
        pub struct Facts {
            pub k: Consts,
            $(pub $name: Vec<($(facts!(@u32 $c),)+)>,)+
            /// Bit-prefix table of the ordered value domains ([`order_prefixes`]), built at load.
            pub ord_pfx: Vec<(u32, u32, u32, u32)>,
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
                let mut facts = Self {
                    k: Consts { t: t.ok_or("consts.tsv: no true")?, f: f.ok_or("consts.tsv: no false")? },
                    $($name: manifest.rows::<$arity>(dir, stringify!($name))?
                        .into_iter().map(|r| ($(r[$c],)+)).collect(),)+
                    ord_pfx: Vec::new(),
                };
                facts.ord_pfx = order_prefixes(&facts);
                Ok(facts)
            }

            /// (relation, rows) of every input.
            pub fn sizes(&self) -> Vec<(&'static str, usize)> {
                vec![$((stringify!($name), self.$name.len()),)+ ("ord_pfx", self.ord_pfx.len())]
            }
        }
    };
    (@u32 $c:tt) => { u32 };
}

facts! {
    in_cfg: 1 (0),
    in_ws: 1 (0),
    in_cfSource: 3 (0, 1, 2),
    in_cfSink2: 3 (0, 1, 2),
    in_cfSink1: 2 (0, 1),
    in_cfBarrier1: 2 (0, 1),
    in_cfBarrier2: 3 (0, 1, 2),
    in_cfBarrierIn1: 2 (0, 1),
    in_cfBarrierIn2: 3 (0, 1, 2),
    in_cfBarrierOut1: 2 (0, 1),
    in_cfBarrierOut2: 3 (0, 1, 2),
    in_cfAddStep: 4 (0, 1, 2, 3),
    in_cfAddStepS: 6 (0, 1, 2, 3, 4, 5),
    in_cfImplicitRead: 3 (0, 1, 2),
    in_cfNoEqualSourceSinkCtx: 2 (0, 1),
    in_cfBranchLimit1: 2 (0, 1),
    in_hasSourceCallCtx: 2 (0, 1),
    in_hasSinkCallCtx: 2 (0, 1),
    in_useFieldFlow: 2 (0, 1),
    sh_viableParamArgEx: 3 (0, 1, 2),
    sh_reducedViable: 1 (0),
    sh_viableImplInCallContextExt: 3 (0, 1, 2),
    sh_paramEnclosing: 2 (0, 1),
    sh_disallowed: 2 (0, 1),
    sh_retPos: 2 (0, 1),
    sh_retKind: 2 (0, 1),
    sh_retEnclosing: 2 (0, 1),
    sh_viableReturnPosOutEx: 3 (0, 1, 2),
    sh_posKindSome: 2 (0, 1),
    sh_readContent: 2 (0, 1),
    sh_paramFlowThroughAllowed: 2 (0, 1),
    sh_nx: 1 (0),
    sh_nxNode: 2 (0, 1),
    sh_nxNodeOrIR: 2 (0, 1),
    sh_nxIR: 2 (0, 1),
    sh_lfsImpl: 3 (0, 1, 2),
    sh_readEx: 3 (0, 1, 2),
    sh_storeEx: 5 (0, 1, 2, 3, 4),
    sh_jumpStep: 2 (0, 1),
    sh_nodeEncl: 2 (0, 1),
    sh_nxEncl: 2 (0, 1),
    sh_nxType: 2 (0, 1),
    sh_expectsCs: 2 (0, 1),
    sh_lccRelevant: 2 (0, 1),
    sh_lccUnreachable: 2 (0, 1),
    sh_sndScope: 2 (0, 1),
    sh_paramRetScope: 2 (0, 1),
    sh_mayBenefit: 1 (0),
    sh_callEncl: 2 (0, 1),
    sh_isArg: 1 (0),
    sh_isParam: 1 (0),
    sh_isRet: 1 (0),
    sh_isOut: 1 (0),
    sh_isCasting: 1 (0),
    sh_posKind: 2 (0, 1),
    sh_ignoreBranchLimit: 1 (0),
}

/// `Pfx(v, i, p, b)` (Ablate C2) for every value `v` of the domains the branch, join and dispatch
/// fan-out counts order (enclosing callables of nodes and returns, return-edge scopes) and every bit
/// `i < W`, `W` the bit length of the largest such value: `p = v >> (i + 1)`, `b` = bit `i` of `v`
/// as the boolean code `k.t` / `k.f`. `c0 < c` iff at their highest differing bit `c0` has 0 and
/// `c` has 1, i.e. some `i` with equal `p`, `c0`'s `b = k.f` and `c`'s `b = k.t`.
fn order_prefixes(facts: &Facts) -> Vec<(u32, u32, u32, u32)> {
    let mut values: Vec<u32> = facts
        .sh_nxEncl
        .iter()
        .map(|r| r.1)
        .chain(facts.sh_retEnclosing.iter().map(|r| r.1))
        .chain(facts.sh_sndScope.iter().map(|r| r.1))
        .chain(facts.sh_paramRetScope.iter().map(|r| r.1))
        .collect();
    values.sort_unstable();
    values.dedup();
    let bits = values
        .last()
        .map_or(1, |&v| (32 - v.leading_zeros()).max(1));
    let (t, f) = (facts.k.t, facts.k.f);
    values
        .iter()
        .flat_map(|&v| {
            (0..bits).map(move |i| {
                (
                    v,
                    i,
                    ((v as u64) >> (i + 1)) as u32,
                    if v >> i & 1 == 1 { t } else { f },
                )
            })
        })
        .collect()
}

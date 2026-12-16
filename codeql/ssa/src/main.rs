//! Pass `--dump DIR` after ENCODED_DIR to save the results instead of comparing.
//! `codeql-ssa ENCODED_DIR`: evaluate the C/C++ dataflow SSA core on the CPU (sequential default
//! pipeline) and compare every output with CodeQL's tuples.
//! `codeql-ssa compare DUMP_DIR ENCODED_DIR`: compare outputs written by
//! `codeql-ssa-gpu --dump DUMP_DIR` with CodeQL's tuples.
//! `codeql-ssa digest DIR REL...`: `digest<TAB>name<TAB>distinct rows<TAB>FNV digest` of the listed
//! relations of an encoded or dump directory (CodeQL's outputs reduced where they were encoded).
#![recursion_limit = "4096"]
#![allow(non_snake_case)]
use datalog_codeql_ssa as ssa;
use std::{path::PathBuf, time::Instant};

ssa::ssa_engine!(run_seq, pipeline {
    incremental = ::cq_datalog::passes::incremental(driver(delta_first););
});

fn main() -> codeql_io::Result<()> {
    let usage = "usage: codeql-ssa ENCODED_DIR [--dump DIR] | codeql-ssa compare DUMP_DIR ENCODED_DIR | codeql-ssa digest DIR REL...";
    let mut args = std::env::args_os().skip(1);
    let first = PathBuf::from(args.next().ok_or(usage)?);
    if first.as_os_str() == "compare" {
        let dump = PathBuf::from(args.next().ok_or(usage)?);
        let dir = PathBuf::from(args.next().ok_or(usage)?);
        let relations = codeql_io::load_dump(&dump)?;
        return codeql_io::print_comparisons(&codeql_io::compare(&relations, &dir)?);
    }
    if first.as_os_str() == "digest" {
        let dir = PathBuf::from(args.next().ok_or(usage)?);
        let manifest = codeql_io::Manifest::read(&dir)?;
        for rel in args {
            let rel = rel.into_string().map_err(|_| "relation name not UTF-8")?;
            let (arity, flat) = manifest.flat(&dir, &rel)?;
            let (rows, digest) = codeql_io::canonical(arity, &flat);
            println!("digest\t{rel}\t{}\t{digest:016x}", rows.len());
        }
        return Ok(());
    }
    let dir = first;
    let dump = match args.next() {
        None => None,
        Some(flag) if flag == "--dump" => Some(PathBuf::from(args.next().ok_or(usage)?)),
        _ => return Err(usage.into()),
    };
    if args.next().is_some() {
        return Err(usage.into());
    }
    let facts = ssa::Facts::load(&dir)?;
    for (name, rows) in facts.sizes() {
        println!("input\t{name}\t{rows}");
    }
    let start = Instant::now();
    let results = run_seq(facts);
    println!(
        "cpu_seq_evaluation_seconds\t{:.6}",
        start.elapsed().as_secs_f64()
    );
    if let Some(out) = dump {
        codeql_io::dump(&results.relations, &out)
    } else {
        codeql_io::print_comparisons(&codeql_io::compare(&results.relations, &dir)?)
    }
}

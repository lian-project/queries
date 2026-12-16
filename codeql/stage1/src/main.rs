//! Pass `--dump DIR` after ENCODED_DIR to save the results instead of comparing.
//! `codeql-stage1 ENCODED_DIR`: evaluate CodeQL data-flow Stage 1 (all configurations) on the
//! CPU (sequential default pipeline) and compare every output with CodeQL's tuples.
//! `codeql-stage1 compare DUMP_DIR ENCODED_DIR`: compare outputs written by
//! `codeql-stage1-gpu --dump DUMP_DIR` with CodeQL's tuples.
//! `codeql-stage1 digest DIR CONFIGS|- REL...`: `digest<TAB>name<TAB>distinct rows<TAB>FNV digest` of the
//! listed relations of an encoded or dump directory; with a CONFIGS file (configuration names, one
//! per line) rows of per-configuration relations (column 0 = configuration) are restricted to those
//! configurations first (`out_notExpectsContent` is configuration-independent). Lets CodeQL's
//! outputs be reduced to digests where they were encoded (CHPC) and compared with a local dump.
#![recursion_limit = "4096"]
#![allow(non_snake_case)]
use datalog_codeql_stage1 as s1;
use std::{path::PathBuf, time::Instant};

s1::stage1_engine!(run_seq, pipeline {
    incremental = ::cq_datalog::passes::incremental(driver(delta_first););
});

fn main() -> codeql_io::Result<()> {
    let usage = "usage: codeql-stage1 ENCODED_DIR [--dump DIR] | codeql-stage1 compare DUMP_DIR ENCODED_DIR | codeql-stage1 digest DIR CONFIGS|- REL...";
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
        let configs = args.next().ok_or(usage)?;
        let keep: Option<std::collections::HashSet<u32>> = if configs == "-" {
            None
        } else {
            let names: std::collections::HashSet<String> = std::fs::read_to_string(&configs)?
                .lines()
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect();
            let strings = std::fs::read_to_string(dir.join("strings.tsv"))?;
            Some(
                strings
                    .lines()
                    .filter_map(|l| l.split_once('\t'))
                    .filter(|(_, s)| names.contains(*s))
                    .map(|(c, _)| c.parse())
                    .collect::<Result<_, _>>()?,
            )
        };
        let manifest = codeql_io::Manifest::read(&dir)?;
        for rel in args {
            let rel = rel.into_string().map_err(|_| "relation name not UTF-8")?;
            let (arity, mut flat) = manifest.flat(&dir, &rel)?;
            if let Some(keep) = &keep {
                if rel != "out_notExpectsContent" {
                    flat = flat
                        .chunks_exact(arity)
                        .filter(|r| keep.contains(&r[0]))
                        .flatten()
                        .copied()
                        .collect();
                }
            }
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
    let facts = s1::Facts::load(&dir)?;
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

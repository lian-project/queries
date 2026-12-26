# CodeQL predicate programs

[Query Catalog](../catalog/README.md) · [SSA predicates](ssa/README.md) · [Stage 1 predicates](stage1/README.md) · [Control flow](../catalog/control-flow.md) · [Rank controls](../catalog/rank.md)

These are ports of selected **CodeQL 2.25.5 predicates**, not a QL interpreter or a complete CodeQL suite. Each Rust program is shared by its CPU and GPU drivers. The predicate indexes link each exported name to its first defining rule and column conversion.

| Program | Needs | Reference |
| --- | --- | --- |
| [C/C++ SSA](ssa/src/program.rs) | Variable reads and writes, CFG, immediate dominators, dominance frontiers, ranks and ID maps | 47 sets, including phi inputs and local flow; curl and FFmpeg |
| [Data-flow Stage 1](stage1/src/program.rs) | Per-configuration predicates and shared language predicates | 87 sets across all configurations; Vue Core, VS Code, Hugo and Kubernetes |
| [Blocks](closure/walk.dl) | C++ node graphs and seeds | Nine membership, reachability and edge sets |
| [Strict dominance](closure/seeded.dl) | Immediate parent or post-parent edges and a source window | Strict ancestor pairs, not immediate edges |

## CPU

From the repository root, use a prepared export directory (not a CodeQL database):

```sh
cargo build --locked --release --bins
target/release/codeql-ssa "$CURL_ENC"
target/release/codeql-stage1 "$VUE_ENC"
```

For decoded exports, put each result set in its own CSV with header (`codeql bqrs decode --format=csv --entities=id`). Use all `in_*`, `sh_*` and `out_*` files from the **same** export. The original QL extraction packs and database inputs for SSA and Stage 1 are external. See the [SSA schema](ssa/src/lib.rs) and [Stage 1 schema](stage1/src/lib.rs). The Stage 1 encoder optionally takes a final text file listing configuration names, one per line.

```sh
target/release/codeql-ssa-encode "$CURL_CSV" /tmp/curl-enc
target/release/codeql-stage1-encode "$VUE_CSV" /tmp/vue-enc
```

The encoders write `relations.tsv` (name, arity, rows), little-endian row-major `.u32` files, constants and a dictionary summary. SSA integers preserve their signed bit pattern. Stage 1 uses a common dictionary for all values. The [SQL rank reference](ssa/rank.sql) expects a `refs(bb, pos, var, kind)` table with signed positions. It describes the separate ranking benchmark, not a stage executed inside SSA. The presorted, export, producer and shuffled layouts change input order, not the answer.

## CUDA

Use the [SRDatalog CUDA prerequisites](https://github.com/lian-project/srdatalog/blob/3227b5495f74ce19c367070dd238c406c7bcf22e/backends/gpu/README.md), including the matching cargo-oxide backend. Build from `gpu/` so Cargo uses its separate toolchain and patches. Replace `sm_89` with the target architecture.

```sh
cd gpu
cargo oxide build --arch sm_89 -- --locked --release --bins
target/release/codeql-ssa-gpu "$CURL_ENC" --reps 1
target/release/codeql-stage1-gpu "$VUE_ENC" --dump /tmp/vue-dump
```

A recursive rule runs in rounds, and each GPU round has a fixed cost, however few rows it adds. The SSA build therefore takes up to eight steps of its long recursions in one round. The rules in [program.rs](ssa/src/program.rs) and the answers do not change. The `surface` setting of [its pipeline](ssa/gpu/src/lib.rs) names the relations.

SRDatalog chose that list from one profiled FFmpeg run. To [choose again](https://github.com/lian-project/srdatalog/blob/3227b5495f74ce19c367070dd238c406c7bcf22e/doc/pipeline.md#letting-a-run-choose) for another input, build without `surface` and give `cq-compile` the rules of `program.rs`, from `struct CodeqlSsa;` to the last one. In the new list, name each `eliminate` relation once, then each relation with 2, 4, 8 or 16 steps one, two, three or four times. Time the result on more than one input before keeping it, because the prices do not cover everything the engine does.

## Answer checks

With complete exports the default is a sorted, distinct **tuple comparison**, reporting missing and extra rows per predicate. A mismatch is an error. Both drivers accept `--dump DIR` instead. From the repository root:

```sh
target/release/codeql-stage1 compare /tmp/vue-dump "$VUE_ENC"
target/release/codeql-stage1 digest /tmp/vue-dump - out_fwdFlow out_revFlow
target/release/codeql-ssa digest "$CURL_ENC" out_phiKey out_localFlowStep
```

For VS Code and Kubernetes batches with only reference digests, compare each exported name, distinct row count and FNV-1a digest against the corresponding batch. A digest is not an exact tuple comparison. `-` selects all configurations; a name file instead requires `strings.tsv` in the directory. Do not add a full export to its own batches.

## Sources

The Rust rules come from the MiniLinq `skew/codeql` integration `67973bfb34072bef2abbcf5b0c5d316a5349f9e4`, incorporating the [SSA](https://github.com/StarGazerM/mini_linq/commit/c718bbab0aa369befca6aeedf30e0bfcdffc6169) and [Stage 1](https://github.com/StarGazerM/mini_linq/commit/3c8aaa2e9638db6d5d99e5bfbf7bfdc7ceb8beda) branches. The Soufflé controls come from `benchmarks/evaluation/closure` in the integrated project. Blocks and dominance exports remain with [SRDatalog](https://github.com/lian-project/srdatalog/tree/3227b5495f74ce19c367070dd238c406c7bcf22e/applications/codeql-blocks).

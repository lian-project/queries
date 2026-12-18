# Polonius · Rust borrow checking

[All suites](README.md) · [Catalog TSV](polonius.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`polonius/naive`](https://github.com/lian-project/srdatalog/blob/8ef9048064e5c617f037b72c3dd134652c9c83c4/applications/polonius/shared/src/mini_engine.rs#L23)<br>Polonius Naive: Rust borrow checking (guarded, ordered, linear) | Rust compiler facts for one body or a batch: control flow, moves and assignments, variable uses and drops, loans and region constraints | 22 relations tracking initialization, liveness, region subsets and loan propagation, including move_error, subset_error and invalidated live loans | [Run](https://github.com/lian-project/srdatalog/blob/8ef9048064e5c617f037b72c3dd134652c9c83c4/applications/polonius/engines/mini/src/main.rs) |

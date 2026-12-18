<p align="center"><img src="https://raw.githubusercontent.com/lian-project/.github/main/profile/lian.svg" width="76" alt="Lian Project"></p>
<h1 align="center">Queries</h1>
<p align="center">Find a query, read its rules, and see what counts as an answer.</p>

**[Browse the Query Catalog →](catalog/README.md)** · [CodeQL](codeql/README.md) · [Graph programs](graph/README.md) · [SQL](sql/README.md) · [Analysis fragments](fragments/README.md)

| Start with a question | Open |
| --- | --- |
| Which definitions reach a read? Where can data flow? | [C/C++ SSA](codeql/ssa/README.md) · [Stage 1](codeql/stage1/README.md) · [Blocks and dominance](catalog/control-flow.md) |
| What do the program analyses compute? | [DOOP](catalog/doop.md) · [Polonius](catalog/polonius.md) · [ddisasm](catalog/ddisasm.md) · [Oracle programs](catalog/oracle.md) |
| How do the graph rules differ? | [Closure and aliases](catalog/graph.md) · [LSQB](catalog/lsqb.md) |
| Where is the query beside its SQL? | [Classic](catalog/classic.md) · [Extended](catalog/extended.md) · [Typed](catalog/typed.md) · [Retail](catalog/retail.md) · [TPC-H](catalog/tpch.md) |
| Which kernels are measured separately? | [CUDA](catalog/gpu.md) · [Metal](catalog/metal.md) · [Storage](catalog/storage.md) · [All benchmark suites](catalog/README.md#compiler-and-kernel-benchmarks) |

Click an **ID** to read the query. **Run** points to the driver, test, generator or invocation instructions. Additional links open SQL peers, device plans and encoders. A suite can contain a whole analysis, a smaller fixture or an individual benchmark control; counts are not a count of distinct mathematical functions.

For cross-engine timing, answer checks and the SRDatalog paper, see [Evaluation](https://github.com/lian-project/evaluation).

## Search

Python 3.10+; no packages or GPU needed. An exact ID opens one record. Start with `out_` to search CodeQL exports and jump to their rules. Other text searches names, paths, inputs and outputs.

```sh
python3 queries.py 'points-to'
python3 queries.py tpch/h05
python3 queries.py codeql/ssa --json
python3 queries.py out_phiKey
python3 queries.py --json > /tmp/queries.json
```

IDs have the form `suite/query`. For example, `codeql/stage1` is one program: Go and JavaScript supply different facts, Hugo and Vue Core are datasets, and CPU and GPU are execution choices. A different answer contract gets a different ID. `retail/h05` is a fixture, `tpch/h05` a dbgen-derived workload and `sql/q05` the full SQL control.

## Ownership and updates

This repository owns the recovered CodeQL programs and portable benchmark queries. The catalog links to pinned [MiniLinq](https://github.com/lian-project/mini-linq) and [SRDatalog](https://github.com/lian-project/srdatalog) sources where a workload still lives with an engine. It does not duplicate those workspaces or ship datasets, timing results or the evaluation harness. See the [input generator](https://github.com/lian-project/mini-linq/blob/0da1b82bc32bc9fec67f586e505e7f2019dbfa82/benchmarks/workloads/src/generate.rs) and [benchmark guide](https://github.com/lian-project/mini-linq/blob/0da1b82bc32bc9fec67f586e505e7f2019dbfa82/doc/BENCHMARKS.md).

Edit `catalog/<suite>.tsv`, not generated tables. Use one tab-separated row per selectable query or program: ID, title, source, inputs, outputs, runner. References begin with `here:`, `ml:`, `sr:` or `duck:` and may end with `#L<n>`. Register new suites in [queries.py](queries.py). Keep a query ID stable across machines, datasets and plan variants. When changing source pins, update the CI checkouts too.

```sh
python3 queries.py --write
python3 queries.py --check
# With both pinned engine checkouts, also check file and line targets:
python3 queries.py --check --mini-linq ../mini-linq --srdatalog ../srdatalog
```

Project code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Linked external software and datasets retain their own terms.

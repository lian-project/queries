# Query inventory

[Home](../README.md) · [Search and contribute](../README.md#search)

266 entries. IDs identify a query, exported program or benchmark case, not a dataset or timing.

## Program analysis

| Suite | Entries | IDs |
| --- | ---: | --- |
| [CodeQL · SSA and Stage 1](codeql.md) | 2 | `ssa`, `stage1` |
| [CodeQL · blocks and dominance](control-flow.md) | 5 | `export-blocks`, `blocks`, `dominance-edges`, `strict-dominance`, `strict-postdominance` |
| [CodeQL · reference ranking](rank.md) | 3 | `lv`, `sd`, `ad` |
| [DOOP · Java points-to analysis](doop.md) | 6 | `micro`, `srd-default`, `srd-field-flow`, `full-context-insensitive`, `full-object-sensitive`, `full-call-site-sensitive` |
| [Polonius · Rust borrow checking](polonius.md) | 1 | `naive` |
| [ddisasm · disassembly](ddisasm.md) | 2 | `slice`, `full` |
| [Isolated analysis fragments](fragments.md) | 6 | `core`, `hierarchy`, `positive`, `authors19`, `address`, `addrkeys` |
| [DOOP · single-rule SQL replays](scala-rule.md) | 5 | `118`, `119`, `129`, `132`, `138` |

## Graphs and recursion

| Suite | Entries | IDs |
| --- | ---: | --- |
| [Closure, aliases and graph analytics](graph.md) | 11 | `tc`, `sg`, `sg-strict`, `cspa`, `andersen`, `galen`, `reach`, `unreachable`, `directed`, `code`, `degrees` |
| [LDBC SNB · LSQB Q1–Q9](lsqb.md) | 9 | `q1`, `q2`, `q3`, `q4`, `q5`, `q6`, `q7`, `q8`, `q9` |
| [Recursive correctness programs](oracle.md) | 13 | `reach`, `multiple-seeds`, `guard`, `unreachable`, `recursive-upper`, `tc-left`, `tc-right`, `tc-nonlinear`, `nonedges`, `mutual`, `same-generation`, `andersen`, `cspa` |

## Relational queries

| Suite | Entries | IDs |
| --- | ---: | --- |
| [Classic joins](classic.md) | 10 | `intersection`, `cartesian-product`, `oriented-chain`, `claw`, `fact-star`, `triangle`, `cycle-4`, `spade`, `barbell`, `loomis-whitney-4` |
| [Retail fixtures](retail.md) | 10 | `h03`, `h05`, `h07`, `h08`, `h09`, `h21-positive`, `d19`, `d27`, `d72-inner`, `d85` |
| [Extended operators](extended.md) | 33 | `retail-h04`, `retail-h04-not-exists`, `retail-h16`, `retail-h22`, `surface-constant`, `surface-negative-constant`, `surface-repeat`, `surface-wildcards`, `surface-compare`, `surface-arithmetic-guard`, `surface-boolean-guard`, `surface-let-sum`, `surface-let-chain`, `surface-computed-head`, `surface-self-join`, `surface-disconnected`, `union-two`, `union-join`, `union-project`, `negation-key`, `negation-pair`, `negation-twice`, `aggregate-stats`, `aggregate-two-keys`, `aggregate-join`, `recursion-closure`, `recursion-reach`, `recursion-reverse`, `correlated-parameter`, `correlated-exists`, `correlated-scalar`, `stacked-antijoin`, `stacked-mixed` |
| [Dates, decimals and strings](typed.md) | 5 | `line-filter`, `customer-orders`, `calendar-shipping`, `priced-products`, `tagged-products` |
| [TPC-H-derived workloads and full Q6 / Q19](tpch.md) | 28 | `h01`, `h02`, `h03`, `h04`, `h04-not-exists`, `h05`, `h06`, `h07`, `h08`, `h09`, `h10`, `h11`, `h12`, `h13`, `h14`, `h15`, `h16`, `h18`, `h19`, `h20`, `h21-positive`, `h22`, `d19`, `d27`, `d72-inner`, `d85`, `q06`, `q19` |
| [Other full TPC-H queries · DuckDB controls](sql.md) | 20 | `q01`, `q02`, `q03`, `q04`, `q05`, `q07`, `q08`, `q09`, `q10`, `q11`, `q12`, `q13`, `q14`, `q15`, `q16`, `q17`, `q18`, `q20`, `q21`, `q22` |

## Compiler and kernel benchmarks

| Suite | Entries | IDs |
| --- | ---: | --- |
| [Cost stress cases](stress.md) | 8 | `triangle`, `chain`, `projection`, `range`, `probe`, `disconnected`, `recursion-path`, `negation-key` |
| [Generated query families](fuzz.md) | 4 | `relational`, `block`, `rust`, `closed-capture` |
| [End-to-end cases](workload-e2e.md) | 16 | `named-sales`, `global-stats`, `distinct-values`, `double-sum`, `cycle-count`, `two-hop-count`, `existence-count`, `colored-cycle-count`, `union-probe`, `union-pairs`, `union-bound`, `fallback`, `shared-key`, `nested-ranges`, `pair-iterator`, `iterator-join` |
| [Input loading](load.md) | 1 | `lineitem` |
| [Storage and scans](storage.md) | 12 | `m1-count`, `m2-orderkey-positions`, `m2-partkey-suppkey`, `m3-merge`, `m4-transfer`, `m5-group`, `m6b-order`, `m6b-bounds`, `scan-encode`, `scan-decode`, `scan-filter`, `scan-mask` |
| [CUDA and replay](gpu.md) | 12 | `triangle-compiled`, `triangle-count`, `h05-orders`, `chain`, `printer-smoke`, `printer-projection`, `printer-repeated-head`, `packed-admission`, `packed-prefix`, `packed-range-scan`, `packed-membership`, `real-packed-replay` |
| [Metal queries and indexes](metal.md) | 23 | `index-lookup`, `index-membership`, `index-expand`, `index-retained`, `index-batch`, `index-merge`, `copy`, `sort`, `radix-directory`, `group-boundaries`, `sort-and-group`, `radix-build`, `spline`, `grouped-radix-build`, `merge`, `merge-radix`, `flat-update`, `maintenance-history`, `index-compare`, `index-lifecycle`, `pool`, `lifetime`, `first-touch` |
| [Metal calibration](metal-calib.md) | 21 | `seq-read`, `seq-write`, `seq-copy`, `gather-line`, `gather-coop`, `gather-dep`, `scatter-line`, `rmw-atomic`, `hashbrown-build`, `hashbrown-probe`, `sort-u32`, `merge-u32`, `hist-scan`, `partition-pass`, `scan-rts`, `cpu-spawn`, `cpu-pool-dispatch`, `cmdbuf-empty`, `dispatch-empty`, `sync-roundtrip`, `hybrid` |

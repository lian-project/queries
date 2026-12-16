# Input loading

[All suites](README.md) · [Catalog TSV](load.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`load/lineitem`](https://github.com/lian-project/mini-linq/blob/dca33858af7714fb18bd94e07051361a1a2ee2a7/benchmarks/workloads/e2e/benches/load.rs#L5)<br>CSV and Parquet line-item loading (load) | Matching million-row files with order key, line number, decimal price, ship date and comment | Identical decoded rows, median load time, rows per second and file throughput by format | [Run](https://github.com/lian-project/mini-linq/blob/dca33858af7714fb18bd94e07051361a1a2ee2a7/benchmarks/workloads/e2e/benches/load.rs#L31) |

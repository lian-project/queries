# Input loading

[All suites](README.md) · [Catalog TSV](load.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`load/lineitem`](https://github.com/lian-project/mini-linq/blob/7503cfacb5b552df53de22622a5c4baecd818f48/benchmarks/workloads/e2e/benches/load.rs#L5)<br>CSV and Parquet line-item loading (load) | Matching million-row files with order key, line number, decimal price, ship date and comment | Identical decoded rows, median load time, rows per second and file throughput by format | [Run](https://github.com/lian-project/mini-linq/blob/7503cfacb5b552df53de22622a5c4baecd818f48/benchmarks/workloads/e2e/benches/load.rs#L31) |

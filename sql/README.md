# SQL controls

[Full SQL controls](../catalog/sql.md) · [MiniLinq workloads](../catalog/tpch.md) · [Scala replays](../catalog/scala-rule.md)

The full TPC-H control set is Q1–Q22. Only Q6 and Q19 have full MiniLinq counterparts. The `h*` and `d*` workloads have their own output contracts. The other 20 links point to DuckDB v1.4.4’s SQL; use `tpch_queries()` from the matching extension to see the exact text for another version.

```sql
LOAD tpch;
CALL dbgen(sf = 0.01);  -- fresh DuckDB database
PRAGMA tpch(5);
```

The Scala controls replay **one DOOP rule at one round**. The SQL names the relations instead of using positional aliases. Register each corresponding Parquet file as a table with its original column names, e.g. `CREATE VIEW assign AS FROM read_parquet('assign.parquet');`. Run `duckdb replay.duckdb < sql/scala/119.sql` after registering `assign` and `delta_varpointsto` from the same round. The captured tables are external. A different delta relation defines a different query; three rounds of one query are three inputs.

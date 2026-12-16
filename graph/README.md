# Graph programs

[Graph queries](../catalog/graph.md) · [LSQB](../catalog/lsqb.md) · [All suites](../catalog/README.md)

These standalone Soufflé queries are the set programs from MiniLinq’s `benchmarks/evaluation/graph_sources/programs.py`. Each `.input` names a headerless tab-separated file. Columns follow the declaration order. Use one file per relation and a fresh working directory. `.printsize` reports the distinct count for each requested output, not a tuple comparison.

```sh
query="$PWD/graph/tc.dl"
work=$(mktemp -d)
printf '1\t2\n2\t3\n' > "$work/r_edge.facts"
(cd "$work" && souffle "$query")  # r_reach: 3 pairs, including (1,3)
```

`sg` allows equal nodes after the first step; `sg-strict` never does. `directed` closes a two-hop path with a forward edge, not a cycle. LSQB uses projected edge tables, preserving free witness IDs. Q7 separates the four combinations of optional likes and replies; sum their counts to compare with SQL rows.

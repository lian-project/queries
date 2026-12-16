# Analysis fragments

[Queries and results](../catalog/fragments.md) · [Complete analyses](../catalog/README.md#program-analysis)

Standalone Soufflé programs from the evaluation’s `GpuBaselines` and `BaselineSetup` controls. A fragment is not a substitute for its parent analysis. In particular, `authors19` retains the authors’ path orientation and variable binding; `positive` uses the corrected pattern. `addrkeys` needs keyed inputs, not the six relations of `address`.

```sh
mkdir -p /tmp/hierarchy-out
souffle -F "$FACTS" -D /tmp/hierarchy-out fragments/hierarchy.dl
```

Use headerless integer facts with the names, column counts and delimiters declared by `.input`. The DOOP and address programs use tab-separated `.csv`; `positive` uses comma-separated `.csv`; `authors19` uses tab-separated `.facts`. Each `.output` is a separate relation. Compare sets, not file order.

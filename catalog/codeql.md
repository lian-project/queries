# CodeQL · SSA and Stage 1

[All suites](README.md) · [Source inventory](codeql.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`codeql/ssa`](../codeql/ssa/src/program.rs#L152)<br>C/C++ SSA and DataFlowIntegration (cpp-ssa) | Variable accesses, control flow, dominance, reference ranks and key-to-ID maps | 47 predicate sets including liveness, phi inputs, reaching definitions and local flow | [Run](../codeql/ssa/src/main.rs) · [GPU](../codeql/ssa/gpu/src/lib.rs) · [Encode](../codeql/ssa/src/bin/encode.rs) · [Predicates](../codeql/ssa/README.md) |
| [`codeql/stage1`](../codeql/stage1/src/program.rs#L251)<br>Batched data flow (go-stage1, js-stage1) | Configuration, source, sink, barrier and language predicates | 87 predicate sets including forward and reverse flow, call edges and flow states | [Run](../codeql/stage1/src/main.rs) · [GPU](../codeql/stage1/gpu/src/lib.rs) · [Encode](../codeql/stage1/src/bin/encode.rs) · [Predicates](../codeql/stage1/README.md) |

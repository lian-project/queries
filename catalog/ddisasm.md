# ddisasm · disassembly

[All suites](README.md) · [Source inventory](ddisasm.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`ddisasm/slice`](https://github.com/lian-project/srdatalog/blob/20c46ce921baadcabe53d67da15406a9700691b9/applications/ddisasm/src/mini_engine.rs#L62)<br>ddisasm slice: register and stack def-use | 28 prepared CSV relations for block successors, calls, jump tables, register and stack accesses; interned constants | 11 relations covering jump targets, register and stack liveness, definition-use pairs and definitions contributing to address calculations | [Run](https://github.com/lian-project/srdatalog/blob/20c46ce921baadcabe53d67da15406a9700691b9/applications/ddisasm/src/main.rs) |
| [`ddisasm/full`](https://github.com/lian-project/srdatalog/blob/20c46ce921baadcabe53d67da15406a9700691b9/applications/ddisasm-full/src/generated.rs#L836)<br>ddisasm full: value analysis and jump-table recovery | 99 disassembly fact relations plus memory reads by address and width with signed and unsigned values | 37 relations including block successors, register values, def-use chains and jump-table targets; value_reg retains all step counts | [Run](https://github.com/lian-project/srdatalog/blob/20c46ce921baadcabe53d67da15406a9700691b9/applications/ddisasm-full/src/main.rs) |

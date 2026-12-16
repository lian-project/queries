# Closure, aliases and graph analytics

[All suites](README.md) · [Source inventory](graph.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`graph/tc`](../graph/tc.dl)<br>Transitive closure (TC, tc-chain, tc-random) | edge | Ordered pairs connected by one or more edges | [Run](../graph/README.md) |
| [`graph/sg`](../graph/sg.dl)<br>Same generation (SG) | edge | Pairs reached at equal depth from distinct siblings, including later convergence | [Run](../graph/README.md) |
| [`graph/sg-strict`](../graph/sg-strict.dl)<br>Strict same generation | edge | Same-generation pairs that stay distinct at every step | [Run](../graph/README.md) |
| [`graph/cspa`](../graph/cspa.dl)<br>Context-sensitive pointer analysis (CSPA) | assign, deref | Value flow, memory aliases and value aliases | [Run](../graph/README.md) |
| [`graph/andersen`](../graph/andersen.dl)<br>Andersen points-to analysis | addr, assign, loads, store | Pointer and allocation pairs through assignment, load and store | [Run](../graph/README.md) |
| [`graph/galen`](../graph/galen.dl)<br>Galen description logic closure | pin, qin, roles, conjunction, subrole, existsrel | Inferred class subsumptions and role edges | [Run](../graph/README.md) |
| [`graph/reach`](../graph/reach.dl)<br>Reachability from seeds | edge, seed | Seeds and every node reachable from them | [Run](../graph/README.md) |
| [`graph/unreachable`](../graph/unreachable.dl)<br>Complement of reachability | edge, seed, node | Reached nodes and the remaining nodes in the supplied universe | [Run](../graph/README.md) |
| [`graph/directed`](../graph/directed.dl)<br>Directed triangle witnesses | edge | Triples with edges a to b, b to c and a to c | [Run](../graph/README.md) |
| [`graph/code`](../graph/code.dl)<br>Symbol usage and test names | defined, uses, name | Unused definitions, names starting with test_ and cross-file uses | [Run](../graph/README.md) |
| [`graph/degrees`](../graph/degrees.dl)<br>Out-degree aggregation | edge | Distinct outgoing degree per source and maximum out-degree | [Run](../graph/README.md) |

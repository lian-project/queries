# Isolated analysis fragments

[All suites](README.md) · [Source inventory](fragments.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`fragments/core`](../fragments/core.dl)<br>DOOP recursive core | Java facts with precomputed type and method lookup tables | Eight sets for class initialization, call graph, reachability, assignments and points-to | [Run](../fragments/README.md) |
| [`fragments/hierarchy`](../fragments/hierarchy.dl)<br>DOOP class hierarchy | Direct superclass and interface links | Direct subclasses, subclasses, superclasses and inherited interfaces | [Run](../fragments/README.md) |
| [`fragments/positive`](../fragments/positive.dl)<br>Polonius positive fragment | Control flow, paths, moves, assignments, accesses and placeholders | Nine sets including ancestors, path facts and placeholder closure | [Run](../fragments/README.md) |
| [`fragments/authors19`](../fragments/authors19.dl)<br>Polonius original 19-rule control | Control flow, universal regions and base path facts | Eleven sets for path propagation, initialization and liveness; not the corrected Naive analysis | [Run](../fragments/README.md) |
| [`fragments/address`](../fragments/address.dl)<br>ddisasm address propagation | Def-use, use sites, PC, load, store and stack relations | Address, register and type of each definition used for addressing | [Run](../fragments/README.md) |
| [`fragments/addrkeys`](../fragments/addrkeys.dl)<br>ddisasm address propagation on interned keys | Keyed def-use, address, load, store and stack links | Encoded node and type pairs in state | [Run](../fragments/README.md) |

# DOOP · single-rule SQL replays

[All suites](README.md) · [Source inventory](scala-rule.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`scala-rule/118`](../sql/scala/118.sql)<br>New assignments (rounds 48, 162, 344) | delta_assign, varpointsto | heap, to | [Run](../sql/README.md) |
| [`scala-rule/119`](../sql/scala/119.sql)<br>New points-to pairs (rounds 48, 187, 368) | assign, delta_varpointsto | heap, to | [Run](../sql/README.md) |
| [`scala-rule/129`](../sql/scala/129.sql)<br>Array loads (rounds 58, 226, 354) | reachable, loadarrayindex, varpointsto, delta_arrayindexpointsto, var_type, heapallocation_type, componenttype, supertypeof | heap, to | [Run](../sql/README.md) |
| [`scala-rule/132`](../sql/scala/132.sql)<br>Instance field loads (rounds 55, 186, 362) | reachable, loadinstancefield, varpointsto, delta_instancefieldpointsto | heap, to | [Run](../sql/README.md) |
| [`scala-rule/138`](../sql/scala/138.sql)<br>Instance field stores (rounds 44, 187, 367) | reachable, storeinstancefield, delta_varpointsto, varpointsto | heap, fld, baseheap | [Run](../sql/README.md) |

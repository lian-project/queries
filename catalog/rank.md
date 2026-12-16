# CodeQL · reference ranking

[All suites](README.md) · [Source inventory](rank.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`rank/lv`](../codeql/ssa/rank.sql)<br>Liveness references (rank-lv) | out_varRef: block, signed position, variable, reference kind | in_lvRank: dense rank per variable and block | [Run](../codeql/README.md) |
| [`rank/sd`](../codeql/ssa/rank.sql)<br>SSA definition references (rank-sd) | out_sdRef: block, signed position, variable, reference kind | in_sdRank: dense rank per variable and block | [Run](../codeql/README.md) |
| [`rank/ad`](../codeql/ssa/rank.sql)<br>Adjacent references (rank-ad) | out_adRef: block, signed position, variable, reference kind | in_adRank: dense rank per variable and block | [Run](../codeql/README.md) |

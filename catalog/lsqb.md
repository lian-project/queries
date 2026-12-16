# LDBC SNB · LSQB Q1–Q9

[All suites](README.md) · [Source inventory](lsqb.tsv)

| ID and definition | Inputs | Results | Links |
| --- | --- | --- | --- |
| [`lsqb/q1`](../graph/q1.dl)<br>Forum membership and reply tags | location, country, member, container, reply, tag, kind | Member, forum, post, reply, tag, city, country and tag kind | [Run](../graph/README.md) |
| [`lsqb/q2`](../graph/q2.dl)<br>Replies between acquaintances | knows, commentauthor, postauthor, reply | Comment and post authors connected by knows, with reply and post IDs | [Run](../graph/README.md) |
| [`lsqb/q3`](../graph/q3.dl)<br>Acquaintance cycles in one country | knows, location, country | Directed cycles of three people with a common country | [Run](../graph/README.md) |
| [`lsqb/q4`](../graph/q4.dl)<br>Message interactions | tag, creator, reply, likes | Message and tag with its creator, replies and likes | [Run](../graph/README.md) |
| [`lsqb/q5`](../graph/q5.dl)<br>Different reply tags | tag, reply | Message and reply with distinct tag IDs | [Run](../graph/README.md) |
| [`lsqb/q6`](../graph/q6.dl)<br>Two-hop interests | knows, interest | Paths of length two with distinct endpoints and the last person’s interests | [Run](../graph/README.md) |
| [`lsqb/q7`](../graph/q7.dl)<br>Optional replies and likes | tag, creator, reply, likes | Four disjoint result sets for both, reply only, like only or neither | [Run](../graph/README.md) |
| [`lsqb/q8`](../graph/q8.dl)<br>Reply missing the original tag | tag, reply | Reply tag pairs where the original tag is absent from the reply | [Run](../graph/README.md) |
| [`lsqb/q9`](../graph/q9.dl)<br>Interests beyond direct acquaintances | knows, interest | Two-hop interests excluding direct knows edges | [Run](../graph/README.md) |

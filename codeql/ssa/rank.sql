-- Independent SQL reference for lvRank, sdRank and adRank. Position is
-- signed (-1 for phi nodes). Read is kind 0; all non-read kinds tie.
SELECT bb, pos, var, kind,
       dense_rank() OVER (PARTITION BY var, bb ORDER BY pos, kind <> 0) AS ref_rank
FROM refs
ORDER BY var, bb, pos, kind;

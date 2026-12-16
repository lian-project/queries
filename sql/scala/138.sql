-- DOOP Scala rule 138, recorded rounds 44, 187, 367.
SELECT DISTINCT "heap", "fld", "baseheap"
FROM reachable
NATURAL JOIN storeinstancefield
NATURAL JOIN delta_varpointsto
NATURAL JOIN varpointsto;

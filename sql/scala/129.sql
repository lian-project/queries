-- DOOP Scala rule 129, recorded rounds 58, 226, 354.
SELECT DISTINCT "heap", "to"
FROM reachable
NATURAL JOIN loadarrayindex
NATURAL JOIN varpointsto
NATURAL JOIN delta_arrayindexpointsto
NATURAL JOIN var_type
NATURAL JOIN heapallocation_type
NATURAL JOIN componenttype
NATURAL JOIN supertypeof;

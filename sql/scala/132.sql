-- DOOP Scala rule 132, recorded rounds 55, 186, 362.
SELECT DISTINCT "heap", "to"
FROM reachable
NATURAL JOIN loadinstancefield
NATURAL JOIN varpointsto
NATURAL JOIN delta_instancefieldpointsto;

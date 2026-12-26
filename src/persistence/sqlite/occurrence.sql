SELECT l.revision,r.payload,r.key_proof,r.record_proof,s.source,s.proof
FROM snapshots s JOIN records r ON r.ns=s.ns AND r.revision=s.revision AND r.identity=?2
LEFT JOIN latest l ON l.ns=s.ns AND l.identity=r.identity AND l.revision=s.revision AND l.ordinal=r.ordinal
WHERE s.ns=?1 ORDER BY s.revision DESC LIMIT 1

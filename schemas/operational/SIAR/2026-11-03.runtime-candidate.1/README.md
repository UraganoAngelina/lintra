# SIAR 2026-11-03, candidato runtime 1

`flow.json` è generato da `docs/verification/generate_siar_schema.py`, che scrive
anche la copia nel bundle. Copre i tracciati A (77 campi, 257 byte), B (46, 189) e
C (17, 94). Il tracciato A ha un byte in più del PDF per la decisione D-04.

Full richiede `sending_ulss`, `year` e `quarter` e passa dal servizio storico con
approvazione, come CAD. `data/` contiene i codici ICD-10-IM del lookup, scritti da
`docs/verification/build_icd10_membership.py`. Dettagli in
[docs/normative/siar](../../../../docs/normative/siar/README.md).

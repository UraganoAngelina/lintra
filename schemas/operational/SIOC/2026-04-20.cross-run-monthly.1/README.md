# SIOC 2026-04-20 — profilo operativo, tracciati 1–3

Profilo per la validazione mensile SIOC dell'operatore (U-NORM-04,
[DEC-SIOC-SCOPE-01](../../../../docs/normative/DEC-SIOC-SCOPE-01.md)).
Il repository filesystem generico si configura con root `schemas/operational`,
chiave `SIOC / 2026-04-20.cross-run-monthly.1`; nessun dataset di riferimento.

È `schemas/sioc/2026-04-20.cross-run.1/flow_schema.json` senza i tracciati 4.1
e 4.2, che prepara e invia Azienda Zero (workbook, Indicazioni operative C18 e
C19). I tracciati 1, 2 e 3 sono identici al padre (campi, controlli, join,
chiavi, ricopertura C20, regole cross-run) con una differenza: una chiave
primaria ripetuta nello stesso invio è segnalata in seconda passata
(`duplicate_in_second_pass: true`, punto 4 della decisione). `source`
registra versione e SHA-256 del padre, la decisione, i tracciati esclusi e
quelli con il duplicato in seconda passata.

`cross-run.1` resta invariato, con la logica e i test di 4.1 e 4.2, per
un'eventuale attivazione futura.

Il test `tests/sioc_operational_profile.rs` verifica che il profilo sia il
padre meno 4.1 e 4.2, che un invio 1–3 completo sia approvabile mese dopo
mese, che restino i rifiuti cross-run e che un file 4.1 o 4.2 venga rifiutato.
Esecuzione: `HistoricalValidationService::validate`, o `lintra history preview`
con `--schema-dir schemas/operational --flow SIOC --schema-version
2026-04-20.cross-run-monthly.1`.

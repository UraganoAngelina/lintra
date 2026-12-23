# SIOC novembre 2026: formalizzazione del tracciato regionale

Stato al 23 dicembre 2026: candidato operativo incluso nel bundle, provato solo con
dati sintetici. Restano un gap della DSL e alcune tabelle non fornite, elencati in
[decisions.md](decisions.md): lo schema non è completo né FROZEN.

Fonte: `SIOC_tracciato_regionale_ICD10_202611.pdf`, 9 pagine, ultimo aggiornamento
30 ottobre 2026, SHA-256 `f8f311ec2add5f4ea1293883e9d4366767015ceb996d367b5d7d7314770ebe5e`.

| Tracciato | Campi | Byte | Pagine | Profilo operativo |
|---|---:|---:|---|---|
| 1, anagrafica | 18 | 206 | 2-3 | sì |
| 2, ADT | 50 | 271 | 3-5 | sì |
| 3, valutazione | 36 | 135 | 5-7 | sì |
| 4.1, UDO | 20 | 394 | 7 | no (D-01) |
| 4.2, atti LR 22/2002 | 11 | 67 | 8 | no (D-01) |

Regole generali e periodicità sono a pagina 9.

## File

- [fields.json](fields.json): trascrizione letterale delle tabelle del PDF, 135 campi.
- [Schema operativo](../../../../schemas/operational/SIOC/2026-11.runtime-candidate.1/flow.json), tracciati 1-3.
- [Schema completo](../../../../schemas/sioc/2026-11.complete.1/flow_schema.json), con 4.1 e 4.2, non distribuito.
- [traceability.md](traceability.md): requisito, fonte, primitiva, stato e test.
- [decisions.md](decisions.md): decisioni, ambiguità e gap della DSL.
- `tests/sioc_2026_11_schema.rs` e `tests/fixtures/SIOC/2026-11/`: test con soli dati sintetici.

`python3 docs/verification/generate_sioc_schema.py` confronta schemi, copia nel
bundle, matrice e record di prova con trascrizione e formalizzazione; `--write` li
riscrive. Dopo una riscrittura va aggiornato l'hash in `bundles/embedded/MANIFEST.json`.
Le tabelle ICD-10-IM, CIPI e ICPC sono scritte da `docs/verification/build_icd10_membership.py`.

## Differenze dal tracciato di aprile 2026

Posizioni e lunghezze di tutti i campi sono identiche. Cambiano:

| Campi | Aprile | Novembre |
|---|---|---|
| 2.32-2.37 | ICD-9-CM | ICD-10-IM, senza diagnosi ripetute |
| 2.38-2.48 | ICD-9-CM | CIPI |
| Numerici non valorizzati | zeri | spazi |
| 1.13, 1.14 | 999 per l'estero | 999 anche per i senza fissa dimora |
| 2.8, 4.1, 4.9, 4.11, 4.14, 4.20 | N | AN |

ICD-10-IM e CIPI sono obbligatorie dal 1° gennaio 2027. Per le dimissioni del 2026
resta la versione `2026-04-20.cross-run-monthly.1`, che l'operatore sceglie a mano.

La versione operativa di aprile controllava chiavi, riferimenti e pochi campi, gli
altri erano opachi. Qui ogni campo dei tracciati 1-3 ha tipo, obbligo e, dove la fonte
lo dà, dominio. Un file accettato ad aprile può quindi ricevere errori nuovi.

## Vincolo del motore sulle condizioni locali

Una condizione locale indeterminata ferma l'intera esecuzione. Ogni condizione locale
controlla quindi prima che i campi letti siano valorizzati. I confronti fra date, che
una data non valida rende indeterminati, passano dalla seconda passata con un join del
record con sé stesso, come in SIAR: in LocalOnly non vengono eseguiti.

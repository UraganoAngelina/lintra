# COT-01: tracciato COT di novembre 2026 (ICD-10-IM)

Stato al 23 dicembre 2026: commit `c158272` su `work/SIAR-01`, sopra HOSPICE-01.
CI remota superata su `91570db`. Non ancora in review.

Formalizzazione: [README](../../normative/cot/README.md),
[decisioni](../../normative/cot/decisions.md),
[matrice](../../normative/cot/traceability.md).

## Che cosa cambia

- Nuovo flusso `COT/2026-11.runtime-candidate.1`, tracciati A, B e C, nel bundle
  `operational-embedded-2026-12-23.1`.
- DSL e motore: condizione `when` in `unique_keys` (G-01), approvata dall'autore. Test in
  `tests/schema_compiler.rs`.
- Storico: quello di CAD e SIAR, senza modifiche. Archivio desktop `storico-cot`.
- Parametri dell'invio: `azienda`, `anno` e `trimestre`.
- `src/bundle.rs` registra il nuovo file.
- Nessuna modifica agli altri schemi. La tabella ICD-10-IM è la stessa degli altri flussi.

## Completezza

| Voce | Quantità |
|---|---:|
| Campi del PDF censiti | 59 su 59 |
| Regole eseguibili oltre ai controlli di campo | 18 |
| Requisiti documentati e non eseguiti | 8, limiti accettati |
| Casi di prova con codici attesi scritti dalle fonti | 91 |
| Estensioni della DSL | 1 |

## Verifiche locali, 23 dicembre 2026

| Verifica | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1207 superati, 0 falliti, 8 ignorati |
| `cargo test --locked` in `apps/lintra-desktop/src-tauri` | PASS, 183 superati, 0 falliti, 8 ignorati |
| `flussi_gui` con Chromium: app React, COT con archivio, azienda, anno e trimestre | PASS |
| `npm test` e `npm run lint` | PASS |
| `cargo clippy ... -D warnings`: core con e senza tutte le feature, desktop | PASS |
| `cargo fmt --check`, core e desktop | PASS |
| Generatori SIOC, SIAR, ADI, HOSPICE e COT, test degli script, `check_workspace.py` | PASS |
| `check_authoring.py` e `flow.json` contro `flow-v3.schema.json` | PASS |
| `history preview`: primo trimestre exit 0, azienda diversa exit 2, trimestre 5 rifiutato exit 1 | PASS |
| Prove manuali su Windows 11, VM, prestazioni su volumi reali, file reali | NOT_RUN |

Il test desktop approva due trimestri cumulativi, rifiuta una transizione chiusa dopo il
trimestre e un secondo setting definitivo, poi rilegge le differenze: 4 record nuovi e 4
invariati. I trascritti desktop di CAD e SIOC sono stati rigenerati: cambiano la voce COT nel
catalogo e gli indici degli schemi che la seguono.

## CI remota del 23 dicembre 2026

Eseguita su `91570db`, che contiene ADI, SIOC, HOSPICE e COT. I commit delle singole task non
hanno una CI remota propria.

| Run | Linux | Windows |
|---|---|---|
| [`ci.yml` 51431632543](https://github.com/UraganoAngelina/lintra/actions/runs/51431632543), core con tutte le feature | PASS, 1207 | PASS, 1196 |
| Stesso run: byte JSONL uguali fra i due sistemi, database riaperto sull'altro | PASS | PASS |
| [`desktop.yml` 51431638704](https://github.com/UraganoAngelina/lintra/actions/runs/51431638704) | PASS, 183 | PASS, 179 |
| Installer Windows (NSIS), solo su richiesta | NOT_RUN | NOT_RUN |

Il primo giro, su `c158272`, era fallito su Windows per un test non aggiornato ai testi
italiani: causa e correzione sono in [ADI-01](ADI-01.md).

## Limiti e punti da confermare

- I campi con una condizione "SE" sono facoltativi quando la condizione è falsa: deciso
  dall'autore (D-08).
- Cognome e nome sono richiesti anche per chi ha chiesto l'anonimato: confermato (D-06).
- Nel primo invio dell'anno le transizioni dell'anno precedente risultano non più inviate:
  accettato, si presenta dal 2028 (D-01).
- L'appendice A dei distretti non è stata fornita: per 1.15 basta la forma, confermato (D-09).
- La tabella ICD-10-IM ha licenza CC BY-NC-ND 4.0. L'autore ha autorizzato il push il
  23 dicembre 2026; la compatibilità con la licenza non è stata verificata.

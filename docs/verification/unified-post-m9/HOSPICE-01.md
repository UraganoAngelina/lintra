# HOSPICE-01: tracciato Hospice di novembre 2026 (ICD-10-IM)

Stato al 23 dicembre 2026: commit `a7350f1` su `work/SIAR-01`, sopra SIOC-01.
CI remota superata su `91570db`. Non ancora in review.

Formalizzazione: [README](../../normative/hospice/README.md),
[decisioni](../../normative/hospice/decisions.md),
[matrice](../../normative/hospice/traceability.md).

## Che cosa cambia

- Nuovo flusso `HOSPICE/2026-11.runtime-candidate.1`, tracciati 1 e 2, nel bundle
  `operational-embedded-2026-12-23.1`.
- DSL e motore: nuovo valore derivato `calendar_quarter` con la capability
  `derived.calendar_quarter.v1`, solo nel formato 3, approvato dall'autore (G-01). Test in
  `tests/parameter_compare.rs`.
- Storico: `cross_run_validation` accetta `quarter_parameter` (G-02), approvato
  dall'autore. Test in `tests/cross_run_validation.rs`, su memoria e SQLite.
- Parametri dell'invio: `azienda`, `anno` e `trimestre`. Nel desktop i campi nascono dai
  parametri dichiarati nello schema, quindi `trimestre` compare solo per HOSPICE.
- IPC e interfaccia: il confronto con lo storico riporta un mese o un trimestre
  (`reporting_month`, `reporting_quarter`: uno dei due è `null`).
- `src/bundle.rs` registra il nuovo file.
- Nessuna modifica agli altri schemi. La tabella ICD-10-IM è la stessa di SIAR, ADI e SIOC.

## Completezza

| Voce | Quantità |
|---|---:|
| Campi del PDF censiti | 46 su 46 |
| Regole eseguibili oltre ai controlli di campo | 10 |
| Requisiti documentati e non eseguiti | 6, limiti accettati |
| Casi di prova con codici attesi scritti dalla fonte | 61 |
| Codici delle tabelle allegate provati | 102 su 102 |
| Estensioni della DSL | 2 |

## Verifiche locali, 23 dicembre 2026

Eseguite sullo stato finale, con trimestre e unicità fra trimestri.

| Verifica | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1194 superati, 0 falliti, 8 ignorati |
| `cargo test --locked` in `apps/lintra-desktop/src-tauri` | PASS, 182 superati, 0 falliti, 8 ignorati |
| `flussi_gui` con Chromium: app React, HOSPICE con archivio, azienda, anno e trimestre | PASS |
| `npm test` e `npm run lint` | PASS |
| `cargo clippy ... -D warnings`: core con e senza tutte le feature, desktop | PASS |
| `cargo fmt --check`, core e desktop | PASS |
| Generatori SIOC, SIAR, ADI e HOSPICE, test degli script, `check_workspace.py` | PASS |
| `check_authoring.py` e `flow.json` contro `flow-v3.schema.json` | PASS |
| `history preview`: primo trimestre approvato exit 0, stessa chiave nel secondo exit 2, primo inviato di nuovo exit 0 | PASS |
| Prove manuali su Windows 11, VM, prestazioni su volumi reali, file reali | NOT_RUN |

La prova `flussi_gui` controlla che il campo `trimestre` manchi in CAD, che senza trimestre
Rust rifiuti l'avvio e che il valore 5 lo tenga bloccato. I trascritti desktop di CAD e
SIOC sono stati rigenerati: cambiano la voce HOSPICE nel catalogo, gli indici degli schemi
che la seguono e, in SIOC, il nuovo campo `reporting_quarter: null`.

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

## Limiti e punti aperti

- Dello storico si controlla solo l'unicità delle chiavi, per scelta attuale dell'autore
  (D-01). Il confronto vede solo gli invii approvati nell'archivio scelto.
- La tabella ICD-10-IM ha licenza CC BY-NC-ND 4.0. L'autore ha autorizzato il push il
  23 dicembre 2026; la compatibilità con la licenza non è stata verificata.

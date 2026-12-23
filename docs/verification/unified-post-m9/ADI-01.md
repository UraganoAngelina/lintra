# ADI-01: tracciato ADI di novembre 2026 (ICD-10)

Stato al 23 dicembre 2026: commit `145f6b9` su `work/SIAR-01`, sopra `0bc437a`.
CI remota superata su `91570db`. Non ancora in review.

Decisioni e differenze di tracciato: [adi-2026-11.md](../../normative/cad/adi-2026-11.md).

## Che cosa cambia

- Nuovo profilo `CAD/2026-11.runtime-candidate.1`, predefinito, nel bundle
  `operational-embedded-2026-12-22.2`.
- `CAD/2024-06.runtime-candidate.2` ammette il motivo 96 in B1 2.7 e non si ferma
  più per un campo di controllo vuoto.
- Desktop: ADI usa l'archivio predefinito `storico-cad-2026-11`. L'importazione di un
  archivio dell'altro formato è rifiutata.
- Core, con approvazione dell'autore del 23 dicembre: i messaggi di
  `E_CONDITIONAL_REQUIRED` e `E_FORBIDDEN_FIELD` dicono quale condizione si è verificata,
  per tutti i flussi. File: `src/engine/presence.rs`, `field_pipeline.rs`,
  `record_validator.rs`. Codici, esiti e formato dei report non cambiano. Il testo
  riporta i valori dello schema, non quelli del record. Test:
  `conditional_violations_say_which_condition_held`.
- Core, richiesta dell'autore del 23 dicembre: ogni messaggio riporta anche il nome dei
  campi, non solo il numero. Nelle condizioni il nome segue il numero; regole, chiavi
  duplicate e confronti con lo storico aggiungono `Campi controllati: …`, con il
  tracciato se il campo è di un altro. Vale per tutti i flussi, SIOC compreso. File:
  `rule_diagnostics.rs`, `cross_diagnostics.rs`, `flow_execution.rs`, `presence.rs`,
  `cross_run.rs`, `historical_identity.rs`, `src/schema/persistence_profile.rs` (il nome
  del campo accanto all'ID). Gli schemi non cambiano, quindi nemmeno i loro hash.
- Golden: in cinque `expected.errors.jsonl` cambia solo `message`, che conserva il testo
  precedente e aggiunge i nomi. I generatori indipendenti sono aggiornati; erano fermi a
  un vecchio `expected` (DSL, derived) e a `validator_version` 0.1.0 (SIOC).
- Messaggi degli schemi in italiano, richiesta dell'autore del 23 dicembre: 9 testi inglesi
  (29 occorrenze) tradotti in CAD .2, e quindi in ADI, che è generato da .2. Codici, regole
  e condizioni sono invariati; cambia l'hash dei due schemi. SIOC era già in italiano.
- Messaggi del core in italiano, per tutti i flussi: regole temporali
  (`src/schema/compiler.rs`), valori attesi (`src/engine/flow_validator.rs`) e confronti
  con lo storico (`cross_run.rs`, `historical_identity.rs`).
- Tutti i testi del motore in italiano, richiesta dell'autore del 23 dicembre: circa 790
  stringhe di `src/`, errori tecnici compresi. Aiuto, errori degli argomenti, errori di
  sistema e JSON della CLI passano da `src/cli/italian.rs`. Anche CSV, XLSX e foglio
  «Riepilogo» sono in italiano.
- CAD .1: tradotti gli stessi 9 testi (29 occorrenze), nella sorgente, nel bundle, nel
  componente sospensioni e in `scripts/compose_cad_runtime.py`. Cambia l'hash, non le regole.
- Restano in inglese, perché li leggono i programmi: codici `E_…`, nomi di comandi e
  opzioni, chiavi di JSONL e summary JSON, righe JSON della CLI se l'output è rediretto,
  `APPROVE` nel contratto IPC. Restano anche i metadati degli schemi, che nessuna
  schermata mostra, e i testi delle licenze.
- La DSL è identica a quella di `0bc437a`.

## Difetto trovato durante la verifica

La prima versione di ADI si fermava ancora con A 1.3 vuoto, e con B1 2.3 vuoto se la
conclusione era compilata. Il test
`every_blank_field_is_reported_and_never_stops_the_run` ha fatto emergere i due casi,
ora corretti in entrambe le versioni. Una sonda temporanea con valori non validi (tutte
`X`, poi tutti `9`) in ogni campo non ha trovato altri blocchi.

## Verifiche locali del 23 dicembre 2026 (Linux)

| Controllo | Esito |
|---|---|
| `cargo test --workspace` | PASS |
| `cargo test --workspace --all-features --locked` | PASS |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, anche con `--all-features` | PASS |
| `cargo clippy --all-targets --locked -- -D warnings` in `src-tauri` | PASS |
| `cargo test` in `src-tauri` | PASS, 180 passati, 8 ignorati |
| `npm test`, `npm run lint` | PASS, 273 test |
| `flussi_gui_cad_and_sioc…` con Chromium | PASS due volte da solo. FAIL una volta con altre suite in parallelo (attesa scaduta) |
| `cad_gui_t1_t2_t3…` con Chromium | FAIL, anche su HEAD pulito: non trova il pulsante «Verifica namespace» |
| `cargo test -- --include-ignored` in `xtask`, con `LINTRA_TEST_BIN` | PASS, 22 |
| `python3 -m unittest discover -s scripts/tests`, `scripts/check_workspace.py` | PASS |
| `generate_adi_schema.py` in confronto, `cargo fmt --check` | PASS |
| Benchmark su volumi reali, prove manuali su Windows 11, file ADI reali | NOT_RUN |

Nei due transcript desktop rigenerati cambiano solo le voci del catalogo, i
riferimenti allo schema che ne dipendono e la versione del bundle.

## CI remota del 23 dicembre 2026

Eseguita su `91570db`, che contiene ADI, SIOC, HOSPICE e COT. I commit delle singole task non
hanno una CI remota propria.

| Run | Linux | Windows |
|---|---|---|
| [`ci.yml` 51431632543](https://github.com/UraganoAngelina/lintra/actions/runs/51431632543), core con tutte le feature | PASS, 1207 | PASS, 1196 |
| Stesso run: byte JSONL uguali fra i due sistemi, database riaperto sull'altro | PASS | PASS |
| [`desktop.yml` 51431638704](https://github.com/UraganoAngelina/lintra/actions/runs/51431638704) | PASS, 183 | PASS, 179 |
| Installer Windows (NSIS), solo su richiesta | NOT_RUN | NOT_RUN |

Il primo giro, su `c158272`, è fallito su Windows (run
[51426826287](https://github.com/UraganoAngelina/lintra/actions/runs/51426826287)). Il test
`console_break_returns_130_and_never_publishes_cancelled_reports`, che si compila solo su
Windows, cercava ancora un testo inglese tradotto da questa task. Lo corregge `bff563a`, che
aggiorna anche due controlli negativi rimasti in inglese e quindi sempre superati. Il codice
del programma non è cambiato.

## Limiti

- Un progressivo usato nel 2026 e riutilizzato nel 2027 per un altro evento non viene segnalato.
- Per un trimestre del 2026 l'operatore deve scegliere a mano il candidato 2.
- La tabella ICD-10-IM ha licenza CC BY-NC-ND 4.0. L'autore ha autorizzato il push il
  23 dicembre 2026; la compatibilità con la licenza non è stata verificata.

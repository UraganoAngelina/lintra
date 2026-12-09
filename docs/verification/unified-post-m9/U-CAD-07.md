# U-CAD-07 — History read/diff e isolamento account

Data 9 dicembre 2026. Stato: **IN_REVIEW**.
Gate G-CADUI2 NOT_VERIFIED: chiude con questa task. Prerequisito U-CAD-06 DONE
(chiusura `a00d736`). Branch `work/U-CAD-07` da `integration` `a00d736`,
worktree `/home/alberto/Desktop/LINTRA/lintra-u-cad-07`.

Acceptance (prompt): «Query provenienza/snapshot senza dati bulk nel JS,
account scoping».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-07.md`; `MASTER_PLAN_UNIFICATO.md`
  riga U-CAD-07;
- [U-CAD-03](U-CAD-03.md) (archivio verificato con la chiave, namespace dal
  core), [U-CAD-05](U-CAD-05.md) (sezione «Storico»), [U-CAD-06](U-CAD-06.md)
  (audit dell'approvazione, regole delle destinazioni, spool privato);
- [HISTORY.md](../../migration/ipc-v1/HISTORY.md), sezione «Consultazione
  dello storico (U-CAD-07)»;
- codice: `PersistentContextRepository::{load_submission_page, load_snapshot,
  lookup_identity_occurrence, current_generation}`,
  `HistoricalAuditService`, `PreparedHistoricalAudit::write_diffs`,
  `build_join_key_from_components`, `KeyProtector::protect_key`,
  `CompiledPersistenceProfile`; `AuditSpool` e `allowed` di U-CAD-06.

## Decisioni dell'autore (9 dicembre 2026)

Domande poste prima dell'implementazione, perché il prompt non fissa la
forma del diff, il tipo di ricerca né il significato di «account scoping»:

1. **Diff** — «API core additiva»: il core confronta la revisione N con lo
   storico che la precede. Al renderer arrivano solo i conteggi; le righe
   si esportano con il dialogo nativo, come i file di audit
   dell'approvazione.
2. **Provenienza** — «Anche ricerca per record via dialogo nativo»:
   provenienza per revisione e ricerca di un record per chiave. I valori
   della chiave si scrivono in un dialogo nativo aperto da Rust, mai nel JS;
   la risposta porta solo revisione e invio.
3. **Account** — «Letture solo sull'archivio verificato»: ogni lettura passa
   dall'archivio verificato con la chiave (`archive_ref`) e dal namespace
   esatto; nessun percorso nel JS. La radice di dati per account resta a
   U-OPS-03.
4. **Windows** — «Dialogo Win32 ora, NOT_RUN»: template in memoria con
   `DialogBoxIndirectParamW`, verificato solo per tipi; build del crate reale
   ed esecuzione NOT_RUN.

## Cosa è stato fatto

**Core (additivo).**
- `HistoricalValidationService::history_namespace(schema_key, parameters)`
  risolve lo snapshot storico, lega il namespace dai soli parametri della
  linea (`bind_history_namespace`: un parametro in più o in meno è
  `InvalidBinding`), verifica l'audit del profilo e legge la generazione.
  Restituisce `HistoricalNamespaceRead {profile, namespace, generation}`.
  `session.rs` estrae `check_values`, `value` e `namespace_of`, che `bind`
  riusa senza cambiare comportamento.
- `HistoricalAuditService::for_profile` sceglie l'audit del profilo
  (invarianti d'identità quando `cross_run_audit` è vuoto, come CAD), ed è
  usato anche dalla run. `prepare_committed(snapshot)` rifà l'audit di una
  revisione già scritta: nel ciclo dello storico esige che la revisione N
  sia quella dell'archivio (stesso `SourceSubmission`, altrimenti
  `InconsistentHistory`), aggiorna le basi solo con revisioni precedenti e
  in `write_diffs` cerca le occorrenze con
  `lookup_identity_occurrence_before(ns, id, N)`. Il risultato coincide
  byte per byte con l'audit prodotto dall'approvazione di N.
- `historical_record_key_fields(profile, trace)` e
  `protect_historical_record_key(profile, namespace, trace, components,
  protector)`: campi e protezione della chiave di record di un tracciato. I
  valori scritti come nel file vengono riempiti con il fill dichiarato
  (RightPad/LeftPad; `Exact` solo a larghezza piena), passano da
  `is_missing` e `logical_value` come in validazione, poi da
  `build_join_key_from_components` e `protect_key` con lo scope
  `record_key`. Componente troppo lungo o in numero sbagliato:
  `HistoricalProjectionError::KeyComponent { index }`; tracciato senza
  chiave di record: `NotDeclared`.
- Porta: `lookup_identity_occurrence_before`, con default che fallisce
  chiuso (`StorageUnavailable`). SQLite: `OCCURRENCE_BEFORE_SQL`, piano
  `EXPLAIN QUERY PLAN` solo SEARCH (nessuna SCAN, nessun TEMP B-TREE),
  verifica di namespace e identità della riga letta. L'adapter in memoria
  usa il default.

**Desktop (Rust).** `src-tauri/src/history/read.rs`:
- `Preflight::line` lega la linea sull'archivio verificato ora (un altro
  `archive_ref` è `IPC_STALE_CONTEXT`) con `history_namespace`;
- revisioni a pagine di 128 (`load_submission_page`) con controllo di
  continuità e namespace, DTO di provenienza (invio, data, validatore,
  modo ed esito della validazione, stato, PROCEED, dati di riferimento,
  presenza e record per tracciato);
- diff su un worker (`lintra-history-diff`): uno alla volta, annullabile,
  scartato al cambio di archivio o di chiave e annullato alla chiusura. Le
  righe vanno nello spool `0700` (`AuditSpool` con fase
  `historical_revision`); al renderer arrivano conteggi e basi per
  tracciato;
- export nativo delle righe e del riepilogo con le regole dell'audit di
  U-CAD-06: niente archivio, spool, input, chiavi o documenti attestati
  dell'istanza, consenso per destinazioni condivise, sovrascrittura chiesta a
  parte, file atomici;
- ricerca di un record: dialogo nativo con un campo per componente
  (etichetta «Campo id (al più w caratteri)», lunghezza massima = larghezza),
  solo ASCII stampabile, generazione letta prima e dopo
  (`history_changed` se cambia). Risposta: revisione, invio, data e
  `current`;
- `native_picker.rs`: dialogo GTK (`gtk::Dialog`, griglia di etichette e
  campi, «Annulla»/«Cerca»); Win32 con template `DLGTEMPLATE` in memoria
  (`DialogBoxIndirectParamW`, `EM_LIMITTEXT`, `GetDlgItemTextW`);
- `history_namespace_parameters` aggiunge `namespace: bool` per parametro;
- `configuration.rs`: `history_read`, che protegge come destinazioni tutti
  gli input letti dall'istanza, le chiavi e i documenti attestati; `state.rs`
  instrada le sei operazioni; fuzz IPC con sei nuovi seed (55 operazioni).

**Client e GUI.** `ipc.ts`: sei client con decoder stretti (revisioni
consecutive dopo il cursore e non oltre la generazione, conteggi solo con
`ready`, ruoli dell'export in ordine, `current` legato alla generazione,
nessun campo in più). `History.tsx`: pannello «Consultazione dello storico»
con tabella delle revisioni, «Diff» per riga con polling dello stato e
«Annulla», conteggi, «Esporta righe…» e «Cerca record…» per tracciato. Le
letture inviano solo i parametri `namespace: true`. Testi in
`historical.ts`.

## Account scoping

Il prompt chiede «account scoping»; la ratifica di riferimento dice «dati
file su filesystem locale per-account». Per decisione dell'autore (3) la
radice per account resta a U-OPS-03. Qui l'isolamento è quello del dato:
- ogni lettura nomina l'archivio verificato ora con la sua chiave; un
  riferimento vecchio o di un altro archivio è `IPC_STALE_CONTEXT`, e il
  cambio di archivio scarta il diff;
- il namespace è legato dal core dai soli parametri della linea; un
  periodo o un parametro estraneo è `invalid_binding`;
- la stessa chiave di record in un altro namespace dello stesso archivio
  non si trova (`not_found` vale solo per quell'archivio e namespace);
- nessun percorso, record, valore di chiave o identità protetta raggiunge
  il renderer; le righe del diff escono solo nei file dell'export nativo.

## Criteri di accettazione

| Criterio | Evidenza | Esito |
| --- | --- | --- |
| Query di snapshot e provenienza | revisioni 1 e 2 con invio, stato, tracciati e conteggi, pagina vuota dopo l'ultima (`the_committed_history_is_listed_diffed_and_exported_without_bulk_data`); decoder e vista TS | PASS |
| Diff di una revisione approvata | conteggi uguali a quelli della preview, righe esportate identiche byte per byte al `.audit.jsonl` dell'approvazione (stesso test); nel core diff, conteggi e tracciati uguali all'approvazione per T1–T3 (`a_committed_revision_reads_back_the_exact_audit_of_its_approval`), revisione di un altro archivio `InconsistentHistory` (`a_committed_revision_must_be_the_one_the_archive_holds`) | PASS |
| Ricerca di un record | ultima occorrenza per trimestre, assenza, isolamento del namespace, componenti non validi (`a_typed_record_key_finds_its_last_occurrence_only_in_its_line`, `a_record_is_found_by_its_typed_key_in_its_line_only`); valore digitato senza fill completato come nel file, `right_pad` e `left_pad` con `preserve_width` (`a_typed_key_component_is_completed_with_the_declared_fill`) | PASS |
| Nessun dato bulk nel JS | nessun percorso (`no_path`) e nessun valore di chiave nelle risposte; righe solo nei file esportati; decoder che rifiutano campi in più | PASS |
| Account scoping (archivio verificato e namespace esatto) | `archive_ref` di un altro archivio `IPC_STALE_CONTEXT`, periodo `invalid_binding`, diff scartato al cambio di archivio (`reads_need_the_verified_archive_and_exactly_the_namespace`; `a_history_line_binds_exactly_its_namespace_parameters`) | PASS, con radice per account a U-OPS-03 |
| Destinazioni dell'export | archivio rifiutato senza scrivere, sovrascrittura chiesta (test del diff) | PASS |

## Verifiche

CI locale Linux con i comandi delle workflow (script
`~/.cache/lintra-u-cad-07-tmp/ci.zsh`, riepilogo `ci.summary`, log `ci-*.log`).
La build npm precede i passi desktop, così il binario incorpora la GUI di
questa task.

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1081, 1089 e 1081 test (1076, 1084 e 1076 prima della task), nessun fallimento, 8 ignorati preesistenti; ripetuti dopo il test del fill (`ci-core.zsh`, `ci-core.summary`) |
| Node: lint, test, build | PASS, 241/241 (232 prima della task) |
| desktop: fmt, test release | PASS, 147 test (143 prima della task), 4 ignorati preesistenti |
| desktop: Clippy `--all-targets -D warnings`, build release | PASS |
| `xtask verify-artifact`, smoke nativo Wayland | PASS |
| `verify_contract`, `verify_detail`, `verify_export`, `verify_lifecycle`, `verify_paging`, `verify_parity`, `verify_progress` | PASS |
| `verify_full_contract.py` | FAIL preesistente: stesso errore su `tests/cli_full.rs` già presente su `integration` (U-CAD-03…06); questa task non tocca quel file |
| `check_unified_plan.py`, `check_workspace.py`, unittest degli script, `git diff --check a00d736` | PASS |
| Win32 del dialogo della chiave (crate di prova, `x86_64-pc-windows-gnu`): check e Clippy `-D warnings` | PASS (solo tipi) |
| CI remota | NOT_RUN (nessun push) |
| Windows (build del crate reale, esecuzione) | NOT_RUN, per decisione dell'autore |

Node con il binario ufficiale 26.13.0 in `~/.cache/lintra-node-26.13.0`
(il `nodejs` di sistema non si avvia), come per U-CAD-06.

## Test di mutazione

Ogni mutazione è stata applicata, il test ha fallito (in esecuzione, non in
compilazione: controllato nei log) e il file è stato ripristinato byte per
byte (hash verificato). Script `~/.cache/lintra-u-cad-07-tmp/mutate.py`,
riepilogo `mutation.summary`, log `mutation-<n>.log`.

| # | Mutazione | Test che fallisce |
| --- | --- | --- |
| 1 | audit di una revisione senza controllo dell'invio dell'archivio | `a_committed_revision_must_be_the_one_the_archive_holds` |
| 2 | occorrenza più recente invece di quella precedente a N | `a_committed_revision_reads_back_the_exact_audit_of_its_approval` |
| 3 | linea che accetta parametri oltre il namespace | `a_history_line_binds_exactly_its_namespace_parameters` |
| 4 | componente `right_pad` senza fill | `a_typed_key_component_is_completed_with_the_declared_fill` |
| 5 | occorrenza «prima di N» che include N | test SQLite della porta |
| 6 | diff di una revisione oltre la generazione | `the_committed_history_is_listed_diffed_and_exported_without_bulk_data` |
| 7 | lettura su un archivio diverso da quello verificato | `reads_need_the_verified_archive_and_exactly_the_namespace` |
| 8 | righe del diff esportate dentro l'archivio | `the_committed_history_is_listed_…` |
| 9 | componente non ASCII accettato | `a_record_is_found_by_its_typed_key_in_its_line_only` |
| 10 | periodo marcato come parametro della linea | `configuration::` |
| 11 | decoder TS: revisioni non consecutive | `history-read.test.mjs` |
| 12 | decoder TS: `current` slegato dalla generazione | `history-read.test.mjs` |
| 13 | decoder TS: conteggi su un diff in corso | `history-read.test.mjs` |
| 14 | decoder TS: `published` con un solo file | `history-read.test.mjs` |
| 15 | GUI: periodo richiesto per leggere la linea | `history-view.test.mjs` |
| 16 | GUI: export offerto prima che il diff sia pronto | `history-view.test.mjs` |
| 17 | componente `left_pad` senza fill | `a_typed_key_component_is_completed_with_the_declared_fill` |

Al primo giro la mutazione 4 è sopravvissuta: i campi chiave CAD sono
`exact` e il caso «senza fill» del test CAD era vacuo. Ho aggiunto
`a_typed_key_component_is_completed_with_the_declared_fill` (schema storico
sintetico con `right_pad`/`left_pad` e `preserve_width`) e la mutazione 17
per l'altro ramo; il commento del test CAD ora lo dice.

## Limiti

- Windows: dialogo della chiave Win32 verificato solo per tipi in un crate
  di prova (`~/.cache/lintra-u-cad-07-tmp/wincheck`, `windows` 0.62.2 con
  le stesse feature, `cargo +1.99.1 check --target x86_64-pc-windows-gnu`
  e Clippy `-D warnings`: exit 0). Build del crate reale ed esecuzione su
  Windows NOT_RUN, come deciso dall'autore.
- Il dialogo GTK non ha un test automatico (serve un display); il percorso
  della ricerca è coperto con un dialogo finto. Smoke nativo solo
  all'avvio.
- La radice di dati per account è fuori scope (U-OPS-03).
- Il diff costa quanto l'audit dell'approvazione (proporzionale allo
  snapshot e allo storico): gira su un worker, annullabile, uno alla volta.
- L'export copia i due file sul thread della GUI
  (commento `shortcut:` in `read.rs`): file dell'ordine dell'audit di una
  revisione; da spostare su un worker se gli snapshot crescono molto.
- L'adapter persistente in memoria non implementa
  `lookup_identity_occurrence_before` (fallisce chiuso): il desktop usa solo
  SQLite.

## Prossima task

U-CAD-08 (End-to-end T1/T2/T3 cross-OS), dopo review e integrazione di
questa task.

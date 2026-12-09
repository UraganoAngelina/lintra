# U-CAD-07 — History read/diff e isolamento account

Data 9 dicembre 2026. Stato: **DONE** (review Codex round 2 APPROVED su
`10dce03`, integrazione autorizzata il 9 dicembre).
Gate G-CADUI2 NOT_VERIFIED: con questa task tutte le sue task sono DONE, ma
la qualifica del gate resta una decisione dell'autore. Prerequisito U-CAD-06 DONE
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
| Destinazioni dell'export | archivio rifiutato senza scrivere, sovrascrittura chiesta (test del diff); input letto e poi rinominato, anche via hard link e dopo una run successiva, rifiutato prima di ogni consenso (`a_file_read_by_a_run_is_never_a_diff_destination_after_a_rename`) | PASS |
| Dati mostrati legati alla linea | diff e revisioni di un'altra linea né mostrati né esportabili (`history-view.test.mjs`, prova browser del vero hook) | PASS |
| Pagina coerente con la generazione | commit fra legame e lettura fuori dalla pagina (`a_commit_between_binding_and_listing_stays_out_of_the_page`) | PASS |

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

## Rework dopo la review Codex 1

Rapporto `lintra-review-handoffs/U-CAD-07-CODEX-REVIEW.md` (CHANGES_REQUESTED
su `2c59990`). Tutti e tre i rilievi sono fondati: li ho riprodotti con i
probe del revisore prima di correggerli.

**R1-01 (MAJOR), export su un input rinominato.** `Jobs::input_paths`
riduceva gli input ai percorsi e `history_read` li ricatturava al momento
dell'export: un input rinominato, con un altro file al suo vecchio percorso,
non era più protetto. Ora:
- `Job` cattura un `ProtectedInput` per ogni input quando la run parte;
- quando una run viene sostituita, le identità lette (cattura alla partenza
  e input del suo report, catturati alla pubblicazione) passano in
  `Jobs::read`, che dura quanto l'istanza;
- `Jobs::read_inputs` restituisce queste identità più quelle della run
  corrente, e `history_read` le usa senza ricatturarle. Si ricatturano solo
  i file scelti e non ancora letti (input della run storica e del piano).

Test `a_file_read_by_a_run_is_never_a_diff_destination_after_a_rename`:
`O.dat` rinominato, un altro file al suo percorso, il documento rinominato e
un suo hard link rifiutati con `destination_not_allowed` prima di ogni
consenso, byte invariati. La prova si ripete dopo l'approvazione di T3, che
legge il nuovo `O.dat`: a quel punto il file rinominato è protetto solo dalle
identità conservate.

**R1-02 (MAJOR), diff di un'altra linea.** Il diff ora porta la linea per
cui è stato chiesto (`diffLine`, la chiave della linea come per lo storico).
Il pannello mostra revisioni e diff, ed esporta, solo se la loro linea è
quella selezionata (`lineKeyOf`). Un cambio di schema o di un parametro del
namespace scarta il diff e annulla in Rust quello ancora in calcolo; il
polling si ferma con lui. Una risposta arrivata in ritardo per la linea
precedente resta nel modello ma non viene mostrata né esportata.

Test: `reads of another line are neither shown nor exportable` in
`history-view.test.mjs` (namespace, schema e archivio diversi; storico vuoto
del nuovo namespace senza il diff del precedente). Prova del vero hook
`useHistory` in Chromium headless con IPC finto e dati sintetici
(`~/.cache/lintra-u-cad-07-tmp/browser-r1-02/probe.tsx`, esito in
`result.txt`):
- diff pronto di 501, poi 502 digitato e letto: nessun diff né export;
- diff di 501 ancora in calcolo quando si digita 502:
  `history_read_diff_cancel` inviato, nessuna ripubblicazione dopo 1 s;
- stato del diff che risponde dopo il cambio a 502: non mostrato né
  esportabile.

**R1-03 (MINOR), pagina oltre la generazione.** La pagina si legge su una
vista successiva al legame della linea. Le revisioni approvate non cambiano,
cresce solo la generazione (in SQLite l'unico `UPDATE` è quello della
generazione del namespace). Quindi `snapshots` si ferma alla generazione che
riporta e `next` vale `null` se la pagina è stata tagliata: la risposta è lo
storico com'era a quella generazione e rispetta il contratto, senza nuovi
codici. Test `a_commit_between_binding_and_listing_stays_out_of_the_page`
(lo scenario del revisore): generazione 2 con le revisioni 1 e 2; la lettura
successiva vede la generazione 3 e T3.

Mutazioni del rework (`~/.cache/lintra-u-cad-07-tmp/mutate-r1.py`,
`mutation-r1.summary`, log `mutation-r1-*.log`), tutte intercettate da
un'asserzione in esecuzione:

| Mutazione | Test che fallisce |
| --- | --- |
| export con gli input ricatturati dai percorsi | `a_file_read_by_a_run_is_never_a_diff_destination_after_a_rename` |
| identità delle run sostituite non conservate | stesso test, dopo T3 |
| pagina non fermata alla generazione | `a_commit_between_binding_and_listing_stays_out_of_the_page` |
| diff mostrato per qualunque linea | `history-view.test.mjs` |
| storico mostrato per qualunque linea | `history-view.test.mjs` |

CI locale ripetuta sul sorgente del rework (`~/.cache/lintra-u-cad-07-tmp/ci3.zsh`,
riepilogo `ci3.summary`, log `ci3-*.log`), tutti i passi delle workflow:
core 1081/1089/1081 (invariato: il rework non tocca il core), desktop 149
test (+2) con 4 ignorati preesistenti, Node 242/242 (+1); fmt, Clippy,
build, `verify-artifact`, smoke Wayland, verificatori, piano, workspace,
unittest e `git diff --check a00d736` exit 0. `verify_full_contract.py`
resta FAIL per lo stesso motivo preesistente (`tests/cli_full.rs`). CI
remota e Windows NOT_RUN.

## Chiusura

Review Codex in due round (`lintra-review-handoffs/U-CAD-07-CODEX-REVIEW.md`):
- round 1 su `2c59990`: CHANGES_REQUESTED, R1-01 e R1-02 (MAJOR), R1-03
  (MINOR);
- round 2 su `10dce03`: **APPROVED**, tutti e tre chiusi, nessun BLOCKER,
  MAJOR o MINOR aperto.

Verifiche indipendenti di Codex al round 2: harness dei moduli nativi
`--lib` 124 PASS; i due probe Rust del round 1 ora PASS (input rinominato
rifiutato prima del consenso con byte invariati; pagina coerente con la
generazione 2 dopo il commit di T3, accettata dal vero decoder TS); Node
60/60; vero hook React in Chromium con IPC sintetico (diff pronto, in corso,
risposta tardiva al cambio 501→502, namespace svuotato) PASS;
`verify_contract.py`, `check_unified_plan.py`, `git diff --check` PASS. Le
verifiche del core del round 1 (14 test CAD, 15 di audit) sono riusate:
core, test, manifest e lock non cambiano nel rework.

Integrazione autorizzata il 9 dicembre: fast-forward di `integration` da
`a00d736` a `10dce03`, nessun push. Restano NOT_RUN CI remota, Windows
(build reale ed esecuzione, compreso il dialogo Win32), riproducibilità e
processo Tauri interattivo con dialoghi GTK/Win32 reali.
`verify_full_contract.py` resta FAIL preesistente (`tests/cli_full.rs`,
identico alla base). Rischi residui: export sul thread della GUI
(`shortcut:` in `read.rs`) senza prova di carico; esclusione della chiave di
U-CAD-03 ancora per percorso (il file viene solo letto); destinazioni
condivise provate solo su cartelle locali; adapter in memoria che fallisce
chiuso su `lookup_identity_occurrence_before`; radice per account a U-OPS-03.

## Prossima task

U-CAD-08 (End-to-end T1/T2/T3 cross-OS, G-CADUI3; dipende da U-CAD-07, ora
DONE).

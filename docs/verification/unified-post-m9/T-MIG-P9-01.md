# T-MIG-P9-01 — Scorecard parità firmata

Data 3–4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1
CHANGES_REQUESTED (R1 MAJOR, evidenze `.txt`/`.log` ignorate), round 2
**APPROVED** su `2115027` (`lintra-review-handoffs/T-MIG-P9-01-CODEX-REVIEW.md`),
limitatamente alla scorecard e firma LocalOnly nei termini di questo dossier.
Integrazione per fast-forward di `integration` a `2115027`, senza push.
G-MIG-9 resta NOT_VERIFIED. Prerequisito
T-MIG-P8-08 DONE (G-MIG-8 PASS, integrato in `24bda7f`). Branch
`work/T-MIG-P9-01` da `integration` `24bda7f`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p9-01`.

**Codice valutato:** `2edfe801ff42b017576cebf57bcffb06daf0bdb5`. `integration`
`24bda7f` ha gli stessi file di prodotto (dopo `2edfe80` solo documentazione),
quindi la CI di `2edfe80` vale per questo albero.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P9-01.md` («Signoff parità
LocalOnly + evidenza Full obbligatoria separata P9-08»; nota: niente
distribuzione ai colleghi senza CAD UI, SIOC cross-run, durabilità e backup);
`FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` riga T-MIG-P9-01;
`MIGRATION_SCOPE_PARITY.md` (matrice di scope e criteri vincolanti di
parità, da cui vengono **tutte** le righe sotto: non ne aggiungo); dossier
T-MIG-P5-08 (matrice di parità configurazione/worker), G-MIG-6, T-MIG-P7-09
(scorecard Full), G-MIG-7/T-MIG-P7-08, G-MIG-8. Il `TASK_PROMPTS/T-MIG-P9-01.md`
originale non è nel kit.

## Preflight

- Nessun documento canonico fissa il formato della «scorecard parità»: la
  scorecard è la matrice di `MIGRATION_SCOPE_PARITY.md` con, per ogni riga,
  la prova sullo SHA attuale e l'esito LocalOnly.
- Full ha una prova separata obbligatoria (T-MIG-P9-08, signoff Full). Qui
  Full è solo riportato con la sua evidenza (P7-09 su `783473c` e i test
  Full della CI di `2edfe80`), senza firma.
- Nessuna modifica di codice: la task produce scorecard, evidenze e firma.

## Prove usate

| Prova | SHA / binario | Esito |
|---|---|---|
| [Desktop 47133317441](https://github.com/UraganoAngelina/lintra/actions/runs/47133317441): test Rust del bridge desktop e test Node del frontend, Linux e Windows MSVC (Windows Server, non Windows 11) | `2edfe80` | Linux 99 passati/4 ignorati, Windows 97/3 (test `cfg(unix)`); Node 207/207 su ciascun OS ([righe](T-MIG-P9-01-evidence/desktop-47133317441-tests.txt)) |
| [CI 47133309429](https://github.com/UraganoAngelina/lintra/actions/runs/47133309429): core/CLI, golden, confronto byte JSONL Linux/Windows | `2edfe80` | success ([righe di gate](T-MIG-P8-08-evidence/ci/ci-47133309429-gate-lines.txt)) |
| Catture native CachyOS/Hyprland (WebKitGTK), `native_capture.py` sugli scenari LocalOnly, risultati, Informazioni e iniezione | eseguibile di `2edfe80` `e280c8a2…` | PASS: 80/80 scenari, collector a 0 connessioni, export JSONL e XLSX verificati, chiusura durante la run con exit 0 ([campagna nativa](#campagna-nativa-linux)) |
| Windows 11 VM (WebView2) | eseguibili precedenti: P5-08 `3057a02` (17 flussi), G-MIG-6 `3b21cce` (risultati 10/10), G-MIG-7 `51d56d9`, P8-04 installer rc.3/rc.4, P8-07 artefatti di `5021446` | PASS sui rispettivi SHA; **nessuna prova Windows 11 su `2edfe80`** (decisione dell'autore, G-MIG-8 limite 1) |
| Scorecard Full T-MIG-P7-09 | `783473c` | PASS Linux e Windows 11 |

Dopo `783473c` il prodotto desktop cambia solo in: cartelle per account su
Windows (`main.rs`, P8-04), banco prestazionale di test (`state/perf.rs`),
calamine/zip ed errore XLSX in `Box` (P8-08). Il frontend React
(`apps/lintra-desktop/src`) non cambia.

## Scorecard

Esiti: **PASS** = prova sullo SHA attuale; **PASS con limite** = prova sullo SHA
attuale con un buco dichiarato; **FUORI** = la riga non è dichiarata in questa
firma (task o gate successivi).

### Matrice di scope (`MIGRATION_SCOPE_PARITY.md`)

| # | Capacità | Prova LocalOnly su `2edfe80` | Esito LocalOnly | Full |
|---|---|---|---|---|
| 1 | Catalogo flow/version/trace e bundle | `configuration::catalog_is_paged_in_acquisition_order_with_real_provenance_and_no_paths`, `state::tests::catalog_boundary_checks_dtos_before_acquisition_and_preserves_native_selection`; Node «catalog requires an explicit version»; nativo `keyboard-selection-*` | PASS | P7-09, P9-08 |
| 2 | Input singolo e preview | `configuration::native_choice_returns_only_probe_counters_and_rejects_old_plan_before_picker`, `selected_snapshot_hash_and_descriptors_survive_external_change_but_old_refs_expire`; nativo `keyboard-input-partial`, `-whole`, `-cancel`, `-cancel-reopen` | PASS | P7-09, P9-08 |
| 3 | LocalOnly: adapter = invocazione diretta Rust | `jobs::tests::actual_local_worker_retains_terminal_report_identity_and_matches_core_jsonl`; `golden_parity::local_only_goldens_match_through_worker_results_detail_and_export` (golden byte per byte); confronto byte JSONL Linux/Windows in CI | PASS | — |
| 4 | Full multi-tracciato | Fuori dalla firma LocalOnly. Sulla CI di `2edfe80` passano `full_worker_matches_direct_service_outcome_summary_and_canonical_jsonl`, `full_sioc_referential_goldens_match_…`, `full_cross_trace_detail_matches_…` | — | P7-09 PASS (`783473c`); firma in **P9-08** |
| 5 | Parametri Full | idem | — | P9-08 |
| 6 | Due passate e progresso, annullamento | `jobs::tests::cancel_is_idempotent_and_service_completion_is_not_terminal`, `cancellation_after_final_checkpoint_preserves_completed_report`, `progress::tests::*`; nativo `keyboard-run-interrupt-offered`, `-run-cancelled`, `-run-cancelled-previous-report` | PASS | P7-09 |
| 7 | Risultati e cinque filtri AND | `results::tests::filtered_queries_are_exact_and_combinable_and_built_off_the_main_thread`, `unfiltered_query_reuses_publication_index_…`, `one_million_diagnostics_stay_in_rust_and_pages_stay_bounded`; golden: ogni filtro esatto contato dalle righe oracolo; nativo `results-grid-*`, `results-filter-*` | PASS | P7-09 |
| 8 | Dettaglio, guida campi e domini | `results::detail::tests::*` (9 test, fra cui `unverified_reference_evidence_is_never_an_empty_valid_domain`); nativo `results-detail-*`, `results-guide-*`, `results-domain-*`, `results-reference-*` | PASS | P7-09 |
| 9 | Export JSONL/CSV/XLSX e summary | `exports::tests::local_only_and_full_reports_export_canonical_files_through_the_bridge`, `export_handles_are_bound_to_the_published_report_and_consumed_once`, `inputs_behind_unreachable_aliases_are_never_overwritten`; golden XLSX cella per cella; nativo `results-export-*`. Destinazione condivisa: il percorso desktop chiede conferma nativa e usa la policy Rust di U-OPS-04 (provata su Linux e su SMB Windows in U-OPS-04); il frontend mostra i contatori della ricevuta (test Node) | PASS con limite: **nessuna prova desktop nativa su una cartella condivisa reale** | P7-09 |
| 10 | Soft budget | `jobs::budget_lifecycle::*` (10 test, fra cui `hard_failures_are_technical_and_no_decision_can_bypass_them`), `budget::tests::*`; nativo `keyboard-budget-*` (avviso, procedi, annulla, Esc, non valido, corretto, rimosso) | PASS | — |
| 11 | Namespace, Unknown, Partial | `jobs::tests::truncated_service_output_is_partial_and_has_no_published_report`, `terminal_survives_poisoned_progress_and_cancelled_service_never_publishes`; Node «truncated and partial outcomes are never presented as conformity»; nativo `results-reference-degraded` | PASS | P7-09 |
| 12 | SIOC D11 cross-run nella UI | U-NORM-04 WAITING_INTEGRATION; nessuna UI cross-run nella desktop | FUORI | — |
| 13 | CAD83/C1/L1 e storico | U-UI-02, U-CAD-01..09 NOT_STARTED | FUORI | — |
| 14 | Setup dati per account | Linux: configurazione XDG per utente; Windows: `%LOCALAPPDATA%\Lintra` (`account_directory_tests::windows_account_data_stays_under_local_app_data_lintra`), due account in P8-04 su Windows 11 (eseguibile precedente). U-OPS-03 WAITING_INTEGRATION | PASS con limite (G-MIG-8); U-OPS-03 aperta | — |
| 15 | Backup/restore e recovery | Non applicabile alla prima distribuzione per decisione dell'autore (G-MIG-8); BACKUP-B, G-DUR, U-OPS-06/08 aperti | FUORI | — |
| 16 | Installer, update, uninstall | G-MIG-8 PASS con limiti | PASS con limite (G-MIG-8) | — |

### Criteri vincolanti

| Criterio | Prova su `2edfe80` | Esito |
|---|---|---|
| Esito e completezza su due assi; annullato, troncato, report fallito mai «completato» | righe 6 e 11; `jobs::tests::full_cancel_in_each_pass_and_input_failure_never_publish_or_complete` | PASS |
| Errore tecnico distinto da violazione | `ipc::tests::all_error_codes_keep_protocol_and_technical_categories_separate`, `budget_lifecycle::hard_failures_are_technical_…` | PASS |
| Run/report ID: niente eventi tardivi, un solo run attivo | `state::lifecycle::concurrent_starts_reserve_one_run_and_every_other_start_is_refused`, `requests_of_a_previous_run_are_stale_and_never_reach_the_current_one`, `cancel_against_completion_has_one_real_terminal_and_keeps_the_previous_report`, `results::tests::queries_are_bound_to_the_published_run` | PASS |
| Filtri, paging e report restano in Rust; ordine canonico | riga 7; `one_million_diagnostics_stay_in_rust_…`; golden in ordine | PASS |
| Informazioni: versioni, provenienza, licenze | test Node «about returns bounded provenance of the published run» e «local fonts and OFL license retain source bytes and attribution»; nativo `keyboard-informazioni-*` | PASS |
| Responsive, tastiera, focus | nativo 640×480, 1024×768, 1366×768, work area, temi chiaro/scuro, percorsi solo da tastiera | PASS su Linux; Windows 11 sugli SHA precedenti |
| Sicurezza del contenuto (non è una riga di parità, ma è il gate G-MIG-7) | nativo `injection-*` con collector a 0 connessioni | PASS |

## Campagna nativa Linux

Eseguibile `e280c8a2867d1275f1946dc501246ecbcc596f6307bf4b36757e75019fcd8e8f`,
build release locale del worktree P8-08 (`1d4ad8a`, stessi file di prodotto di
`2edfe80`), file datato 3/12/2026 15:56 e non modificato dopo. CachyOS,
Hyprland 0.57.2, WebKitGTK. Script `apps/lintra-desktop/tests/native_capture.py`
del commit valutato, senza modifiche. Evidenze in
[`T-MIG-P9-01-evidence/native/`](T-MIG-P9-01-evidence/native/).

La campagna completa non è arrivata in fondo in un solo run, quindi è
composta da quattro run sullo stesso eseguibile:

| Run | Cosa copre | Esito |
|---|---|---|
| `attempt1` (3/12, 17:55) | scenari 0–67 di `SCENARIOS`: Analisi, tastiera, budget, annullamento, Informazioni, risultati, filtri, dettaglio, guida, domini, riferimenti, iniezione, export, `results-full` | 68 catture, poi exit 1 sul dialogo nativo del file allo scenario 68 (`native dialog did not accept the file`, [log](T-MIG-P9-01-evidence/native/attempt1.log)). Nessuna ricevuta: il run è morto prima dei controlli finali. Hash in [`attempt1.sha256`](T-MIG-P9-01-evidence/native/attempt1.sha256) |
| `rest` (4/12) | `LINTRA_CAPTURE_ONLY` sugli scenari 68–79 (`results-full-detail-context-workarea`, `results-full-export`, `keyboard-informazioni-report`, `full-*`) più i baseline `analisi-*` delle stesse dimensioni | exit 0, `NATIVE_SHELL_CAPTURE_DONE`, [ricevuta](T-MIG-P9-01-evidence/native/rest/receipt.json) con `binary_sha256` = `e280c8a2…`; XLSX Full `rf.xlsx` riletto cella per cella |
| `checks` (4/12) | `LINTRA_CAPTURE_ONLY=injection-,results-export-1366x768`: ripete i controlli finali che `attempt1` non ha eseguito | exit 0, [ricevuta](T-MIG-P9-01-evidence/native/checks/receipt.json): collector loopback a **0 connessioni**, `r.jsonl` e summary scritti dal flusso desktop |
| `close` (4/12) | `close_during_run()` dello stesso script, chiamata da [`close_only.py`](T-MIG-P9-01-evidence/native/close_only.py) perché lo script la esegue solo nel run completo | exit 0: finestra chiusa dal compositor con una run da 245 MB attiva, processo uscito con codice 0 in 0,02 s, spool presente prima e assente dopo ([risultato](T-MIG-P9-01-evidence/native/close/close-during-run.json)) |

Un secondo tentativo completo del 3/12 (`native-attempt2`, fermo allo
scenario 37 sullo stesso dialogo) non è usato: copre solo scenari già in
`attempt1`. I successivi tentativi a blocchi sono falliti perché la sessione
Hyprland è terminata (socket non raggiungibile), senza catture.

Controlli rifatti offline su `attempt1` con la regola di `main()`: ogni
scenario con tasti differisce dal baseline `analisi-*` della stessa
dimensione (68/68). Tre coppie hanno immagini identiche
(`budget-annulla`/`budget-escape`, `budget-invalid-removed`/`run-unconfigured`,
`results-domain`/`results-guide-context`): sono stati finali uguali per
costruzione e compaiono identiche anche nelle ricevute accettate di P5-05,
P5-08, P6-01 e P6-06.

Non rieseguiti qui: gli scenari a scala 2 e di work area con monitor dedicato
(`SCALED_SCENARIOS`, `WORKAREA_SCENARIOS`, ultima prova in P7-06). Il frontend
non cambia dopo `783473c`.

## Firma

Firmo la parità **LocalOnly** di Lintra desktop rispetto alla matrice di
`MIGRATION_SCOPE_PARITY.md` sul codice `2edfe801ff42b017576cebf57bcffb06daf0bdb5`,
con gli esiti della scorecard: righe 1–3, 6–8, 10, 11 PASS; righe 9, 14, 16
PASS con i limiti scritti; righe 12, 13, 15 fuori dalla firma; righe 4 e 5
(Full) rimandate al signoff umano di T-MIG-P9-08.

- Firmatario: Claude Code, sviluppatore principale, 4 dicembre 2026.
- Valida dopo la review positiva di Codex e l'integrazione autorizzata.
- Non autorizza la distribuzione ai colleghi (vedi sotto).

## Review Codex, round 1

R1 (MAJOR, accolto): cinque file di evidenza non erano nel commit `4c454a2`
perché `.gitignore` esclude `*.txt` e `*.log`:
`desktop-47133317441-tests.txt`, `native/attempt1.log`, `native/rest.log`,
`native/checks.log`, `native/close.log`. Il mio controllo dei link leggeva il
filesystem, dove i file c'erano. Correzione: aggiunti con `git add -f` solo
quei cinque percorsi, come già fatto per i `.txt` di P8-08; `.gitignore` non
cambia. I link sono ora controllati su `git archive` del commit in una
cartella vuota, che non vede i file ignorati del worktree. Nessun'altra
modifica a scorecard, catture o firma.

## Cosa NON è cambiato

Nessun file di prodotto, test, workflow o script del repository: solo questo
dossier e le evidenze, fra cui il driver `close_only.py`, che importa
`native_capture.py` senza modificarlo.

## Cosa NON dichiara questa scorecard

- Firma Full: è T-MIG-P9-08.
- Distribuzione ai colleghi: richiede ancora CAD UI (G-CADUI3), SIOC cross-run
  (G-SIOC1), durabilità (G-DUR), backup e G-REL.
- Prova Windows 11 su `2edfe80`.
- Export desktop su una cartella condivisa reale.

## Rischi residui

- Le prove Windows 11 sono su eseguibili precedenti; su `2edfe80` c'è solo
  Windows Server in CI.
- Export desktop su destinazione condivisa provato solo con dialoghi simulati
  e con la policy Rust, non su una condivisione reale.
- Campagna nativa in quattro run: le 68 catture di `attempt1` non hanno
  ricevuta propria; i loro controlli finali (collector, export, chiusura)
  sono rifatti nei run `checks` e `close`.
- Righe 12, 13 e 15 fuori: la parità con le funzioni CAD/SIOC/backup non è
  dichiarata.

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P9-02 (rollback
e coesistenza) e T-MIG-P9-08 (signoff Full), entrambe dipendono da P9-01.

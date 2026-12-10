# U-CAD-08 — End-to-end T1/T2/T3 cross-OS

Data 10 dicembre 2026. Stato: **IN_REVIEW** (riconsegna a Codex dopo il round 1).
Gate G-CADUI3 NOT_VERIFIED: si chiude con U-CAD-09. Prerequisito U-CAD-07
DONE (chiusura `fadfc0a`). Branch `work/U-CAD-08` da `integration`
`fadfc0a`, worktree `/home/alberto/Desktop/LINTRA/lintra-u-cad-08`.

Acceptance (prompt): «2 namespace, annullamenti L1, C1, report, errori,
restart, no UI fittizia».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-08.md`;
  `MASTER_PLAN_UNIFICATO.md` §2 punto 3, §6 punto 7, §7 (G-CADUI0..3:
  «T1/T2/T3 storico dalla nuova GUI, preview/review/approve CAS, due
  namespace, cancel/Unknown/Partial»), riga U-CAD-08 di §8;
- ratifiche C1 (`ADR-HISTORY-EXISTENCE-001-C1-ratification.md`) e L1
  (`ADR-HISTORY-EXISTENCE-001-L1-ratification.md`, `DECISIONS.md`);
- dossier [U-CAD-01](U-CAD-01.md) (scope e funzioni library) …
  [U-CAD-07](U-CAD-07.md); `docs/verification/T-CAD-12-runtime-implementation.md`
  (golden T1/T2/T3 del core);
- codice: `AppState::handle` (`state.rs`), `history/{preflight,origins,run,approval,read}.rs`,
  `src/ipc.ts`, `src/History.tsx`; test del core `tests/cad_history_runtime.rs`;
- workflow `.github/workflows/ci.yml` e `desktop.yml`.

## Cosa mancava

Fino a U-CAD-07 ogni operazione storica era provata da sola, quasi sempre
con lo schema sintetico `HISTORY-SYNTHETIC`. Il profilo CAD83 operativo era
usato nell'app solo per la politica dei dati di riferimento, senza dataset,
quindi mai con un candidato approvabile. Le risposte che i decoder della
GUI accettano erano scritte a mano nei test Node. Il delta di U-CAD-08 è un
percorso unico, sul profilo vero, che passa dallo stesso ingresso IPC della
GUI, e il controllo dei decoder TypeScript sulle risposte reali.

## Cosa è stato fatto

Nessun file di prodotto cambia: la task aggiunge test, fixture e
documentazione.

**Test end-to-end** `apps/lintra-desktop/src-tauri/src/state/cad_e2e.rs`,
`cad83_t1_t2_t3_two_namespaces_through_the_real_ipc`:
- ogni passo è un frame JSON come quello del client (`src/ipc.ts`) mandato a
  `AppState::handle`, l'ingresso del comando Tauri `lintra_ipc`;
- i dialoghi nativi (chiave, archivio, input, documento d'origine, conferme,
  salvataggio, chiave del record) li risponde un operatore scriptato che
  controlla anche l'ordine e il titolo di ogni dialogo;
- bundle esterno come lo installerebbe un operatore: `flow.json` del profilo
  `CAD/2024-06.runtime-candidate.1` e i suoi due dataset sotto
  `reference-data/data/`, politica `strict`;
- archivio SQLite e chiave sintetica creati dalla fixture di U-CAD-03.

Scenario (record sintetici di `tests/support/cad83_records.rs`):

| Passo | Atteso | Verificato |
| --- | --- | --- |
| 501 T1 completo | `completed_valid`, `complete`, approvabile | approvato, revisione 1, quattro file (report, riepilogo `VALID`, audit, riepilogo audit) |
| 502 T1 con sola rivalutazione | Unknown: `partial`, evento fra le origini mancanti, non approvabile | nessuna decisione, nessun `E_CAD_INITIAL_EVALUATION_REQUIRED` nel report |
| C1: origine attestata (documento, hash, conferma nativa), stesso file | `completed_invalid`, non approvabile | report con il solo `E_CAD_INITIAL_EVALUATION_REQUIRED` (`results_overview`) |
| 502 T1 corretto | approvabile nel suo namespace | revisione 1 di 502 |
| 501 T2, tracciati presenti senza record | annulla l'iniziale (L1, CAD04/05) | approvato, revisione 2; diff con 3 `disappeared` |
| 501 T3 con sola rivalutazione | l'iniziale annullata non è un testimone: Unknown, poi violazione dopo l'origine C1 | `partial` senza violazione; dopo l'attestazione `completed_invalid` con `E_CAD_INITIAL_EVALUATION_REQUIRED` |
| 501 T3 completo, abbandonato | nessuna scrittura | `decision: abandoned`, storico 501 ancora 1–2 |
| chiusura e riavvio sullo stesso archivio | stato persistente, riferimenti vecchi non validi | chiave sbagliata `key_mismatch`; vecchio `archive_ref` `IPC_STALE_CONTEXT`; storico 501 = T1, T2 e 502 = T1-502; attestazione non approvata scomparsa |
| 501 T3 completo dopo il riavvio | nuova iniziale valida | approvato, revisione 3 |
| 501 T1 ripresentato | replay, nessun nuovo commit | `submission_already_approved`, storico invariato |
| diff della revisione 2 ed export | righe uguali all'audit dell'approvazione | file esportato identico byte per byte a `501-T2.jsonl.audit.jsonl` |
| ricerca del record demografico (chiave `1.1`, `1.23` nel dialogo) | ultima occorrenza nella sola linea | 501 → revisione 3 (T3), 502 → revisione 1 (T1-502) |

Alla fine il test controlla che nessun frame contenga il percorso della
cartella di prova, il valore dell'evento o l'identificativo del soggetto.

**Trascrizione e GUI.** I 156 frame della sessione (richiesta e risposta;
lo stato della run e del diff è interrogato a ciclo, ma si registra solo la
risposta che chiude l'attesa) sono in
`apps/lintra-desktop/tests/cad-e2e-transcript.json`. Riferimenti casuali,
nonce e fingerprint (esadecimali di 32 o 64 cifre) diventano segnaposto
numerati, sempre uguali per lo stesso valore; gli istanti RFC 3339 un
istante fisso. Il test Rust confronta la sessione con il file
(`LINTRA_UPDATE_GOLDEN=1` lo riscrive, la convenzione di
`tests/support/golden.rs`). `tests/cad-e2e.test.mjs` ripete i frame con le
funzioni del client della GUI: ogni chiamata deve mandare esattamente il
payload registrato e il suo decoder deve restituire la risposta del backend
(o l'errore registrato). Lo stesso schema di `ipc-vectors.json`, condiviso da
`state.rs` e `ipc.test.mjs`, esteso a tutto il flusso CAD.

**Fixture condivisa.** I generatori dei record CAD83 (`declaration`, `row`,
`demographic`, `evaluation`, `access`, `provision`, `rows`, `EVENT`) passano
da `tests/cad_history_runtime.rs` a `tests/support/cad83_records.rs`, incluso
dal test del core e da quello del desktop, come già
`tests/support/history_schema.rs`. Spostamento senza modifiche: i 14 test del
core passano come prima.

**README del desktop.** Come arriva all'app il profilo CAD (bundle esterno
con i dataset) e dove stanno test e trascrizione.

## «No UI fittizia»

Intesa così: ogni passo dello scenario è un'operazione che la GUI esegue
davvero, con la stessa forma del frame, e le risposte mostrate sono quelle
del backend sul profilo reale. In concreto:
- le 24 operazioni usate sono tutte nel client (`src/ipc.ts`) e la sezione
  «Storico» (`History.tsx`) è montata in `main.tsx`;
- i frame vanno all'ingresso di produzione, non a metodi interni;
- i decoder della GUI accettano le 156 risposte reali e il client produce le
  156 richieste registrate.

Non provato: il componente React guidato dalla trascrizione. L'ordine delle
chiamate dell'hook `useHistory` (polling, rilettura di origini e omissioni)
non coincide con quello del test; vista e hook restano coperti dai test di
U-CAD-05…07 con IPC finto.

## Criteri di accettazione

| Criterio | Evidenza | Esito |
| --- | --- | --- |
| 2 namespace | 501 e 502 con lo stesso evento, storici indipendenti (3 e 1 revisioni), ricerca del record per linea | PASS |
| Annullamenti L1 | T2 senza record annulla l'iniziale; T3 con sola rivalutazione non approvabile, violazione con origine | PASS |
| C1 | evento elencato, attestazione con documento e conferma native, Unknown → violazione | PASS |
| Report | quattro file per ogni approvazione, riepilogo `VALID`; codice della violazione nel riepilogo dei risultati; export del diff identico all'audit | PASS |
| Errori | chiave sbagliata, riferimento vecchio, run non approvabili, replay, abbandono | PASS |
| Restart | nuova istanza sullo stesso archivio: storico, riferimenti, attestazione non approvata | PASS |
| No UI fittizia | trascrizione ripetuta dal client della GUI (sezione sopra) | PASS, con il limite indicato |
| Cross-OS | stesso test e stessa trascrizione su Linux (CI locale) e su Windows 11 MSVC in VM (`U-CAD-08-evidence/windows/`) | PASS Linux e Windows VM; CI remota NOT_RUN |

## Verifiche

CI locale Linux con i comandi delle workflow (script
`~/.cache/lintra-u-cad-08-tmp/ci.zsh`, riepilogo `ci.summary`, log
`ci-*.log`).

La build npm precede i passi desktop, così il binario incorpora la GUI di
questa task. Node con il binario ufficiale 26.13.0 in
`~/.cache/lintra-node-26.13.0`, come per U-CAD-06 e U-CAD-07.

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1081, 1089 e 1081 test come prima della task (la fixture spostata non cambia i 14 test di `cad_history_runtime`), 8 ignorati preesistenti |
| Node: lint, test, build | PASS, 243/243 (242 prima della task) |
| desktop: fmt, test release | PASS, 150 test (149 prima della task), 4 ignorati preesistenti |
| desktop: Clippy `--all-targets -D warnings`, build release | PASS |
| `xtask verify-artifact`, smoke nativo Wayland | PASS |
| `verify_contract`, `verify_detail`, `verify_export`, `verify_lifecycle`, `verify_paging`, `verify_parity`, `verify_progress` | PASS |
| `verify_full_contract.py` | FAIL preesistente: stesso errore su `tests/cli_full.rs` già presente su `integration` (U-CAD-03…07); questa task non tocca quel file |
| `check_unified_plan.py`, `check_workspace.py`, unittest degli script, `git diff --check fadfc0a` | PASS |
| determinismo della trascrizione: `cad_e2e` due volte senza riscrittura | PASS, identica |
| CI remota | NOT_RUN (nessun push) |
| Windows 11 in VM, comandi del job `windows` di `desktop.yml` su `7f29812` | PASS: vedi «Rework della review Codex 1» |

## Test di mutazione

Script `~/.cache/lintra-u-cad-08-tmp/mutate.py`, riepilogo
`mutation.summary`, log `mutation-<n>.log`. Ogni mutazione è applicata, il
test fallisce in esecuzione (controllato nei log) e il file torna identico
(hash verificato).

| # | Mutazione | Test che fallisce |
| --- | --- | --- |
| 1 | attestazioni C1 non passate al core (`run.rs`) | `cad83_t1_t2_t3_…`: la run resta `partial` invece della violazione |
| 2 | risposta del backend cambiata (`missing_origins` + 1) | `cad83_t1_t2_t3_…`: trascrizione diversa |
| 3 | replay dopo il riavvio non più `submission_already_approved` | `cad83_t1_t2_t3_…` |
| 4 | client: valore del namespace senza `schemaVersion` | `cad-e2e.test.mjs`: payload diverso dal registrato |
| 5 | decoder: `attested` non più accettato | `cad-e2e.test.mjs`: `IPC_INVALID_MESSAGE` |

## Osservazione

Lo slot del candidato conserva l'ultimo candidato deciso
(`approve_requested`) finché una nuova run non ne pubblica un altro. La GUI
lo legge solo mentre la run è in `awaiting_decision` e lo azzera all'avvio
e alla fine di ogni run (`awaitedCandidate` e `useHistory` in
`History.tsx`), quindi non lo mostra come candidato della run successiva. Il
test segue lo stesso contratto: per una run non approvabile richiede che
nello slot non ci sia nulla da decidere. Nessuna modifica: fuori scope.

## Limiti

- **Windows solo in VM.** I comandi del job `windows` di `desktop.yml`
  sono passati nella VM Windows 11 (sezione «Rework della review Codex 1»),
  ma la CI remota non è stata eseguita: l'autore ha scelto la sola VM.
  Smoke nativo e rebuild riproducibile non sono stati ripetuti su Windows.
- I dialoghi nativi sono quelli dello script; GTK e Win32 reali restano senza
  test automatico, come in U-CAD-03…07.
- Il bundle è dato direttamente alla `Configuration`: `Configuration::resolve`
  legge `LINTRA_SCHEMA_DIR`/`LINTRA_REFERENCE_DATA_DIR` e un test non deve
  cambiare l'ambiente del processo. La risoluzione è del core
  (`bundle_resolution.rs`) e ha i suoi test.
- La trascrizione contiene `app_version`: un cambio di versione richiede
  `LINTRA_UPDATE_GOLDEN=1`, come già `ipc-vectors.json`.
- Destinazioni condivise, CAS concorrente, esito incerto e PROCEED non sono
  ripetuti qui: restano i test di U-CAD-04 e U-CAD-06.

## Rework della review Codex 1

Rapporto `lintra-review-handoffs/U-CAD-08-CODEX-REVIEW.md`: `BLOCKED` su
`7f29812` per R1-01 (BLOCKER), prove Windows e CI assenti per una task
cross-OS. Il rilievo è fondato: la consegna aveva solo prove Linux. Codex
non ha avviato la review tecnica.

Per decisione dell'autore (10 dicembre) le prove Windows vengono dalla VM
`Windows11-Lintra-Test`, senza push. Nessun file di codice o di test
cambia: le prove riguardano lo SHA consegnato `7f29812`.

Procedura e esiti in
[U-CAD-08-evidence/windows/receipt.md](U-CAD-08-evidence/windows/receipt.md):
archivio git di `7f29812` (SHA-256 verificato dopo il trasferimento), Node
26.13.0 ufficiale con hash verificato, Rust 1.99.1 MSVC, comandi del job
`windows` di `desktop.yml` con le stesse `RUSTFLAGS`, più il test del core
toccato con le `RUSTFLAGS` di `ci.yml`.

| Verifica Windows 11 (VM, `x86_64-pc-windows-msvc`) | Esito |
| --- | --- |
| `npm ci`, lint, test, build | PASS, exit 0; 243/243, compreso `cad-e2e.test.mjs` |
| desktop fmt | PASS, exit 0 |
| desktop test release | PASS, exit 0; 147 passed, 3 ignorati preesistenti; `cad83_t1_t2_t3_two_namespaces_through_the_real_ipc` ok con la trascrizione registrata su Linux |
| desktop Clippy `--all-targets -D warnings`, build release | PASS, exit 0 |
| core `cargo test --test cad_history_runtime` | PASS, exit 0; 14 passed, 1 ignorato preesistente |
| smoke nativo, rebuild riproducibile, suite completa del core | NOT_RUN: nessun file di prodotto cambia |
| CI remota | NOT_RUN (nessun push, scelta dell'autore) |

Che la trascrizione sia uguale su Windows dice anche che le risposte del
backend nello scenario non dipendono dall'OS: nessun percorso, separatore o
classificazione delle destinazioni diversa nei frame.

## Prossima task READY

U-CAD-09 (Gate CAD UI finale, G-CADUI3) dopo review e integrazione di
U-CAD-08. Già disponibili U-OPS-03, U-NORM-04 e U-PERF-02.

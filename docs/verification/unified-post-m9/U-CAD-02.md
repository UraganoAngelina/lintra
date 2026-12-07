# U-CAD-02 — DTO storici e preview non forgiabile

Data 7 dicembre 2026. Stato: **DONE** (review Codex round 2 APPROVED su
`a1965cc`, integrazione autorizzata). Gate G-CADUI1 NOT_VERIFIED, aggregato.
Prerequisito U-CAD-01 DONE (chiusura `6608c5c`, G-CADUI0 PASS documentale di
scope). Branch `work/U-CAD-02` da `integration` `6608c5c`, worktree
`/home/alberto/Desktop/LINTRA/lintra-u-cad-02`.

Acceptance (master §7, prompt): «Candidate handle backend, DTO versionati e
negativi».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-02.md`; `MASTER_PLAN_UNIFICATO.md`
  §2 punto 3 (CAD storico, mai approvare per default un Partial/Unknown), §7
  (divisione U-CAD-02..07);
- [U-CAD-01](U-CAD-01.md): D-2 (funzioni library, con `state()`), D-3 (worker
  che possiede repository e preview, decisione da un canale, replay ed esito
  incerto), D-4 (nessun permesso Tauri nuovo), D-5 (approvabilità solo dal core);
- [U-UI-02](U-UI-02.md), mappa verso U-CAD: «handle del candidato nel backend,
  DTO versionati entro IPC v1»;
- contratto IPC v1: `docs/migration/ipc-v1/CONTRACT.md`, ratifica del 14
  novembre, `LIFECYCLE.md` (RunRef, `IPC_STALE_CONTEXT`), `BUDGET.md` (handle
  monouso, modello seguito);
- codice: `src/application/historical_validation.rs` (`HistoricalReview` non
  deserializzabile, `confirmation()`), `src/domain/persistence.rs`
  (`SessionState`, `SnapshotRevision`), adapter `state.rs`, `configuration.rs`,
  `jobs.rs` (RunRef, gate del budget soft), `ipc.ts`.

## Cosa è stato fatto

**Contratto** [HISTORY.md](../../migration/ipc-v1/HISTORY.md), estensione
additiva di IPC v1 citata in `CONTRACT.md`:
- riferimento opaco `{schemaVersion, instance_id, candidate_id}`, due nonce di
  128 bit in hex minuscolo;
- `history_candidate_state {candidate | null}` e
  `history_candidate_decide {candidate, confirmation, decision: approve|abandon}`;
- risposta a forma fissa `{schemaVersion, candidate, state, review}`, con
  `review {schemaVersion, base_generation, candidate_revision, confirmation}`
  (revisioni u64 in testo);
- quattro stati e tabella degli errori.

**Backend** `apps/lintra-desktop/src-tauri/src/history.rs`:
- `CandidateRef`, `HistoryRequest::decode` (DTO esatti, campi extra e tipi
  rifiutati prima dell'accesso allo slot);
- `ReviewSummary::of(&HistoricalReview)`: copia revisioni e conferma dalla
  review del worker;
- slot `Candidates` in `Configuration`, uno per istanza:
  - `publish` (lato worker): `Validated` → `awaiting_decision` con il
    ricevitore della decisione; `ApprovedImmutable` → `already_committed`
    senza decisione; altri stati rifiutati; un candidato in attesa non viene
    sostituito (`IPC_BUSY`);
  - `dispatch`: riferimento diverso, inventato o di un'altra istanza →
    `IPC_STALE_CONTEXT`; conferma diversa → `IPC_STALE_CONTEXT` senza inviare
    nulla; decisione una sola volta; replay → `IPC_INVALID_STATE`; worker
    sparito → `IPC_STALE_CONTEXT` e candidato ritirato;
  - ciclo di vita (rework round 1): un candidato in attesa è legato al
    `DecisionReceiver` che il worker tiene insieme alla preview. Lo slot ne
    guarda un `Weak`: quando il worker lo lascia cadere (cancel, chiusura,
    errore), il candidato viene ritirato, il suo riferimento diventa stale e
    lo slot accetta il successivo. Il ritiro legge il `Weak` di quel
    candidato, quindi un worker vecchio non tocca un candidato più nuovo.
- Dispatcher (`state.rs`): stesso gating delle altre operazioni del backend
  (`app_info` inviato e configurazione presente; non `client_ready`); seed del fuzz IPC per le due operazioni (34
  operazioni).

**Frontend** `apps/lintra-desktop/src/ipc.ts`: tipi, allowlist,
`historyCandidateState`, `historyCandidateDecide`, decoder stretti. Il client
rifiuta:
- forme miste (candidato nullo con stato);
- una conferma che non nomina la revisione mostrata;
- una risposta di un altro candidato;
- uno stato che non corrisponde alla decisione inviata.

Le richieste malformate non partono.

**Perché non è forgiabile.** Il JS non invia mai una review: solo riferimento,
conferma e decisione. La decisione che arriva al worker non contiene una
review (`Decision::Approve`/`Abandon`); il worker approverà il
`HistoricalReview` che ha conservato (U-CAD-06). Il core non permette di
costruire un `HistoricalReview` da dati esterni.

## Perimetro e cosa resta fuori

- **Producer:** il worker che esegue `validate_snapshot` e pubblica il
  candidato arriva con U-CAD-05, dopo il preflight di archivio e chiave
  (U-CAD-03) e le origini (U-CAD-04). In produzione lo slot resta vuoto:
  `history_candidate_state` risponde `candidate: null`, ogni riferimento è
  stale. `publish` e `ReviewSummary::of` oggi sono chiamati solo dai test
  (`allow(dead_code)` fuori dai test, con commento `shortcut:`).
- **Esiti dell'approvazione:** commit, CAS, esito incerto e riconciliazione
  restano a U-CAD-06; `approve_requested` dice solo che il worker ha ricevuto
  la decisione.
- **Contenuto della preview:** origini C1, esito, gating Unknown/Partial e
  audit restano a U-CAD-04/05.
- **Nessun permesso Tauri, dipendenza o norma nuova.** `getrandom` era già una
  dipendenza dell'adapter.
- Gli oracle precedenti fotografano la loro base e non vengono modificati.
  Diventano falsi per costruzione, come dichiarato nei loro dossier:
  - U-CAD-01 `adapter_has_no_historical_code`, con questa task;
  - U-UI-02 `ipc_has_no_historical_operation`, con questa task;
  - U-UI-02 `not_colleague_ready`, già falso sulla base `6608c5c`: la chiusura
    di U-CAD-01 ha cambiato la riga dei gate (G-CADUI0 PASS) e lo stato di
    U-CAD-01. Il fatto che controllava (app non pronta per i colleghi) resta
    vero.

## Verifiche

Linux locale (CachyOS), cargo 1.99.1, Node 26.13.1 con i `node_modules`
bloccati già installati (il pin di CI è 26.13.0). I comandi Rust sono quelli
di `desktop.yml`, job Linux, con gli stessi `RUSTFLAGS` di remap e `--offline`.

| Verifica | Esito |
|---|---|
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS |
| `cargo test --manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 2` | PASS, exit 0: 110 passati, 4 ignorati (gli stessi `#[ignore]` di misura già presenti), nessun warning; nuovi: 10 test in `history::tests`, `state::tests::history_candidate_operations_are_gated_and_cannot_forge_a_candidate`, fuzz IPC con 34 operazioni |
| `cargo clippy … --all-targets … -- -D warnings` (stessi flag) | PASS, exit 0 |
| `cargo build … --release` e `cargo xtask verify-artifact --product desktop` | PASS: `artifact_verified=true`, `openssl_sys=absent` |
| `tests/native_smoke.py` sul binario release, Wayland (`GDK_BACKEND=wayland`, senza `DISPLAY`; `xvfb-run` non disponibile qui) | PASS: `LINTRA_DESKTOP_READY`, exit 0, stderr vuoto, nessun processo residuo |
| `npm run lint` | PASS |
| `npm test` | PASS: 211/211, nuovi 4 test in `tests/history.test.mjs` |
| `npm run build` | PASS |
| Mutazione: tolto il controllo «la conferma nomina la revisione» in `ipc.ts` | `history.test.mjs` 1 fallimento su 4; ripristinato, 4/4 |
| Mutazione (round 1): `withdraw_orphan` che non ritira mai e invio fallito che lascia il candidato | 2 test rossi (`a_worker_that_is_gone_makes_the_candidate_stale`, `a_closed_channel_with_a_live_owner_is_withdrawn_on_send`); sorgente ripristinato. Il binario di test in cache è rimasto quello mutato fino alla ricompilazione: non vale come prova del sorgente finale. Ricompilato da `a1965cc` con albero pulito: filtro `history` 11 passati, exit 0 (`~/.cache/lintra-u-cad-02-tmp/r2-history-restored.log`) |
| `docs/migration/ipc-v1/verify_*.py` | 7 PASS (exit 0). `verify_full_contract.py` FAIL, exit 1, **preesistente**: confronta `tests/cli_full.rs` con `3aa0d14`, ma il file è cambiato in `1b00499` (30 novembre, test Windows di `native_path`). Fallisce uguale su `dc0ca2a` e sulla base `6608c5c`; non è nella CI e questa task non tocca né il test né il verificatore. Nel round 1 avevo dichiarato 8 PASS per errore: il ciclo stampava l'exit code di `basename`, non quello del verificatore |
| CI core replicabile senza codice core cambiato: `python -m unittest discover -s scripts/tests`, `scripts/check_workspace.py`, `cargo fmt --all -- --check` | PASS |
| `scripts/check_unified_plan.py`, `git diff --check` | PASS |
| Riproducibilità (`desktop_reproducible.py`), suite cargo del workspace core, job Windows MSVC | NOT_RUN: richiedono CI remota (push non autorizzato) o una seconda build pulita; il core non cambia |
| CI remota | NOT_RUN: nessun push |

Casi negativi coperti dai test Rust: riferimento inventato, di un'altra
istanza, di un candidato precedente; conferma con revisione, fingerprint o
maiuscole diverse; doppia decisione e decisione opposta dopo la prima; replay
che rifiuta approva e abbandona; worker sparito; candidato in attesa non
sostituibile; worker sparito che libera lo slot per il candidato successivo,
anche quando il canale si chiude prima del proprietario; worker vecchio che
termina dopo la pubblicazione di un candidato nuovo senza ritirarlo; stati del
core non pubblicabili (`Draft`, nessuno stato); campi
extra a ogni livello (incluso un tentativo di inviare la review), `decision`
fuori enum, conferma vuota, oltre 256 byte, con a capo o non ASCII, versioni 2
nel payload e nel riferimento, operazioni non registrate (`history_approve`,
`history_commit`, `history_candidate_publish`); gating prima dell'handshake e
della configurazione.

## Rework round 1

Review Codex round 1 (`lintra-review-handoffs/U-CAD-02-CODEX-REVIEW.md`):
CHANGES_REQUESTED.

- **R1 MAJOR, accolto.** Con il receiver del worker distrutto, la decisione
  dava `IPC_STALE_CONTEXT` ma il candidato restava `awaiting_decision` e ogni
  `publish` successiva rispondeva `IPC_BUSY`. Correzione in `history.rs`:
  - `publish` restituisce un `DecisionReceiver` (receiver più un `Arc`
    proprietario). Il worker lo tiene finché possiede la preview;
  - lo slot conserva il `Weak` di quel candidato. `withdraw_orphan`, chiamata
    all'inizio di `publish` e `dispatch`, ritira il candidato in attesa senza
    proprietario;
  - un invio fallito ritira anch'esso il candidato. Copre la finestra in cui
    il canale è chiuso e il proprietario esiste ancora: `owner` è dichiarato
    per primo e cade per primo, quindi in pratica la finestra non si apre;
  - un candidato con un worker vivo resta non sostituibile (`IPC_BUSY`).

  Non serve un'operazione IPC nuova, né un collegamento al producer: in
  U-CAD-05 il worker dovrà solo tenere il `DecisionReceiver` accanto alla
  preview. Regressioni:
  - `a_worker_that_is_gone_makes_the_candidate_stale`, ora estesa: vecchio
    riferimento stale, slot vuoto, candidato nuovo pubblicabile, ancora
    `IPC_BUSY` mentre il nuovo worker è vivo;
  - `a_closed_channel_with_a_live_owner_is_withdrawn_on_send`;
  - `a_late_drop_of_an_older_worker_never_withdraws_a_newer_candidate`.

  `snapshot_without_base_and_with_u64_revision_stays_text` scartava subito
  l'handle del worker: ora lo tiene, come farà il producer.
- **R2 MINOR, accolto.** Il codice applica lo stesso gating di
  `catalog_page` e delle altre operazioni del backend: `app_info` più
  configurazione. `HISTORY.md` ora lo dice (prima nominava `client_ready`).
  Il commento del test nel dispatcher distingue `app_info` da `client_ready`.
  Il comportamento non cambia.
- `HISTORY.md` descrive anche il ciclo di vita del candidato (ritiro al
  termine del worker) e l'errore del worker sparito.
- Correzione di un dato del round 1: il verificatore `verify_full_contract.py`
  falliva già, vedi la tabella sopra.

## Chiusura

Review Codex round 2 **APPROVED** su `a1965cc`: R1 e R2 risolti, nessun nuovo
BLOCKER o MAJOR. Verifica indipendente di Codex: sonda Cargo isolata sul
sorgente consegnato, 16/16, con una regressione aggiuntiva (pubblicazione
immediata dopo la caduta del worker); test del dispatcher; 7 verificatori
IPC; `check_unified_plan.py`; `git diff --check`.

Note sulle evidenze, accolte:
- il target di test in cache era rimasto quello della mutazione; la prova
  dell'11/11 è ora il log ricompilato citato nella tabella;
- `verify_full_contract.py` resta FAIL preesistente (exit 1 identico su
  `a1965cc`, `dc0ca2a` e `6608c5c`), fuori dalla CI e dallo scope.

Integrazione autorizzata dall'autore il 7 dicembre: fast-forward di
`integration` da `6608c5c` a `a1965cc`, nessun push. CI remota, Windows
MSVC/VM e riproducibilità restano NOT_RUN su questo SHA.

## Prossima task READY

Dopo l'integrazione: **U-CAD-03** (preflight archivio, chiave e namespace,
G-CADUI1; dipendenze U-CAD-02 e U-OPS-05 DONE). Già disponibili U-OPS-03,
U-NORM-04 e U-PERF-02.

## Rischi residui

- `ReviewSummary::of` è verificato dal compilatore contro le API pubbliche, ma
  non è ancora eseguito su una preview reale: lo sarà con il producer in
  U-CAD-05.
- Il riepilogo mostra revisioni e conferma. Ciò che serve a giudicare il
  candidato (esito, completezza, origini) arriva con U-CAD-04/05; prima di
  allora l'app non offre l'approvazione.

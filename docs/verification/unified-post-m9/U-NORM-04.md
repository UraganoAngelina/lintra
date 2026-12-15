# U-NORM-04 — Golden cross-run e flusso SIOC operativo

Stato: **DONE** (15 dicembre 2026). Review Codex round 4 APPROVED su
`d0b162f` (codice `c8392c5`); integrazione autorizzata dall'autore:
fast-forward di `integration` da cb14b7c a d0b162f, nessun push di
`integration`. **G-SIOC1 PASS con limiti** per decisione dell'autore: dati sintetici; nessun volume SIOC rappresentativo né misura di prestazioni; confronto solo con l'archivio scelto; 4.1/4.2 fuori dal flusso operativo (li invia solo Azienda Zero), logica nel profilo padre cross-run.1; join storico 4.2→4.1 non risolto; nessuna qualifica Windows 11 né dell'installer; distribuzione subordinata a G-REL.
Ripresa il 14 dicembre 2026 sul branch `work/U-NORM-04` da `integration`
cb14b7c, dopo G-MIG-4 come previsto. Prima fase (11 novembre 2026): backend
qualificato a cb70bee, CI 42990775714 success 7 job.

## Prove già realizzate e qualificate

Non duplicare i test consegnati in03: `tests/cross_run_validation.rs` contiene
21 test pubblici eseguiti63 volte per OS complessivamente (21 per ciascuna
configurazione standard, all-features, core senza bundle). Il dossier03
contiene la matrice dei16 scenari ratificati, file e condizioni; la prova
macchina U-NORM-03-native-42990775714.json verifica ogni nome in ogni step.

Il golden indipendente `tests/golden/sioc-cross-run/v1/expected.errors.jsonl`
è confrontato byte per byte dal writer canonico effettivo. La famiglia ha un
producer reale dedicato, registrato nel discovery senza permesso di update
single-reader. Nessun golden legacy modificato. Completata la regressione
locale workspace/all-features:1096pass, zero fail,7ignored espliciti; la CI
include regressione nativa, riapertura SQLite opposta e confronto JSONL.

| Caso richiesto | Esito backend effettivo |
| --- | --- |
| Gennaio/Febbraio/Marzo | Approvazioni reali; ricoperture identiche ammesse e nuovi conteggiati una volta |
| PK pregressa diversa | Violazione in seconda passata; caso anche su profilo SIOC vero con join skipped fedeli |
| Duplicato intra-file | Regola preservata;4.1 scarto/emissione in seconda passata con budget/cancel |
| Omissione | Partial/ValidationOnly, nessuna cancellazione dello storico |
| Baseline carente | Unknown o errore tecnico secondo causa; gennaio non vuoto senza approvazione iniziale non è NEW |
| Namespace/tracciati | PK identiche isolate per ambito e tracciato |
| SQLite/replay | Reopen reale, idempotenza e revisione invariata; più ricoperture senza nuove acquisizioni |
| Report/CAS fallito | Nessuna modifica della baseline perdente |
| Legacy | Snapshot leggibile invariato; confronto non qualificato Unknown, niente conversione silenziosa |
| Contenuto canonico | HMAC esistente su riga fixed-width qualificata, esclusi solo LF/CRLF |
| Determinismo | Oracle indipendente uguale su Linux/MSVC in tre configurazioni |
| PK UDO | Ciascuno dei4 campi discrimina; stesso composto fra invii diversi rifiutato |
| CLI e confini | CLI subprocess usa il vero servizio normativo; il public draft non promuove audit a norma |

L'assenza non viene reinterpretata come annullamento SIOC. Non esiste una
procedura di rettifica/annullamento nuova implicitamente approvata: la policy
non abilita snapshot/temporal/invarianti CAD per ottenere quel comportamento.
Le regole CAD e le decisioni C1/L1 sono rimaste nelle regressioni native.

## Decisione dell'autore: DEC-SIOC-SCOPE-01

Il residuo della prima fase era il join 4.2→4.1 `current_submission`: un
mese con i soli tracciati 1–3 restava Partial. L'autore, il 14 dicembre
2026, ha chiarito che 4.1 e 4.2 li prepara e li invia solo Azienda Zero
(workbook C18/C19, «a cura di Azienda Zero»): l'operatore non ha mai quei
dati. Decisione (`docs/normative/DEC-SIOC-SCOPE-01.md`):

- il flusso SIOC operativo è il profilo
  `schemas/operational/SIOC/2026-04-20.cross-run-monthly.1/flow.json`,
  `cross-run.1` senza 4.1 e 4.2 (un test lo ricava byte per byte dal padre);
- la logica 4.x resta in `cross-run.1`, invariata, con i suoi test;
- il problema del join 4.2→4.1 non viene risolto: fuori dal flusso operativo;
- (punto 4, stesso giorno) per il SIOC il controllo delle chiavi primarie è
  quello della seconda passata: una PK dei tracciati 1–3 ripetuta nello
  stesso invio, in record identici o diversi, dà `E_DUPLICATE_RECORD_KEY` in
  seconda passata e il record ripetuto resta fuori dal confronto storico.
  Prima il profilo lo emetteva in prima passata (`duplicate_in_second_pass:
  false`, ereditato dal padre); ora `true` per 1, 2 e 3, come 4.1 nel padre.
  La ricopertura identica fra invii diversi (C20) resta ammessa;
- (punto 5) stesso meccanismo storico del CAD: consultazione delle revisioni
  dell'anno, diff e ricerca per chiave anche per SIOC; in seconda passata
  solo i controlli sulle chiavi primarie e i tre riferimenti del workbook
  fra 1–3, nessun altro controllo CAD.

Correzione di quanto detto in chat durante l'analisi: con `cross-run.1` un
invio senza 4.1/4.2 non è Partial ma viene rifiutato prima della
validazione (`MissingRequiredTrace`). Lo verifica
`the_parent_profile_refuses_a_submission_without_4_1_and_4_2`.

## Cosa aggiunge questa fase

| Parte | Modifica |
| --- | --- |
| Profilo | `cross-run-monthly.1` (1–3, duplicato PK in seconda passata), README, `.gitattributes -text`, sezione in `docs/SIOC_CROSS_RUN.md` |
| Core | `HistoricalValidationService::preflight_cross_run` (ID invio, risoluzione, namespace, audit di protezione, mese, generazione); budget D09 storico, `history_namespace` e ricerca per chiave (`record_key_plans`, letto solo dalla ricerca) anche per profili cross-run |
| Desktop Rust | `history/preflight.rs` risolve snapshot o cross-run (`Kind`, `Period`); `history/run.rs` esegue `validate` per cross-run e pubblica `outcome.cross_run`; `start_history_run` rifiuta con `traces_required` un invio senza tutti i tracciati, senza PROCEED |
| Frontend | decoder stretti per `kind`, `month`, `cross_run`, `traces_required`; periodo mensile, testo dei tracciati, tabella «Confronto con lo storico approvato» e fatti che bloccano l'approvazione; pannello di consultazione uguale per CAD e SIOC |
| Contratto | `docs/migration/ipc-v1/HISTORY.md`, sezione U-NORM-04, campi additivi negli esempi |

Il frontend non decide nulla: mostra i conteggi e le cause che Rust
riporta. Approvazione, gate e budget sono gli stessi del CAD.

## Acceptance G-SIOC1 (master §5, punto 8)

| Criterio | Evidenza |
| --- | --- |
| Policy versionata e compilabile | `operational_profile_is_cross_run_1_without_traces_4_1_and_4_2`, risoluzione dal repository operativo come nell'app |
| Comportamento reale end-to-end sul nuovo profilo | `monthly_submissions_of_traces_1_to_3_are_complete_and_approvable`, `changed_or_omitted_records_of_traces_1_to_3_are_still_refused`, `a_repeated_primary_key_of_traces_1_to_3_is_refused_in_the_second_pass` (1, 2, 3; ripetizione identica e con contenuto diverso; mutazione con il flag a `false` fallisce: «emitted in pass one»); desktop `state::cad_e2e::sioc::sioc_monthly_traces_1_to_3_through_the_real_ipc` (baseline di gennaio, gennaio, febbraio approvati; marzo con un record omesso Partial e non approvabile) |
| CLI e frontend dalla stessa fonte | `cli_previews_traces_1_to_3_and_refuses_a_4_1_input`; le frame reali del desktop in `apps/lintra-desktop/tests/sioc-e2e-transcript.json` decodificate dal client della GUI (`cad-e2e.test.mjs`) |
| Nessuna norma simulata nell'interfaccia | la GUI riceve conteggi e nomi di causa; `history-view.test.mjs` verifica tabella, badge con il numero e testi |
| Nuovo entrypoint UI qualificato | nessun entrypoint nuovo: la sezione «Storico» esistente con `kind: "cross_run"` |

## Limiti e rischi

- **Consultazione SIOC.** Abilitata su decisione dell'autore (punto 5):
  test core `the_sioc_history_line_and_a_record_key_bind_for_consultation`
  ed e2e desktop (tre revisioni, diff di febbraio con 3 record invariati,
  record trovato in febbraio, chiave assente `not_found`). Le proiezioni
  d'identità del CAD non cambiano: la ricerca legge una mappa a parte.
- **D11 su 4.x non esercitato nel flusso operativo.** La PK UDO e il divieto
  di riuso 4.1/4.2 restano provati solo su `cross-run.1`
  (`tests/cross_run_validation.rs`), non dall'operatore.
- **Node locale** v26.14.0 contro il pin 26.13.0: `npm ci
  --engine-strict=false`, lockfile invariato. La CI usa il pin.
- **Windows** NOT_RUN in locale. **CI remota**: core 49358760123 su
  `7624533` (core invariato dopo), Desktop adapter 49513645618 su `c8392c5`
  (Windows e Linux; installer NSIS skipped). La CI Windows Server non è una
  qualifica Windows 11.

## Prove locali (Linux, 14 dicembre 2026)

Comandi ricavati da `.github/workflows/ci.yml` e `desktop.yml`, target
`x86_64-unknown-linux-gnu`. Log in `target/codex-review-evidence/U-NORM-04-dev/`
del checkout principale (fuori dal repository).

| Controllo | Esito |
| --- | --- |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --workspace --all-targets [--all-features] --locked -- -D warnings` | PASS, exit 0 (entrambe) |
| `cargo test --workspace --locked` | PASS, 1103 passati, 0 falliti, 8 ignorati |
| `cargo test --workspace --all-features --locked` | PASS, 1111 / 0 / 8 |
| `cargo test -p lintra --no-default-features --locked` | PASS, 1103 / 0 / 8 |
| desktop `cargo fmt -- --check` | PASS, exit 0 |
| desktop `cargo test --locked --release --features tauri/custom-protocol` | PASS, 168 / 0 / 7 |
| desktop `cargo clippy --release --all-targets --features tauri/custom-protocol -- -D warnings` | PASS, exit 0 |
| `npm run lint`, `npm test`, `npm run build` | PASS; 256 test, 0 falliti |
| xtask, bench smoke, smoke nativo X11, build riproducibile | NOT_RUN: non toccati dalla task |
| Windows MSVC | NOT_RUN in locale |
| CI remota su `060049c` (punto 4) | PASS: CI 49349923006, Desktop adapter 49349931300 |
| CI remota sul commit della consultazione | vedi l'handoff |

Il transcript CAD (`cad-e2e-transcript.json`) cambia solo per aggiunta:
`kind`, `month`, `cross_run: null`; nessuna risposta CAD esistente cambia.

## Review Codex round 1 (15 dicembre 2026): CHANGES_REQUESTED su `7624533`

Rapporto: `lintra-review-handoffs/U-NORM-04.review-1.md` (fuori dal
repository). Tutti e tre i rilievi sono fondati e corretti, senza toccare il
core.

| Rilievo | Correzione | Prova |
| --- | --- | --- |
| R1-01 MAJOR: origini C1 e PROCEED dell'ultima run CAD restano visibili e azionabili sotto lo schema SIOC, al cambio schema e dopo il refresh di fine run | `History.tsx`: i pannelli origini/omissioni non vengono resi con `kind: "cross_run"`; `chooseSchema` azzera origini e omissioni per un profilo cross-run e le rilegge da Rust per uno snapshot; a fine run cross-run non vengono richieste. Lo slot CAD resta in Rust, quindi tornando al CAD c'è ancora | `history-view.test.mjs` «CAD origins and PROCEED left on the archive are not offered under the SIOC profile» (frame reali CAD e SIOC: al cambio schema e con la run SIOC finita; di nuovo visibili in CAD). La sonda hook del revisore, adattata al codice corretto: `origins` e `omissions` `null` dopo `chooseSchema` |
| R1-02 MINOR: «Funzioni e limiti» dichiarava il SIOC non disponibile | `disclosure.rs`: `sioc_cross_run` disponibile, con i limiti tracciati 1–3, dati sintetici, solo l'archivio scelto, nessuna prova di carico, distribuzione dopo G-REL. Il valore `unavailable` resta nel contratto e nel client. Aggiornati `ipc-vectors.json`, i due transcript (cambia solo questa voce) e `G-CADUI3.md` | `nothing_is_certified_and_sioc_declares_its_scope`, `shared_wire_vectors_match_the_real_dispatcher`, e2e con i transcript |
| R1-03 MINOR: un primo gennaio con record veniva descritto come «Invio vuoto di gennaio» | `CrossRunTable` mostra l'invito solo se `initial_baseline` e nessun tracciato è indeterminato (regola insufficiente, corretta in R3-01 sotto); la causa per tracciato resta quella del core | `history-view.test.mjs` «only an empty first January is offered as the initial baseline» |

I due test nuovi falliscono sul `History.tsx` di `7624533` e passano con la
correzione. Il contratto IPC non cambia: `docs/migration/ipc-v1/HISTORY.md`
descrive ora come la GUI tratta lo slot CAD e `initial_baseline`.

Nota: il prompt atomico esiste in
`docs/unified-post-m9/PROMPT_ATOMICI/INTEGRAZIONE_39/U-NORM-04.md`; l'handoff
del round 0 lo dava per assente. Il suo risultato richiesto (duplicati,
namespace, legacy, restart, periodi, annullamenti) è coperto dalla tabella
della prima fase in testa a questo dossier.

### Prove locali del rework (Linux)

Log in `target/codex-review-evidence/U-NORM-04-r1/` del checkout principale.

| Controllo | Esito |
| --- | --- |
| desktop `cargo fmt -- --check` | PASS, exit 0 |
| desktop `cargo clippy --locked --release --all-targets --features tauri/custom-protocol -- -D warnings` | PASS, exit 0 |
| desktop `cargo test --locked --release --features tauri/custom-protocol` | PASS, 168 / 0 / 7 |
| `npm run lint`, `npm run build`, `npm test` | PASS; 258 test, 0 falliti |
| core (fmt, clippy, test workspace) | NOT_RUN: nessun file del core toccato dal rework |
| CI remota Desktop adapter su `72656c6` | PASS: run 49506420286 (`workflow_dispatch`, `installer=false`, push autorizzato dall'autore il 15/12), Windows e Linux success; Node 258/258 su entrambi, desktop Rust Linux 168/0/7 e Windows 165/0/6; i test nuovi presenti e PASS su entrambi; installer NSIS skipped, non PASS |
| CI remota core su `72656c6` | NOT_RUN: core invariato dal rework, vale CI 49358760123 su `7624533` (review round 2, R2-01) |

## Review Codex round 3 (15 dicembre 2026): CHANGES_REQUESTED su `c522c64`

R2-01, R1-01 e R1-02 chiusi. Resta R3-01 (MINOR), il residuo di R1-03: un
primo gennaio con un record privo del campo chiave 1.1 è rifiutato dal core
(`CompletedInvalid`, nessuna generazione scritta), ma quel record non ha
un'identità da confrontare, quindi tutti i tracciati restano determinati. La
regola del round 1 («nessun tracciato indeterminato») lo descriveva come
«Invio vuoto di gennaio». Il rilievo è fondato.

Correzione, solo in `History.tsx`, core invariato: `CrossRunTable` riceve
l'esito e propone la baseline iniziale solo se `initial_baseline`, l'esito
è approvabile e ogni tracciato presente ha 0 record. Sono fatti che Rust già
pubblica (`approvable` e `traces[].records`). Nessuna regola normativa nel
frontend, nessun cambio del contratto IPC; `HISTORY.md` descrive la regola.

Regressione nel test «only an empty first January is offered as the initial
baseline»: il frame reale del gennaio vuoto, clonato con un record nel
tracciato 1, rifiutato e con tutti i confronti determinati, mostra «Non
approvabile» e nessun invito. Restano i casi vuoto ammissibile e non vuoto
Unknown. Mutazione: con il `History.tsx` di `72656c6` il test fallisce (21
pass, 1 fail); con la correzione 22/22.

### Prove locali del round 3 (Linux)

Log in `target/codex-review-evidence/U-NORM-04-r3/` del checkout principale.

| Controllo | Esito |
| --- | --- |
| `node --import ./tests/a11y-setup.mjs --test --test-isolation=none tests/history-view.test.mjs tests/cad-e2e.test.mjs` | PASS, 22/22 (`fixed.log`); con il `History.tsx` di `72656c6` 21/1 (`mutation-72656c6.log`) |
| `npm run lint`, `npm run build`, `npm test` | PASS, exit 0; 258/258 |
| desktop e core Rust (fmt, clippy, test) | NOT_RUN: nessun file Rust toccato nel round 3 |
| CI remota Desktop adapter su `c8392c5` | PASS: run 49513645618 (`workflow_dispatch`, `installer=false`, push autorizzato dall'autore il 15/12), Windows e Linux success; Node 258/258 su entrambi, desktop Rust Windows 165/0/6 e Linux 168/0/7; «only an empty first January is offered as the initial baseline» presente e PASS su entrambi; installer NSIS skipped, non PASS. Log `desktop-49513645618.log` |

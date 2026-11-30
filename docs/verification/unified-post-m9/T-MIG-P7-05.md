# T-MIG-P7-05 — Race, run lifecycle, cleanup e responsiveness

Data 30 novembre 2026. Stato: **DONE**. Review Codex round 1 APPROVED su
`609ca9c` con R1 MINOR (test di cancel), corretto in `790b6cc` su richiesta
dell'autore prima dell'integrazione
(`lintra-review-handoffs/T-MIG-P7-05-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore per fast-forward di `integration`, senza push.
Windows/WebView2 e CI remota NOT_RUN, al checkpoint del blocco P7; G-MIG-7
NOT_VERIFIED. Prerequisito
T-MIG-P7-01 DONE. Branch `work/T-MIG-P7-05` da `integration` `53a1e65`,
worktree `/home/alberto/Desktop/LINTRA/lintra-p7-05`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-05.md`; MIGRATION_PLAN v1.1
riga P7-05 («No stale view masquerading current, no leak unbounded; shutdown
duration measured»); MASTER_PLAN_UNIFICATO, riga P7-05 e gate G-MIG-7;
`docs/migration/ipc-v1/LIFECYCLE.md` (tabella «Race e conservazione» e
chiusura); `CONTRACT.md` (IPC_BUSY); dossier P6-02 (query stale safe), P7-03
e P7-04 (strumenti nativi e banco). Il `TASK_PROMPTS/T-MIG-P7-05.md`
originale non è nel kit. I commit `T-P7-05` nella storia Git appartengono
alla task legacy omonima del piano M9 e non a questa.

## Preflight

- **Contratto:** LIFECYCLE.md fissa l'esito di ogni interleaving. La sua
  reference Python controlla 53 casi ma dichiara di non provare lo
  scheduling dei thread né il trasporto Tauri, e rimanda le prove reali ai
  task P4 e P7.
- **Copertura già presente:** test di `Jobs` con probe deterministico
  (`jobs/full_lifecycle.rs`, `budget_lifecycle.rs`), stale safety delle query
  (P6-02) e reducer della run che scarta le risposte tardive (P5-05/P5-06,
  `run.test.mjs`, `grid.test.mjs`). Mancavano gli interleaving con thread
  reali sul dispatcher, un controllo del bound delle risorse su molte run e
  una misura della durata dello shutdown.
- **Concorrenza nel prodotto:** `lintra_ipc` è un comando sincrono. In Tauri
  2.7.4 passa da `body_blocking` e le chiamate non si sovrappongono.
  `AppState::handle` rifiuta comunque una chiamata sovrapposta con
  `IPC_BUSY` (`try_lock`, CONTRACT.md: limite di concorrenza senza coda). I
  test con più thread lo considerano una risposta lecita: verificano che il
  frame non abbia `request_id` e rinviano la richiesta.
- **Soglie:** nessuna soglia ratificata per durata dello shutdown o RSS. La
  durata viene misurata e riportata. Thread, descrittori e spool hanno
  invece un oracolo di limitatezza.

## Cosa cambia

Prodotto:
- **Risultati** (`Results.tsx`, `run.ts`, `main.tsx`, `style.css`): una nota
  `role="note"` sopra il riepilogo quando il report mostrato non è quello
  dell'ultima run avviata. Succede mentre una nuova run è attiva e dopo una
  run più recente annullata o fallita. Testo: «Questi risultati riguardano
  un'analisi precedente, non l'ultima avviata. Lo stato dell'ultima analisi
  è nella sezione Analisi.» La condizione è `previousReportShown`: report
  pubblicato diverso da `lastRun`, con i valori che Rust ha restituito e
  nessuna regola nuova. Lo stile riusa quello di `.domain-warning`.

Solo test e strumenti:
- `src-tauri/src/state/lifecycle.rs` (modulo `#[cfg(test)]`): quattro test
  sempre attivi e una misura `#[ignore]` attraverso `AppState::handle`.
- `jobs.rs` e `configuration.rs`: `set_spool_root` / `with_spool_root`,
  entrambi `#[cfg(test)]`, per contare gli spool dell'istanza sotto una
  root privata.
- `state/perf.rs`: il `Bench` di P7-04 diventa visibile al modulo fratello e
  ha una `call` che restituisce il frame grezzo. `ok` la usa e non cambia
  comportamento.
- `tests/lifecycle_native.py`: durata dello shutdown del binario di prodotto
  e cattura della nota (`--capture`), con `--self-test`.
- Test Node: sequenza del reducer (`run.test.mjs`) e render della nota
  (`grid.test.mjs`).

Cosa non cambia: dispatcher, worker, indice, query, export, contratto IPC,
CSP, dipendenze, CI. La sezione Informazioni dice già «Ultimo report» e che
i dati riguardano l'analisi che lo ha prodotto: resta invariata.

## Race attraverso il dispatcher reale

Spool sotto root privata. Il seed è fisso, ma gli oracoli valgono per ogni
interleaving prodotto dalla macchina.

| Test | Interleaving di LIFECYCLE.md | Oracolo |
|---|---|---|
| `concurrent_starts_reserve_one_run_and_every_other_start_is_refused` | due start concorrenti | 10 round × 6 thread su una barriera: un solo start accettato, gli altri `IPC_BUSY` o `IPC_INVALID_STATE`; run id mai riusati; conteggio dell'oracolo; uno spool dopo ogni round, zero dopo lo shutdown |
| `requests_of_a_previous_run_are_stale_and_never_reach_the_current_one` | callback/evento del run vecchio contro run nuovo; errore/cancel nuovo contro report precedente | 3 round, 6 thread su richieste del run precedente mentre il nuovo gira: comandi di run sempre `IPC_STALE_CONTEXT`; pagine e query del vecchio report servite solo per il vecchio run e mai dopo la pubblicazione del nuovo; il nuovo run non riceve cancel e ha il conteggio giusto. Ultima esecuzione: 11.127 letture servite prima, 4.134 rifiutate dopo, nessuna servita dopo |
| `cancel_against_completion_has_one_real_terminal_and_keeps_the_previous_report` | cancel contro ultimo checkpoint / RunCompleted; cancel ripetuto | 30 round, 6 thread che annullano in istanti sparsi su 1,5× la durata della run: al massimo un `requested`; `cancelled`/`not_started` solo dopo un `requested`, senza report, con il report precedente ancora interrogabile; `completed_invalid` completo anche con una richiesta arrivata tardi. Esiti osservati per esecuzione: 26/4, 30/0 annullate/complete |
| `close_against_running_work_refuses_new_requests_and_shutdown_cleans_every_spool` | chiusura contro completamento | 8 round, chiusura da un altro thread durante la run o durante una query filtrata in costruzione: il polling vede il run fino alla chiusura, poi `IPC_STALE_CONTEXT`; start, query e prepare rifiutati; nessun terminale inventato; zero spool dopo lo shutdown |

Il primo tentativo del test sulle richieste stale si è bloccato. Il thread
di test era andato in panic dentro `thread::scope` prima di fermare la
tempesta, e uno dei sei thread restava in ciclo. La causa del panic era il
mio oracolo, che non accettava `IPC_BUSY`. Ho corretto entrambi i punti: la
guardia `Stop` ferma la tempesta anche durante un unwind, e `serial`
gestisce `IPC_BUSY` come risposta lecita. Il prodotto non c'entrava.

## Bound delle risorse e shutdown nel dispatcher

`lifecycle_measurement_through_the_dispatcher`, ricevuta
[dispatcher-measurement.json](T-MIG-P7-05-lifecycle/dispatcher-measurement.json).
60 cicli su 100k diagnostiche (run ≈296 ms), tre tipi a rotazione: run
completata e letta (query, 20 pagine, query filtrata), cancel a un terzo
della run, query filtrata lasciata in costruzione quando la run successiva
sostituisce il report.

| Misura | Esito |
|---|---|
| Thread del processo | 2–3 (il terzo è la query lasciata in costruzione, raccolta al ciclo dopo); massimo dell'ultimo terzo ≤ primo terzo |
| Descrittori aperti | 5–6, stesso oracolo |
| Spool dell'istanza | sempre 1 |
| RSS | 25,4 MiB al primo ciclo, poi 30,3 MiB stabili: massimo 30.276 KiB nel primo e nel secondo terzo, 30.280 nell'ultimo |
| Shutdown dopo i cicli | 3,1 ms; dopo, 2 thread e 4 descrittori, zero spool |

Indagine sulla RSS. Una prima versione registrava un oggetto JSON per ciclo
e mostrava ≈1,9 KiB per ciclo di crescita lineare, anche su 300 cicli. Con
`malloc_stats()` di glibc la memoria in uso cresceva di ≈2 KB per ciclo in
tutti e tre i tipi: era il registro dei campioni stesso. Con i campioni
preallocati a dimensione fissa, su 200–600 cicli per tipo la RSS resta
piatta (+4 KiB su 200 cicli annullati, +24 KiB su 550 cicli completi). La
memoria in uso converge: incrementi per 50 cicli scesi da 5 KB a 0–2 KB,
anche negativi. Nessun leak nel prodotto. La sonda era temporanea e non è
nel commit.

Shutdown con 1M diagnostiche (run ≈2,4 s), `close()` e poi `shutdown()`
come fanno la chiusura della finestra e l'evento Exit, n=5 per scenario:

| Scenario | p50 / max | Note |
|---|---|---|
| Configurato, nessuna run | 0,01 / 0,01 ms | nessuno spool |
| Run attiva al 40% | 33,0 / 35,3 ms | cancel, join del worker, rimozione dello spool parziale |
| Report pubblicato | 38,7 / 41,9 ms | rimozione dello spool da ≈344 MB |
| Query filtrata in costruzione | 36,7 / 43,9 ms | cancel e join della query, poi lo spool |

`close()` da solo costa ≤ 1 µs. In tutti i casi non resta nessuno spool.

## Binario di prodotto (WebKitGTK)

Binario `e430a107a763b9aed885a5540d726da409d3f88ac69ef504cf2605ccc7fa3a02`,
[ricevuta](T-MIG-P7-05-lifecycle/native-receipt.json). Una sessione per
ripetizione, n=5, chiusura della finestra tramite compositor. Il tempo
parte dal dispatch di Hyprland (4,7–11,8 ms, compreso).

| Stato alla chiusura | Chiusura → uscita p50 / max | → fine dei discendenti p50 / max |
|---|---|---|
| A riposo | 85,6 / 87,9 ms | 86,1 / 88,2 ms |
| Run 1M attiva (spool presente, non pubblicato) | 78,2 / 90,8 ms | 79,1 / 94,3 ms |
| Risultati 300k aperti, riga selezionata | 129,9 / 134,8 ms | 130,7 / 137,9 ms |

Tutte le 15 sessioni escono con codice 0, senza spool in TMPDIR e con i
processi WebKit terminati. Su stderr compare il `Gtk-CRITICAL
WIDGET_REALIZED_FOR_EVENT` già presente nelle ricevute di P7-03 e P7-04: è
il file chooser GTK pilotato con tasti sintetici.

Nota in Risultati sul binario reale
([ricevuta](T-MIG-P7-05-lifecycle/capture-receipt.json)): due run dello
stesso file da 5M record. La cattura durante la seconda run mostra il
report della prima con la nota
([cattura](T-MIG-P7-05-lifecycle/previous-report-during-run-1366x768.png)).
Dopo la pubblicazione della seconda, segnalata dalla rimozione dello spool
della prima, la nota non c'è più
([cattura](T-MIG-P7-05-lifecycle/latest-report-after-run-1366x768.png)).

## Review Codex round 1: APPROVED con R1

Rapporto `lintra-review-handoffs/T-MIG-P7-05-CODEX-REVIEW.md` su `609ca9c`.

| Rilievo | Esito |
|---|---|
| R1 MINOR: nel test di cancel `previous` partiva da `None`, così il report di warmup pubblicato da `run_duration` non veniva registrato. Se tutte le 30 run venivano annullate (caso 30/0 già osservato), il controllo sul report precedente non scattava mai | Corretto su richiesta dell'autore prima dell'integrazione. `run_duration` restituisce anche la run di warmup, che diventa il report precedente iniziale. Ogni round annullato ora interroga quel report e ne verifica identità (`run`) e conteggio. Gli altri chiamanti usano `.0` e si comportano come prima |

Le ricevute di misura e `tools.sha256` restano quelle prodotte da
`lifecycle.rs` a `609ca9c`. La correzione non cambia il codice della misura.
Verifiche dopo la correzione (log in `~/.cache/lintra-p705-out/r2/`):
`cargo fmt --check` PASS (0); `cargo test --locked --release …` PASS (0),
98 passed, 4 ignored; test di cancel PASS (0), 28 annullate e 2 complete;
clippy `--all-targets -D warnings` PASS (0). Prodotto invariato (modulo
`#[cfg(test)]`), quindi niente nuova build né campagna nativa. Il delta non
ha avuto una seconda review Codex: l'autore ha autorizzato l'integrazione
dopo la correzione.

## Test

| Comando | Esito |
|---|---|
| `npm run lint` | PASS (0) |
| `npm test` | PASS (0), 200 test (198 + 2) |
| `npm run build` | PASS (0) |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS (0) |
| `cargo test … --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 2` | PASS (0), 98 passed, 4 ignored |
| `cargo clippy … --all-targets … -- -D warnings` | PASS (0) |
| `cargo build … --release …` | PASS (0), binario `e430a107…` |
| `python3 tests/security_audit.py` | PASS (0), `PRODUCTION_POLICY_AUDIT_PASS` |
| `python3 tests/native_smoke.py <bin>` | PASS (0), sul compositor (Xvfb non installato) |
| `python3 tests/lifecycle_native.py --self-test` | PASS (0) |
| Misura del dispatcher (`LINTRA_LIFECYCLE_OUT=… cargo test … lifecycle_measurement -- --ignored`) | MEASURED, oracoli rispettati |
| `lifecycle_native.py <bin> <out>` / `--capture` | PASS (0) / PASS (0) |
| Mutazione: `previousReportShown` sempre `false` | il nuovo test del reducer fallisce |
| Windows/WebView2, CI remota | NOT_RUN (checkpoint del blocco P7) |

Hash degli strumenti che hanno prodotto le evidenze:
[tools.sha256](T-MIG-P7-05-lifecycle/tools.sha256). `npm ci` è bloccato
da engine-strict (Node 26.13.1 contro il pin 26.13.0): `node_modules`
copiati da P7-04, stesso lockfile.

## Rischi residui

- Una sola macchina Linux non isolata; nessuna misura Windows.
- Le durate dello shutdown non hanno una soglia ratificata: le riporto e
  basta.
- I test di race provano gli interleaving che lo scheduler produce, non
  tutti quelli possibili. Gli oracoli valgono per ogni interleaving, ma un
  caso raro può non comparire.
- Nel prodotto le chiamate IPC sono serializzate da Tauri: `IPC_BUSY` nei
  test viene dai thread del banco, non dal renderer.

Prossime tecnicamente disponibili: T-MIG-P7-06; T-MIG-P7-07 richiede anche
P7-03 e P7-04 (DONE) e questa task.

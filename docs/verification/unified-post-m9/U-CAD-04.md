# U-CAD-04 — Origini C1, omissioni e consenso

Data 7 dicembre 2026. Stato: **DONE** (review Codex round 2 APPROVED su
`9762137`, integrazione autorizzata il 9 dicembre). Gate G-CADUI1 NOT_VERIFIED,
aggregato con U-CAD-03. Prerequisito U-CAD-03 DONE (chiusura `42c000d`).
Branch `work/U-CAD-04` da `integration` `42c000d`, worktree
`/home/alberto/Desktop/LINTRA/lintra-u-cad-04`.

Acceptance (prompt): «Origini, provenance, omissioni esatte, PROCEED non
equivale Complete».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-04.md`; `MASTER_PLAN_UNIFICATO.md`
  riga U-CAD-04;
- [U-CAD-01](U-CAD-01.md): «Valori di correlazione delle origini C1… non devono
  passare dal JS — U-CAD-04»;
- ratifica C1 (`docs/verification/ADR-HISTORY-EXISTENCE-001-C1-ratification.md`):
  un'origine qualificata dichiara namespace/evento, periodo, fonte
  verificabile con hash, responsabilità; senza, nessun False (resta Unknown);
- [HISTORY.md](../../migration/ipc-v1/HISTORY.md) di U-CAD-02/03;
- codice: `HistoricalOriginAttestation::from_document`,
  `MissingTraceProceedConsent::new`, `validate_snapshot` (consenso esatto,
  PROCEED mai approvabile), `HistoryCollector` (`exists`, `finish_pass_one`),
  `native_picker::confirm`.

## Decisioni dell'autore (7 dicembre 2026)

Le specifiche non dicevano come l'operatore indica l'evento di un'origine,
visto che i valori di correlazione non possono passare dal JS. Le domande
sono state poste all'autore, che ha deciso:
1. **Selezione degli eventi Unknown nella GUI**, senza file JSON da
   preparare a mano. Autorizzate estensioni circoscritte di core e IPC: Rust
   possiede identificativi e attestazioni, React usa handle opachi, nessuna
   modifica della semantica normativa, vincoli di U-CAD-01 intatti.
2. **L'elenco è un sottoprodotto della stessa run.** Il producer della run
   arriva con U-CAD-05, che dipende da U-CAD-04: una passata di scoperta
   separata avrebbe anticipato la scelta degli input di U-CAD-05 e letto gli
   input due volte. Qui il core restituisce l'elenco dalla run stessa e il
   backend lo conserva per la run successiva; in produzione resta vuoto
   finché U-CAD-05 non pubblica, come lo slot del candidato di U-CAD-02.
3. **Riconoscimento in un dialogo nativo.** Il JS vede riferimento opaco,
   collegamento, tracciato e righe dell'input (già ammesse per le
   diagnostiche). Prima della conferma, Rust mostra in un dialogo nativo,
   fuori dalla webview, nomi e valori dei campi di correlazione con periodo,
   riferimento, responsabile e SHA-256.

## Cosa è stato fatto

**Core** (aggiunte, nessun cambio di semantica)
- `MissingHistoricalOrigin` (`src/application/history_existence.rs`):
  - entità citate da record sorgente della run, senza iniziale viva e senza
    origine, né in archivio né attestata con la run. Sono esattamente le
    entità per cui `exists` risponde Unknown senza guardare i periodi;
  - espone collegamento, tracciato sorgente e righe;
  - `correlation_display` serve solo alla conferma nativa; il `Debug` non
    stampa i valori;
  - `attest` costruisce l'attestazione con `from_document` dai valori del
    record stesso, con l'orario passato dal chiamante (`SystemTime`).
- `HistoryCollector`: per ogni entità sorgente conserva la prima chiave di
  correlazione e calcola l'elenco dopo PASS1 (`missing_origins`).
- `validate_snapshot_with_missing_origins`
  (`src/application/snapshot_validation.rs`): riempie l'elenco dopo la
  valutazione degli input, qualunque sia l'esito. `validate_snapshot` delega
  a questa funzione con un elenco scartato, quindi i due percorsi non possono
  divergere. Export in `src/lib.rs`.

**Desktop** (`apps/lintra-desktop/src-tauri/src/history/origins.rs`)
- `Origins`, dentro `Preflight`: si azzera con una nuova chiave o un nuovo
  archivio. Funzioni per U-CAD-05:
  - `publish(archive_ref, scope, periodo, elenco, tracce assenti)`;
  - `attestations(archive_ref, scope)`;
  - `consent(archive_ref, scope)`.
- Cinque operazioni additive:
  - `history_origins_page`;
  - `history_origin_attest`;
  - `history_origin_withdraw`;
  - `history_omissions_state`;
  - `history_omissions_consent`.
- Instradamento in `state.rs` e `Configuration::history_origins`. Il trait
  `EvidenceDialogs` è implementato da `WindowNative` con
  `native_picker::pick` e `native_picker::confirm`; non servono permessi
  Tauri nuovi.
- Fuzz IPC: da 39 a 44 seed, uno per operazione.

**Client** (`apps/lintra-desktop/src/ipc.ts`): `historyOriginsPage`,
`historyOriginAttest`, `historyOriginWithdraw`, `historyOmissionsState`,
`historyOmissionsConsent`. Hanno decoder stretti e validano le richieste
prima dell'invio.

**Documenti:** sezione U-CAD-04 in `HISTORY.md`, README del desktop.

**Interfaccia visiva:** non c'è ancora una pagina CAD in React. U-CAD-02 e
U-CAD-03 hanno consegnato solo client e decoder, e la preview arriva con
U-CAD-05. Il pannello delle origini va con quella pagina, quando esiste una
run da cui l'elenco nasce. Qui il contratto, il backend e il client sono
completi e provati.

## Come l'operatore riconosce l'evento senza esporlo al JS

- **Citazione per riferimento e righe.** Ogni evento ha un `origin_ref`
  opaco: un nonce di 128 bit, nuovo a ogni pubblicazione. Il JS vede anche
  gli ID di collegamento e tracciato dello schema e le righe dell'input che
  lo citano (prime 8 più il totale). Le righe identificano il record nel file
  che l'operatore ha scelto.
- **Conferma nativa.** È l'unico punto in cui compaiono i valori di
  correlazione: nomi e valori dei campi, poi periodo, riferimento,
  responsabile, SHA-256. La scelta predefinita è Annulla. È la
  stessa conferma nativa già usata dall'export.
- **Nessuna associazione sbagliata possibile:**
  - l'attestazione nasce dai valori del record elencato, non da testo
    digitato;
  - il documento si sceglie in un dialogo nativo, viene letto da Rust e deve
    avere l'hash dichiarato;
  - un'origine successiva al periodo della run è rifiutata prima di ogni
    dialogo;
  - un riferimento di un'altra pubblicazione, di un altro archivio o mai
    pubblicato è `IPC_STALE_CONTEXT`;
  - un evento già attestato non si riattesta senza ritiro;
  - un altro scope scarta tutte le attestazioni.
- **Nessun file chiave come prova.** Un file caricato come chiave non viene
  mai letto come documento (`document_is_key`, prima della lettura). Così
  nessuno può confrontare l'hash della chiave con un valore indovinato.

## Compatibilità con U-CAD-05

- Nessuna dipendenza circolare. U-CAD-05 chiamerà
  `validate_snapshot_with_missing_origins` passando `attestations` e
  `consent`, poi `publish` con l'elenco e le tracce assenti che calcola dagli
  input. Lo scope è una stringa calcolata da Rust su namespace e periodo.
- Nessuna logica duplicata. L'elenco viene dalla stessa run che valuta gli
  input; il consenso resta verificato dal core (`consent.traces() == absent`)
  e l'attestazione da `from_document`.
- Lo slot del candidato (U-CAD-02) non cambia.

## Criteri di accettazione

| Criterio | Evidenza | Esito |
| --- | --- | --- |
| Origini | il core elenca l'evento Unknown; l'attestazione costruita dall'elenco porta la run successiva al verdetto C1 (`E_CAD_INITIAL_EVALUATION_REQUIRED`) e l'evento esce dall'elenco; un'iniziale viva non elenca nulla (`missing_origin_is_listed_by_the_same_run_and_its_attestation_resolves_it`, profilo CAD a 83 campi) | PASS |
| Provenance | hash del documento verificato dal core (hash diverso rifiutato); riferimento, responsabile e periodo obbligatori; periodo oltre la run rifiutato sia dal core (`InvalidRequest`) sia dal backend prima dei dialoghi; conferma nativa esplicita; nessun file chiave come prova (`an_origin_is_attested_only_for_the_listed_event_after_native_checks`) | PASS |
| Omissioni esatte | le tracce assenti sono quelle calcolate da Rust; il consenso si costruisce solo con quelle e solo con `PROCEED` letterale; tracce diverse alla pubblicazione successiva lo annullano (`consent_names_exactly_the_absent_traces_and_proceed_stays_partial`) | PASS |
| PROCEED ≠ Complete | la run senza la traccia T, con quel consenso, è accettata dal core e resta Partial (stesso test desktop); i test preesistenti del core, ad esempio `missing_b2_is_partial_with_exact_consent_and_cannot_publish_facts`, restano verdi | PASS |
| Niente correlazione nel JS | la pagina serializzata non contiene il valore dell'evento; i valori compaiono solo nel testo della conferma nativa; decoder TS che rifiutano campi in più (`correlation`) | PASS |

## Verifiche

CI locale Linux sul sorgente finale, con i comandi delle workflow (script
`~/.cache/lintra-u-cad-04-tmp/ci.zsh`, riepilogo `ci.summary`, log `ci-*.log`):

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1075 test default, nessun fallimento |
| desktop: fmt, test release | PASS, 118 test, 4 ignorati preesistenti |
| desktop: Clippy `--all-targets -D warnings`, build release | PASS |
| `xtask verify-artifact`, smoke nativo Wayland | PASS |
| Node: lint, test, build | PASS, 216/216 |
| `verify_contract`, `verify_detail`, `verify_export`, `verify_lifecycle`, `verify_paging`, `verify_parity`, `verify_progress` | PASS |
| `verify_full_contract.py` | FAIL preesistente: stesso errore su `tests/cli_full.rs` già presente su `integration` (registrato in U-CAD-03); questa task non tocca quel file |
| `check_unified_plan.py`, `check_workspace.py`, unittest degli script, `git diff --check 42c000d` | PASS |
| CI remota | NOT_RUN (nessun push) |
| Windows | NOT_RUN: la conferma nativa è la stessa funzione già usata dall'export; nessun codice dipendente dalla piattaforma |

## Test di mutazione

Ogni mutazione è stata applicata, il test ha fallito e il file è stato
ripristinato. Log in `~/.cache/lintra-u-cad-04-tmp/mutation-<n>.log`.

| # | Mutazione | Test che fallisce |
| --- | --- | --- |
| 1 | il core elenca anche le entità già attestate | `missing_origin_is_listed_…` |
| 2 | nessun rifiuto del file chiave come prova | `an_origin_is_attested_only_…` |
| 3 | nessun controllo del periodo prima dei dialoghi | `an_origin_is_attested_only_…` |
| 4 | consenso con qualunque testo non vuoto | `consent_names_exactly_…` |
| 5 | attestazione senza conferma nativa | `an_origin_is_attested_only_…` |

## Limiti e rischi

- **Nessun flusso completo nell'app.** Fino a U-CAD-05 nessuna run pubblica
  l'elenco, che in produzione resta vuoto. G-CADUI1 resta NOT_VERIFIED.
- **Testo della conferma su schermo.** Mostra identificativi d'evento, come
  già fa il dettaglio diagnostico per la riga selezionata (DETAIL.md). Non
  entra in log, report o IPC.
- **Documento letto per intero in memoria**, fino a 64 MiB, solo per l'hash;
  non viene conservato. Il limite è una scelta tecnica di questa task.
- **Origini mai persistite qui.** L'attestazione entra nell'archivio solo con
  l'approvazione dello snapshot (U-CAD-06), come già nel core.
- La conferma nativa su Windows non è stata eseguita in questa task: usa la
  stessa funzione già qualificata per l'export.

## Rework round 1

Rapporto: `lintra-review-handoffs/U-CAD-04-CODEX-REVIEW.md`, round 1
(CHANGES_REQUESTED). Tre rilievi, tutti fondati e accolti.

| Rilievo | Correzione |
| --- | --- |
| R1-01 MAJOR: un NUL nella correlazione tronca la conferma nativa (`MessageBoxW` legge fino al NUL) | `correlation_display` restituisce `DiagnosticValue` reso con `render_diagnostic_value` nella codifica dello schema, il renderer delle diagnostiche: controlli (NUL compreso) e barre rovesciate escapati, byte esatti in esadecimale quando il testo è escapato o non decodificabile. La conferma mostra il valore escapato e, se presente, l'esadecimale. L'attestazione usa ancora i byte originali |
| R1-02 MAJOR: un documento FIFO blocca il thread IPC in `File::open` | il tipo si controlla con `fs::metadata` prima di aprire: un non-file è `document_unavailable` subito. Resta il controllo sul file aperto. Un file scambiato fra controllo e apertura richiede lo stesso account dell'operatore, che può comunque fermare l'applicazione: non è un confine di sicurezza |
| R1-03 MINOR: un `origin_ref` di una pubblicazione precedente ritira ancora l'attestazione | `publish` conia un riferimento nuovo per ogni evento attestato conservato e un `omission_ref` nuovo per il consenso conservato: i riferimenti precedenti sono `IPC_STALE_CONTEXT`. Attestazioni e consenso restano nello stesso scope |

Regressioni:
- `controls_in_the_event_are_escaped_in_the_native_confirmation`: fixture del
  probe di Codex (evento UTF-8 `A\0B` senza vincolo lessicale). La conferma non
  contiene NUL né altri controlli; mostra `A\0B`, `41 00 42`, responsabile e
  SHA-256; la run successiva con l'attestazione risolve l'evento;
- `a_non_regular_document_is_refused_without_blocking` (Unix): FIFO senza
  scrittore, risposta entro 5 secondi, `document_unavailable`, nessuna
  conferma aperta. Se la regressione tornasse, il test apre uno scrittore
  dopo il timeout, così nessun thread resta bloccato;
- test esistenti estesi: dopo la ripubblicazione, il vecchio `origin_ref` e il
  vecchio `omission_ref` sono `IPC_STALE_CONTEXT`, i nuovi funzionano e
  attestazione e consenso sono conservati.

Mutazioni, tutte colte, poi sorgente ripristinato
(`~/.cache/lintra-u-cad-04-tmp/r1-mutation-*.log`):
- valori non escapati;
- nessun controllo prima dell'apertura (il test fallisce per timeout, poi
  rilascia la FIFO);
- `origin_ref` conservato;
- `omission_ref` conservato.

CI locale del rework, sorgente finale (`r1-ci.zsh`, `r1-ci.summary`,
log `r1-*.log`): tutto PASS come nella tabella «Verifiche»:
- core 1075 test;
- desktop 120 test, 4 ignorati preesistenti;
- Node 216/216;
- Clippy, build, `verify-artifact`, smoke, verificatori, piano, workspace e
  `git diff --check 42c000d`.

`verify_full_contract.py` dà lo stesso FAIL preesistente. CI remota e
Windows: NOT_RUN.

## Chiusura

Review Codex round 2 **APPROVED** su `9762137` (verifiche del 7 dicembre,
rapporto completato il 9): R1-01, R1-02 e R1-03 chiusi, nessun nuovo
BLOCKER, MAJOR o MINOR. Verifiche indipendenti di Codex: harness dei moduli
nativi 23 PASS (regressioni NUL e FIFO comprese), `cad_history_runtime` 10
PASS con un test prestazionale ignorato, Node `history.test.mjs` 9/9, quattro
probe indipendenti (escaping e identità, FIFO, rinnovo di origini e consenso)
PASS, `verify_contract.py`, `check_unified_plan.py` e `git diff --check`
PASS.

Restano:
- NOT_VERIFIED: sostituzione ostile del documento fra il controllo del tipo
  e l'apertura (stesso account dell'operatore; descritta nel rework, nessuna
  eccezione di sicurezza approvata);
- flusso run → elenco → attestazione → nuova run e pannello React, assegnati
  a U-CAD-05; fino ad allora il registro resta vuoto in produzione;
- `verify_full_contract.py` FAIL preesistente, fuori dalla CI e dallo scope;
- CI remota, Windows, riproducibilità e dialoghi nativi reali NOT_RUN.

Integrazione autorizzata dall'autore il 9 dicembre: fast-forward di
`integration` da `42c000d` a `9762137`, nessun push.

## Prossima task

U-CAD-05 (Preview e gating Unknown/Partial; dipende da U-CAD-04, ora DONE).

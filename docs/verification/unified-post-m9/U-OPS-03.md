# U-OPS-03 — Permessi OS e continuità file locali

Data 11 dicembre 2026. Stato: **IN_REVIEW**. Gate G-OPS1 (con U-OPS-04 e
U-OPS-05, già DONE): esito proposto in «Gate G-OPS1».
Prerequisito U-OPS-02 DONE. Branch `work/U-OPS-03` da `integration`
`85ad440` (chiusura U-CAD-09), worktree
`/home/alberto/Desktop/LINTRA/lintra-u-ops-03`.

Acceptance (prompt e master §11): «ACL/ownership corrette su Windows/Linux
target; nessun nuovo crypto/password custom». D03: dati, database, spool e
output su filesystem locale dell'utente in cartelle per account, protezione
ordinaria dell'OS, nessuna cifratura applicativa né password di cartella.
Master §6: «DB, spool, cache di lavoro, configurazione e snapshot sotto
directory per-account dell'OS; cartella selezionabile solo con controllo di
permessi/ownership e prevenzione dell'overwrite accidentale»; §8: dati in
`%LOCALAPPDATA%/Lintra`.

Fonti: prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-OPS-03.md`;
`MASTER_PLAN_UNIFICATO.md` §§3 (D03, D14), 6, 8, 11; ratifica D03;
`docs/LOCAL_DATA_INVENTORY.md`; dossier [U-OPS-02](U-OPS-02.md),
[U-OPS-04](U-OPS-04.md), [U-OPS-05](U-OPS-05.md),
[T-MIG-P7-03](T-MIG-P7-03.md), [T-MIG-P7-08](T-MIG-P7-08.md),
[T-MIG-P8-04](T-MIG-P8-04.md), [U-CAD-01](U-CAD-01.md),
[U-CAD-03](U-CAD-03.md), [U-CAD-07](U-CAD-07.md), [G-CADUI3](G-CADUI3.md);
codice `src/persistence/file_security*.rs`, `src/persistence/sqlite/mod.rs`,
`apps/lintra-desktop/src-tauri/src/{main,state,configuration,jobs}.rs`,
`history/{preflight,read,run,approval}.rs`.

## Storia

L'11 novembre la task era stata messa in **WAITING_INTEGRATION**. Il core
aveva già i controlli: `file_security::root` crea una root privata esplicita
e la apre senza riparare i permessi (Unix 0700/0600, proprietario, link e
filesystem; Windows DACL protetta utente/System, rifiuto dei reparse point;
CI42990775714 su `cb70bee`). Mancava un'app Tauri che li usasse. Dopo la
migrazione (G-MIG-9) e lo storico CAD (U-CAD-01…09) l'app c'è: gli spool
stavano nella cartella temporanea di sistema e gli archivi dove li sceglieva
l'operatore, con la radice per account rinviata qui da U-CAD-01, U-CAD-03,
U-CAD-07 e G-CADUI3.

## Decisioni dell'autore (11 dicembre 2026)

1. Superfici collegate alla radice per account: **solo lo spool** (run,
   audit storici, temporanei XLSX). Report, chiave e dialogo dell'archivio
   restano come sono, senza una cartella di partenza imposta.
2. **L'app crea archivi nuovi**, solo in `<radice>/archives/<nome>`.
3. Prova Windows 11 nella **VM con due account standard**.
4. **Push del solo branch** `work/U-OPS-03` con `ci.yml` e `desktop.yml`
   (installer); nessun push di `integration`.

## Cosa cambia

| File | Cambio |
|---|---|
| `src/persistence/mod.rs`, `src/lib.rs` | API additiva `PrivateDirectory::provision`: lo stesso confine della root di un archivio (`file_security::root(path, true)`). Crea l'ultima componente privata se manca, rifiuta e non ripara una cartella esistente non privata, tiene l'handle aperto (su Windows senza condivisione in cancellazione). `Debug` senza percorso. Nessun nuovo crypto |
| `apps/lintra-desktop/src-tauri/src/account.rs` (nuovo) | `AccountData`: radice `Lintra` nella cartella dati locale dell'account (`%LOCALAPPDATA%` su Windows, `$XDG_DATA_HOME` o `~/.local/share` su Linux), con `spool` e `archives` come `PrivateDirectory`. Su Unix una radice mancante nasce 0700; su Windows eredita l'ACL di `%LOCALAPPDATA%`, come `config` e `webview` di P8-04. Motivi `unsafe`, `filesystem`, `unavailable` |
| `main.rs`, `state.rs` | Provisioning nel setup, prima della finestra; l'esito resta in `AppState` per tutta la vita del processo. `app_info.account_data` (campo additivo): `ready` o il motivo, mai un percorso |
| `configuration.rs`, `jobs.rs`, `history/read.rs` | `with_account` collega `spool` a run, anteprime storiche e diff, e `archives` alla creazione. `jobs::spool_parent`: in produzione, senza radice, nessuna run e nessun diff (`IPC_INVALID_STATE`), mai il ripiego sulla temp di sistema condivisa; i test unitari senza radice continuano a usarla |
| `history/preflight.rs` | `history_archive_create {schemaVersion, name}`: nome di una sola cartella (1–64 caratteri ASCII fra lettere, cifre, `-`, `_`, iniziale alfanumerica, niente nomi di dispositivo Windows), chiave già caricata, `SQLitePersistenceAdapter::create` in `archives/<nome>`; l'archivio creato diventa quello verificato. Nuovo motivo `archive_exists`: il core non scrive sopra un archivio |
| `disclosure.rs` | I limiti della voce `history_archive` dicono che un archivio nuovo si crea solo nella cartella dell'account e che la chiave resta dove la sceglie l'operatore |
| `src/ipc.ts`, `historical.ts`, `History.tsx`, `AppShell.tsx`, `shell.ts`, `main.tsx` | Decoder stretto di `account_data` e di `history_archive_create` (nome controllato prima dell'invio); campo «Nuovo archivio» e pulsante «Crea l'archivio» nella card «Chiave e archivio»; avviso `role="alert"` sopra Analisi e Storico quando la radice non è utilizzabile |
| Test | Core: `private_directory_is_created_private_reopened_and_never_repaired`. Desktop: `account::tests` (3), nome e creazione in `history/preflight.rs` (2), `app_info` e configurazione in `state.rs` (2), `spool_parent`, seed fuzz (56 operazioni). Lo scenario CAD83 gira ora con la radice per account e controlla che lo spool del report stia in `Lintra/spool` e sparisca alla chiusura. Node: decoder, creazione, vista, avviso. Trascrizione CAD83 e vettori IPC rigenerati: cambia solo `app_info` |
| Documenti | `docs/migration/ipc-v1/HISTORY.md`, README dell'app, `LOCAL_DATA_INVENTORY.md`, nota in `G-CADUI3.md`, questo dossier, stato unificato |

Non cambiano: protezione delle identità (HMAC esistente), formati
d'archivio, schemi, regole normative, permessi Tauri, workflow, installer,
dipendenze e lock.

## Verifiche

Da completare con CI locale, VM e CI remota.

## Gate G-OPS1

Da completare.

## Limiti

Da completare.

## Prossima task

Da completare.

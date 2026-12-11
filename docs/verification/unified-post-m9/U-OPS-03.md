# U-OPS-03 — Permessi OS e continuità file locali

Data 11 dicembre 2026. Stato: **DONE** (review Codex round 2 APPROVED,
integrazione autorizzata). Gate G-OPS1 (con U-OPS-04 e U-OPS-05): **PASS
con limiti**, vedi «Gate G-OPS1» e «Chiusura».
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
| `src/persistence/mod.rs`, `src/lib.rs` | API additiva `PrivateDirectory::provision`: lo stesso confine della root di un archivio (`file_security::root(path, true)`). Crea l'ultima componente privata se manca, rifiuta e non ripara una cartella esistente non privata. `Debug` senza percorso. Nessun nuovo crypto |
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

### Locali (CachyOS, albero di `f0944f7`)

Script `~/.cache/lintra-u-ops-03-tmp/ci.zsh` (passi di `ci.yml` e
`desktop.yml`, Node 26.13.0 ufficiale, rimappatura dei percorsi):

| Passo | Exit | Risultato |
|---|---|---|
| core fmt, Clippy (default e `--all-features`, `-D warnings`) | 0 | |
| core test default / `--all-features` / `--no-default-features` | 0 | 1082 / 1090 / 1082 passati, 8 ignorati preesistenti |
| `npm run lint`, `npm test`, `npm run build`, `npm run build:cad-gui` | 0 | 249/249 |
| desktop fmt, test, Clippy `--all-targets -D warnings`, build | 0 | 162 passati, 5 ignorati (preesistenti e test GUI) |
| `cad_gui -- --include-ignored` con Chromium | 0 | 1 passato: l'app React vera completa CAD83 |
| `cargo xtask verify-artifact --product desktop` | 0 | |
| `native_smoke.py` (Wayland) | 0 | `LINTRA_DESKTOP_READY` |
| `security_audit.py` | 0 | `PRODUCTION_POLICY_AUDIT_PASS` |
| `verify_*.py` di `docs/migration/ipc-v1` | 0, tranne `verify_full_contract.py` 1 | FAIL **preesistente**: stesso assert su `tests/cli_full.rs` su `85ad440`/U-CAD-09 |
| `check_unified_plan.py`, `check_workspace.py`, test degli script | 0 | |
| `git diff --check 85ad440` | 0 | |

Due passi dello script (`account-provisioned`, `account-not-repaired`)
erano scritti male: `native_smoke.py` imposta una sua `XDG_DATA_HOME` dentro
`/tmp`, quindi la cartella che controllavano restava vuota. Rifatti
lanciando l'eseguibile release direttamente con le cartelle XDG su btrfs
(`~/.cache/lintra-u-ops-03-tmp/account_smoke.py`, log `ci2-account-*.log`):
`Lintra`, `spool`, `archives` nascono `700` dell'utente, vuote; dopo
`chmod 755` di `spool` l'app riparte e `spool` resta `755`.

Dopo `fcd08b4`: core fmt, Clippy `--all-targets -D warnings`, test
`private_directory` e fmt desktop di nuovo exit 0.

### CI remota (push del solo branch e dispatch autorizzati)

- Desktop [48800310191](https://github.com/UraganoAngelina/lintra/actions/runs/48800310191)
  su `f0944f7` con `installer: true`: **success** (Linux build e smoke X11,
  Windows build e test MSVC, installer NSIS).
- CI [48800302256](https://github.com/UraganoAngelina/lintra/actions/runs/48800302256)
  su `f0944f7`: **failure** su `Verify (x86_64-pc-windows-msvc)`, solo il
  nuovo test core: assertiva su un rename che Windows ha permesso (vedi
  «Correzione»). Linux success; i due job di confronto skipped per la
  dipendenza.
- CI [48804223427](https://github.com/UraganoAngelina/lintra/actions/runs/48804223427)
  su `fcd08b4`: **success** in tutti i job (Verify Linux e Windows MSVC,
  riapertura incrociata degli snapshot, confronto dei JSONL).
- Il commit successivo cambia solo documenti ed evidenze: nessun nuovo
  dispatch.

### Correzione `fcd08b4`

Il test del core verificava che su Windows la cartella tenuta da
`PrivateDirectory` non si potesse rinominare né rimuovere, come dice il
commento di `file_security/windows.rs::open_directory` («keep the verified
root pinned»). La CI Windows l'ha smentito: l'handle è aperto con il solo
`FILE_READ_ATTRIBUTES` e Windows applica i controlli di condivisione solo
agli handle con accesso ai dati o in cancellazione, quindi omettere
`FILE_SHARE_DELETE` non blocca nulla. Il test non lo afferma più e la
documentazione di `PrivateDirectory` dice che la verifica vale al
provisioning. Che altri account non possano modificare `Lintra` era qui
un'assunzione non verificata per una cartella già esistente: la review
round 1 (R1-01) l'ha rilevato e da allora è un controllo (vedi «Rework dopo
la review round 1»). Il commento del core sulla root dell'archivio è **preesistente e non
corretto qui** (fuori scope, contratto di persistenza): lo segnalo come
rilievo per una task del core.

### Windows 11 (VM, due account standard)

[Ricevuta](U-OPS-03-evidence/win11/receipt.md), JSON del probe e script in
`U-OPS-03-evidence/win11/` (`SHA256SUMS`). Eseguibile della run Desktop su
`f0944f7` (`5e8411df…`); `fcd08b4` non cambia codice dell'app.

- A (`lintra-agent`) e B (`lintra-test2`): `spool` e `archives` con
  proprietario l'account, **DACL protetta con le sole voci dell'account e
  SYSTEM**; `Lintra` eredita da `%LOCALAPPDATA%` (account, SYSTEM,
  Administrators).
- Elenco di `Lintra`, `spool`, `archives` dell'altro account negato 3/3 in
  entrambe le direzioni.
- `spool` di A allargata a Everyone: l'app parte e non la ripara.
- Sentinella in `archives` di A uguale byte per byte dopo il riavvio.
- Snapshot `LINTRA-U-OPS-03-PRETEST-20261211` ripristinato alla fine.

## Rework dopo la review round 1

Rapporto `lintra-review-handoffs/U-OPS-03.review-1.md` su `58e2a00`,
`CHANGES_REQUESTED`. Entrambi i rilievi sono fondati e sono corretti.

**R1-01 (MAJOR), DACL del contenitore `Lintra` non verificata su Windows.**
Su Windows `check_ancestor` del core non controlla nulla e `create_dir_all`
accetta un `Lintra` esistente così com'è: chi può modificare il contenitore
può rinominare o sostituire `spool` e `archives`, qualunque sia la loro
DACL. Correzione:
- core, API additiva `PrivateDirectory::verify_container(path)`
  (`file_security::container`): niente link o reparse point, una directory;
  - Unix: proprietario l'utente o root, nessun permesso di scrittura per
    gruppo o altri (il bit sticky non basta: non è una cartella condivisa);
  - Windows: proprietario l'utente, LocalSystem o Administrators; DACL non
    nulla; le voci di consenso per chiunque altro possono dare al massimo
    lettura, elenco e attraversamento (`FILE_GENERIC_READ`,
    `FILE_GENERIC_EXECUTE`, `GENERIC_READ`, `GENERIC_EXECUTE`); le voci di
    negazione restano ammesse, ogni altro tipo di voce si rifiuta;
    CREATOR OWNER è ammesso perché vale solo per ciò che crea chi ha già un
    diritto controllato qui;
  - mai riparato. Il confine della root d'archivio e le root già esistenti
    non cambiano: il controllo vale solo dove lo chiama l'app;
- `account.rs`: `Lintra` si controlla dopo `create_root` e prima di creare
  qualunque cartella al suo interno; un rifiuto dà `account_data = unsafe`.
  L'ACL ereditata da `%LOCALAPPDATA%` (utente, SYSTEM, Administrators) passa
  invariata, quindi `config` e `webview` di T-MIG-P8-04 restano come sono;
- test: core `a_container_other_accounts_may_modify_is_refused_and_left_as_found`
  (Unix 0770, 0707, 01777 rifiutati e lasciati com'erano, 0755 accettato,
  link rifiutato; Windows: Users con Modifica o con la sola
  Eliminazione sottocartelle rifiutati, DACL invariata, Users in sola lettura
  accettato, link rifiutato); desktop
  `a_root_other_accounts_may_modify_is_refused_and_left_as_found` (Windows:
  `spool` e `archives` private in un `Lintra` dove Users ha Modifica: `unsafe`,
  `archives` rimossa non viene ricreata, DACL di `Lintra` invariata; con Users
  in sola lettura il provisioning riesce) e `a_widened_directory_is_refused…`
  esteso (Unix 0777, 0770, 01777 lasciati com'erano). I test desktop
  preparano la cartella dati locale con il core, perché `Lintra` erediti
  un'ACL privata qualunque cosa conceda lo spazio di lavoro del runner;
- controllo per mutazione (Linux): con la regola Unix disattivata il test
  del core fallisce.

**R1-02 (MINOR), avviso troppo ampio.** L'elenco delle revisioni e la
ricerca di un record non usano lo spool e non sono bloccati. Testo
dell'avviso, commenti di `AppShell.tsx` e `account.rs` e test Node ora
dicono «analisi, diff delle revisioni né nuovi archivi», cioè quello che il
backend rifiuta davvero; il comportamento non cambia.

### Verifiche del round 2 (`b24a90f`)

- CI locale, stesso script: core 1083 / 1091 / 1083 test (uno nuovo),
  desktop 162 passati e 5 ignorati, `cad_gui` 1 passato, Node 249/249,
  fmt, Clippy, build, `verify-artifact`, smoke, `security_audit`, piano,
  workspace, test degli script, `git diff --check` exit 0;
  `verify_full_contract.py` ancora FAIL preesistente; i due passi account
  dello script ancora scritti male come al round 1, rifatti a mano.
- Eseguibile release Linux (`account_smoke.py`, log `ci3-*.log`): cartelle
  700 alla prima esecuzione; `spool` a 755 lasciata così; con `Lintra` a
  770 e `archives` rimossa l'app parte, `Lintra` resta 770 e `archives` non
  viene ricreata.
- Controllo per mutazione Linux sulla regola Unix del contenitore: il test
  del core fallisce.
- CI [48815502611](https://github.com/UraganoAngelina/lintra/actions/runs/48815502611)
  su `b24a90f`: **success** in tutti i job. Nel job Windows MSVC
  `a_container_other_accounts_may_modify_is_refused_and_left_as_found` e
  `private_directory_is_created_private_reopened_and_never_repaired` passano
  nelle tre esecuzioni della suite (166 passati, 5 ignorati ciascuna).
- Desktop [48815508721](https://github.com/UraganoAngelina/lintra/actions/runs/48815508721)
  su `b24a90f` con installer: **success**; nel job Windows
  `account::tests::a_root_other_accounts_may_modify_is_refused_and_left_as_found`
  passa (159 passati, 4 ignorati).
- VM non rieseguita: il caso negativo di R1-01 è provato dal test Windows
  della CI sul codice dell'app; le prove VM del round 1 (configurazione
  normale, `spool` allargata) restano valide per ciò che esercitano.

## Gate G-OPS1

G-OPS1 aggrega U-OPS-03, U-OPS-04 (DONE) e U-OPS-05 (DONE). Con questa task
l'acceptance di U-OPS-03 è soddisfatta su Linux (CachyOS, test e
eseguibile) e su Windows 11 (VM, due account; test MSVC in CI). Alla chiusura,
dopo la review round 2 APPROVED e per decisione dell'autore, **G-OPS1 PASS
con i limiti di questa task e dei dossier U-OPS-04 e U-OPS-05**.

## Limiti

1. Il dialogo «Scegli l'archivio» non parte da `archives` (decisione
   dell'autore): per riaprire dopo un riavvio un archivio creato dall'app
   l'operatore lo cerca in `%LOCALAPPDATA%\Lintra\archives`. La disclosure
   lo dice.
2. Report, chiave e destinazioni XLSX restano dove li sceglie l'operatore,
   con i controlli già esistenti (U-OPS-04, U-OPS-05).
3. Gli spool lasciati da un crash restano in `spool` (D05): l'app non li
   cancella all'avvio.
4. Linux: `check_filesystem` accetta solo ext4 e btrfs, e la radice si
   rifiuta se un antenato della home è un link simbolico. Su tmpfs (es.
   `XDG_DATA_HOME` in `/tmp`, come nello smoke ufficiale) la cartella è
   `filesystem`: la finestra parte, le run no. Lo smoke ufficiale prova
   solo l'avvio, non che la cartella sia pronta.
5. Su Windows la cartella non è bloccata contro rename o rimozione dello
   stesso account mentre l'app gira (vedi «Correzione»). Il contenitore
   `Lintra` si controlla una volta, all'avvio; gli antenati sopra
   `Lintra` (`%LOCALAPPDATA%` e il profilo) restano quelli dell'OS e non
   si controllano su Windows, come per la root d'archivio.
6. Nessuna prova GUI della creazione di un archivio né dell'avviso: il
   probe `cad_gui` non le esercita; coperte da test Rust e Node.
7. Nella VM l'app è stata avviata da sessioni SSH non interattive: lo smoke
   stampa `LINTRA_DESKTOP_READY` ma il processo non termina da solo (chiuso
   dal probe dopo 90 s). Avvio e chiusura in sessione desktop restano la
   prova di T-MIG-P8-04.
8. `verify_full_contract.py` FAIL preesistente, non legato a questa task.

## Chiusura

- **Review Codex:**
  - round 1 su `58e2a00`: CHANGES_REQUESTED (`U-OPS-03.review-1.md`). R1-01
    MAJOR: contenitore `Lintra` non verificato su Windows. R1-02 MINOR:
    l'avviso dichiarava bloccate anche letture che non usano lo spool;
  - round 2 su `3af91a4`: **APPROVED** (`U-OPS-03.review-2.md`). Entrambi i
    rilievi chiusi; nessun nuovo BLOCKER, MAJOR o MINOR; nessuna condizione
    tecnica prima del merge.
- **Verifiche di Codex nel round 2:**
  - su GitHub, CI 48815502611 e Desktop 48815508721 su `b24a90f`, con la
    regressione del contenitore eseguita in Windows MSVC e Linux;
  - in proprio: Node 249/249 e build; test core del contenitore e di
    `private_directory`; suite desktop release (162 passati, 5 ignorati);
    fmt e `git diff --check 85ad440`.
  - Non ripetuti da Codex: VM, test GUI, smoke, suite complete del core,
    controllo per mutazione.
- **Integrazione autorizzata dall'autore** l'11 dicembre: fast-forward di
  `integration` da `85ad440` a `3af91a4`, nessun push di `integration`
  (`work/U-OPS-03` era già su origin per la CI).
- **G-OPS1 PASS con limiti**, per decisione dell'autore.
- **Restano NOT_RUN:**
  - VM Windows 11 sull'eseguibile di `b24a90f`: il caso del contenitore
    permissivo è provato dalla sola CI Windows Server;
  - prova GUI della creazione di un archivio e dell'avviso.
- `verify_full_contract.py` resta FAIL preesistente (`tests/cli_full.rs`,
  identico alla base).
- Il commento «pinned» di `file_security/windows.rs::open_directory` va
  corretto in una task del core.

## Prossima task

U-OPS-06 (BACKUP-B manuale consistente, G-OPS2): dipendenze U-OPS-03 e
U-OPS-05 DONE, sul percorso verso U-OPS-08, U-REL-01 e U-REL-02. Il 3
dicembre l'autore ha deciso di non avere backup alla prima distribuzione:
la decisione va ridiscussa all'avvio di U-OPS-06. Disponibili anche U-PERF-02
e la ripresa di U-NORM-04 (WAITING_INTEGRATION).

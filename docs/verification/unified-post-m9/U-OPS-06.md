# U-OPS-06 — BACKUP-B manuale consistente

Data 11 dicembre 2026. Stato: **IN REVIEW** (non DONE prima della review
Codex e dell'integrazione autorizzata). Gate G-OPS2 (con U-OPS-07 e
U-OPS-08): **NOT_VERIFIED**, U-OPS-08 manca.
Prerequisiti U-OPS-03 e U-OPS-05 DONE. Branch `work/U-OPS-06` da
`integration` `6937096` (chiusura U-OPS-03), worktree
`/home/alberto/Desktop/LINTRA/lintra-u-ops-06`.

Acceptance (prompt e master §11): «Backup verificato obbligatorio prima
upgrade irreversibile, stop se fallito, no live-copy finta». D07: «backup
manuale consistente e verificato prima di qualunque upgrade storage
potenzialmente irreversibile; […] blocco dell'upgrade se backup non
verificato. Non confondere backup live con copia del database aperto».

Fonti: prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-OPS-06.md`;
`MASTER_PLAN_UNIFICATO.md` §§3 (D07), 9 (GAP-05), 11; `docs/PERSISTENCE_OPERATIONS.md`;
`docs/PERSISTENCE_FORMAT_REGISTRY.md`; `docs/DURABILITY_AND_RECOVERY.md`;
`docs/MANUAL_DATA_MANAGEMENT.md`; `docs/LOCAL_DATA_INVENTORY.md`; dossier
[U-OPS-03](U-OPS-03.md), [U-OPS-05](U-OPS-05.md), [U-OPS-07](U-OPS-07.md),
[T-PERSIST-06](../T-PERSIST-06-metadata.md).

## Stato trovato

- L'unico upgrade di storage irreversibile è `upgrade_storage_v1_to_v2` del
  core: un archivio v2 non è leggibile dalle versioni precedenti. Lo usano solo
  i test, perché né la CLI né il desktop lo chiamano e `open` non fa mai upgrade.
  Prima di questa task partiva senza alcun backup.
- Nessuna API di backup. La documentazione descriveva solo una copia manuale a
  database chiuso (T-PERSIST-12), dichiarando BACKUP-B «da implementare».

## Decisioni dell'autore (11 dicembre 2026)

1. Implementare BACKUP-B, invece di dichiararlo soddisfatto dalla sola
   assenza di upgrade nel prodotto.
2. Il backup si fa dall'app, nella card «Chiave e archivio» della sezione
   Storico: «Crea un backup» sull'archivio verificato, in
   `Lintra/backups/<nome>-<data>`, verificato da Rust, nessun percorso nel
   renderer.

## Cosa cambia

Core (`src/persistence/`):
- `SQLitePersistenceAdapter::backup(destination, key_id, provider) ->
  VerifiedBackup`.
  - **Consistente.** `VACUUM INTO` sulla connessione dell'archivio, sotto il
    lock dell'adapter: una copia transazionale dello stato confermato, mai una
    copia del file aperto (niente live-copy finta).
  - **Privata.** La destinazione deve non esistere (`StorageAlreadyExists`,
    anche se è vuota). È creata come radice d'archivio dal core (0700 o DACL
    protetta), con `lintra.db` vuoto 0600 prima che SQLite lo riempia. Il file
    viene sincronizzato, e su Unix anche la cartella.
  - **Verificata.** La copia è riaperta con `open` e la chiave data: header,
    versione, `quick_check`, audit HMAC della chiave, foreign key. Poi si
    confronta un digest logico (SHA-256 su versione, schema e righe di ogni
    tabella, con tipo e lunghezza) con quello dell'archivio letto subito dopo
    la copia, sotto lo stesso lock. `VACUUM INTO` non può stare in una
    transazione SQLite, quindi una scrittura di un altro processo in
    quell'istante fa fallire la verifica invece di passare inosservata.
  - **Stop se fallisce.** Per ogni errore dopo la creazione la cartella e i
    suoi file vengono rimossi. Se la copia non si riapre o non coincide,
    l'errore è `BackupUnverified`. L'archivio viene solo letto.
- `VerifiedBackup`: il digest è privato, quindi la prova non si può costruire
  né modificare fuori dal core. Ha `format_version()`, e il `Debug` non mostra
  il digest.
- `upgrade_storage_v1_to_v2(&self, backup: &VerifiedBackup)`. Sotto il lock
  esclusivo, se l'archivio è ancora v1, ricalcola il digest. Se non coincide
  con la prova (un backup di altro contenuto, oppure scritture dopo il
  backup) l'errore è `BackupRequired` e non scrive nulla. Un archivio già v2
  resta un no-op idempotente.
- Nuovi `PersistenceError::BackupRequired` e `BackupUnverified`.

Desktop (`apps/lintra-desktop`):
- `account.rs`: la radice per account ha anche `backups`, una
  `PrivateDirectory` come `spool` e `archives`.
- Nuova operazione IPC v1 `history_archive_backup {schemaVersion}`
  (`history/preflight.rs`):
  - Richiede chiave e archivio verificati e la cartella `backups`, altrimenti
    `IPC_INVALID_STATE`. Durante una run storica attiva risponde `IPC_BUSY`.
  - Il nome della cartella è `<nome>-AAAAMMGG-hhmmss` in UTC. `<nome>` è
    quello della cartella dell'archivio se rispetta la regola dei nomi di
    U-OPS-03, altrimenti `archivio`, perché una cartella scelta nel dialogo può
    contenere spazi o dati personali. La data viene da un piccolo helper
    civile, senza nuove dipendenze.
  - Risposta `{schemaVersion, backup:{schemaVersion,name,storage_format}|null,
    rejection}`. I rifiuti sono `backup_exists`, `backup_unverified` e i motivi
    di archivio esistenti. Nessun percorso arriva al renderer. L'archivio
    corrente resta scelto.
  - Aggiunta alla regola Busy (`configuration.rs`), all'elenco del preflight
    (`state.rs`) e ai seed del fuzz (57 operazioni).
- Frontend:
  - `ipc.ts`: `historyArchiveBackup` con decoder esatto, che controlla la
    regola del nome, chiude l'insieme dei rifiuti e accetta o un backup o un
    rifiuto. L'operazione entra nell'allowlist.
  - `historical.ts`: testi dei due rifiuti.
  - `History.tsx`: pulsante «Crea un backup» con nota, abilitato solo con
    archivio verificato e fuori da run o richieste in corso. L'esito compare
    nel messaggio della sezione.
  - `shell.ts`: l'avviso della radice per account non disponibile cita anche i
    backup.

Documentazione: `docs/migration/ipc-v1/HISTORY.md` (operazione, DTO, errori),
README del desktop, `LOCAL_DATA_INVENTORY.md`, `PERSISTENCE_OPERATIONS.md`
(nuova sezione BACKUP-B; la procedura a database chiuso resta per la CLI),
`MANUAL_DATA_MANAGEMENT.md`, `DURABILITY_AND_RECOVERY.md`,
`PERSISTENCE_FORMAT_REGISTRY.md`.

## Test

Core (`src/persistence/sqlite/tests.rs`):
- `a_backup_is_consistent_private_verified_and_never_overwritten`. Un'altra
  connessione ha una scrittura non confermata: il backup contiene lo stato
  confermato e non resta bloccato. Poi verifica 0700/0600, la riapertura, lo
  snapshot uguale, il formato e un `Debug` senza digest. Non si scrive mai su
  una cartella esistente, nemmeno vuota, e un percorso relativo è rifiutato.
- `an_unverified_backup_is_removed_and_leaves_the_archive_as_it_was`. Con una
  chiave errata, e con una copia alterata dopo `VACUUM INTO` (fault di test
  `TamperBackup`, una modifica che `open` accetta), il risultato è
  `BackupUnverified`, la cartella viene rimossa e l'archivio resta identico
  byte per byte.
- `an_upgrade_needs_a_backup_of_the_current_content`. Con il backup di un altro
  archivio e con un backup vecchio (scrittura successiva) il risultato è
  `BackupRequired` e il formato resta 1. Con un backup fresco l'upgrade
  riesce, e il backup resta in formato 1.
- I test di upgrade esistenti (metadata, history, crash, fault, busy) ora
  prendono prima un backup verificato.
- Mutazioni: togliere il confronto del digest nell'upgrade fa fallire il test
  dell'upgrade; togliere il confronto nella verifica del backup fa fallire il
  test della copia alterata.

Desktop:
- `backup_names_are_plain_and_dated_in_utc`: 29/02/2024, 01/03/2000, epoch, e
  nomi non ammessi come spazi, `NUL` o radice.
- `a_backup_of_the_verified_archive_goes_only_to_the_account_backups`:
  - decodifica esatta;
  - `IPC_INVALID_STATE` senza chiave, senza archivio e senza `backups`;
  - backup riaperto dal core con la chiave e archivio corrente invariato;
  - `backup_exists` con i nomi dei secondi successivi già presi, lasciati vuoti;
  - backup aperto con «Scegli l'archivio».
- Account: `backups` provisioning 0700. `state.rs`: messaggio e stato. Fuzz:
  seed nuovo, 57 operazioni.

Node:
- `history.test.mjs`: payload, nome e rifiuti accettati. Sono rifiutati un DTO
  vuoto, un backup insieme a un rifiuto, motivi di altre operazioni, percorsi,
  nomi fuori regola, campi in più e un formato non testuale.
- `history-view.test.mjs`: il pulsante è abilitato solo con un archivio
  verificato e c'è la nota.
- `shell.test.mjs`: il testo dell'avviso.

## Verifiche

### Locali (CachyOS, albero del commit della task)

Script `~/.cache/lintra-u-ops-06-tmp/ci.zsh`, che ripete i passi delle
workflow `.github/workflows/` replicabili in locale (Node 26.13.0 del pin, target
`x86_64-unknown-linux-gnu`, `--locked --offline`). Exit code reali:

| Passo | Esito |
| --- | --- |
| `cargo fmt --all -- --check` | PASS 0 |
| clippy workspace `-D warnings` (default e `--all-features`) | PASS 0 / 0 |
| `cargo test --workspace` | PASS 0: 1086 passati, 8 ignorati |
| `cargo test --workspace --all-features` | PASS 0: 1094 passati, 8 ignorati |
| `cargo test -p lintra --no-default-features` | PASS 0: 1086 passati, 8 ignorati |
| `npm run lint`, `npm test`, `npm run build` | PASS 0: 251 test Node |
| desktop `cargo fmt --check` | FAIL 1 al primo giro (un test non formattato); dopo `cargo fmt`, PASS 0 |
| desktop `cargo test` (release, `custom-protocol`) | PASS 0: 164 passati, 5 ignorati, ripetuto dopo la formattazione |
| `build:cad-gui` e scenario CAD83 nella GUI reale (`cad_gui --include-ignored`) | PASS 0 / 0 |
| desktop clippy `-D warnings`, `cargo build`, `xtask verify-artifact` | PASS 0 / 0 / 0 |
| `tests/native_smoke.py` | PASS 0 |
| `--smoke-test` con `XDG_DATA_HOME` privato: `Lintra`, `spool`, `archives`, `backups` creati 0700, `backups` vuota | PASS 0 / 0 |
| `backups` allargata a 0755: l'app parte, la cartella resta 0755 | PASS 0 / 0 |
| `tests/security_audit.py` | PASS 0 |
| `verify_contract`, `verify_detail`, `verify_export`, `verify_lifecycle`, `verify_paging`, `verify_parity`, `verify_progress` | PASS 0 |
| `verify_full_contract.py` | FAIL 1 preesistente: «qualified Rust test source unchanged tests/cli_full.rs», identico sulla base `6937096` (U-OPS-03); questa task non tocca quel file |
| `check_unified_plan.py`, `check_workspace.py`, unittest `scripts/tests` | PASS 0 |
| `git diff --check 6937096` | PASS 0 |

### CI remota (push del solo branch e dispatch autorizzati l'11/12)

Su `746d82a`, workflow avviate a mano con `--ref work/U-OPS-06`:
- **CI 48836888728: success.**
  - Verify `x86_64-pc-windows-msvc` e `x86_64-unknown-linux-gnu`.
  - Confronto dei byte JSONL fra Linux e Windows.
  - Riapertura dello snapshot dell'altro OS, sui due target.
  - Su Windows la suite di integrazione passa 169 test, 5 ignorati, nelle tre
    varianti.
  - I tre test core del backup passano su MSVC: cartella privata, `VACUUM INTO`
    nel file creato dal core con share mode lettura/scrittura, rimozione della
    copia non verificata e gate dell'upgrade.
- **Desktop adapter 48836895007: success.**
  - Windows desktop build: 161 passati, 4 ignorati, compresi
    `a_backup_of_the_verified_archive_goes_only_to_the_account_backups` e
    `backup_names_are_plain_and_dated_in_utc`.
  - Linux build e smoke X11: 164 passati, 5 ignorati.
  - Installer NSIS saltato, perché la workflow lo esegue solo su richiesta.

Non è una qualifica Windows 11: nessuna prova sulla VM in questa task.

## Limiti

- Il backup è sincrono nel comando IPC (thread principale), come `open` e
  `create` dell'archivio: con un archivio molto grande la finestra resta ferma
  fino alla fine della verifica. È marcato `shortcut:` nel codice.
- Il digest dell'archivio viene letto dopo `VACUUM INTO`, non nella stessa
  transazione. Un altro processo che scrive in quell'istante fa fallire il
  backup (`backup_unverified`, da ripetere), non lo rende sbagliato.
- Nessuna rotazione, pulizia o elenco dei backup nell'app (D05, U-OPS-07): si
  gestiscono a mano nella cartella `backups`.
- Il restore isolato guidato e la sua qualifica (manifest, namespace, fatti,
  chiave errata, danno) sono di U-OPS-08. Qui si prova solo che il backup si
  apre come archivio con la stessa chiave.
- La CLI non espone il backup: per la CLI resta la procedura manuale a
  database chiuso. Nessun prodotto chiama `upgrade_storage_v1_to_v2`.
- Windows: la DACL della cartella di backup è quella delle radici del core
  (`security::root`), già qualificata. La CI MSVC esegue il codice nuovo, ma
  sulla VM Windows 11 non c'è stata nessuna prova (dossier U-OPS-03, Windows
  ridotto al minimo).

## Prossima task

Dopo la review: U-OPS-08 (restore isolato, dipende da U-OPS-06).

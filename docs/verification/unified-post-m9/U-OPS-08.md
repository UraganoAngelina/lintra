# U-OPS-08 — Restore isolato

Data 11 dicembre 2026, chiusura 12 dicembre. Stato: **DONE** (review Codex
round 2 APPROVED, integrazione autorizzata). Gate G-OPS2: tutte le sue task
(U-OPS-01…08) sono DONE, ma resta **NOT_VERIFIED** finché l'autore non decide
come qualificarlo.
Prerequisito U-OPS-06 DONE. Branch `work/U-OPS-08` da `integration` `382b244`
(chiusura U-OPS-06), worktree `/home/alberto/Desktop/LINTRA/lintra-u-ops-08`.

Acceptance (prompt e master §11): «Reopen, manifest/namespace/fatti/chiave
errata/danno verificati, nessuna sovrascrittura inconsapevole». D07: «restore
isolato e controllato, chiave necessaria recuperabile».

Fonti: prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-OPS-08.md`;
`MASTER_PLAN_UNIFICATO.md` §§3 (D07), 9 (GAP-05), 11;
`docs/PERSISTENCE_OPERATIONS.md` (ripristino controllato, passi 1–7);
`docs/KEY_CUSTODY_RECOVERY.md`; `docs/DURABILITY_AND_RECOVERY.md`;
`docs/MANUAL_DATA_MANAGEMENT.md`; `docs/LOCAL_DATA_INVENTORY.md`; dossier
[U-OPS-06](U-OPS-06.md) (con R2-01 rinviato qui), [U-OPS-07](U-OPS-07.md),
[T-PERSIST-12](../T-PERSIST-12-qualification.md).

## Stato trovato

- **Test di copia chiusa.** `tests/persistence_qualification.rs`
  (T-PERSIST-12) prova già la copia chiusa riaperta in isolamento, la chiave
  errata e il danno, ma soltanto in un test che sostituisce a mano il file
  di un archivio usa e getta. Nessun prodotto offre il restore.
- **Desktop.** Un backup di U-OPS-06 si poteva solo aprire con «Scegli
  l'archivio», e da quel momento le run scrivevano nel backup stesso.
- **Core.** Non elenca i namespace e non verifica tutta la storia: le letture
  partono sempre da una linea nota.
- **R2-01 (U-OPS-06).** Una cartella prenotata da `new_root` e poi rifiutata
  dai suoi controlli restava vuota.

## Decisioni dell'autore (11 dicembre 2026)

1. Ripristino nell'app: «Ripristina un backup» nella card «Chiave e archivio».
   Il backup si sceglie in un dialogo nativo; Rust lo copia in una cartella
   nuova di `Lintra/archives`, lo verifica con la chiave e lo mostra con un
   riepilogo. Backup e archivio attivo non vengono mai toccati.
2. Verifica di tutta la storia: tutti i namespace e tutte le revisioni
   (manifest, fatti, invii, firme), con i conteggi mostrati all'operatore.
3. R2-01 di U-OPS-06 va corretto in questa task.

## Cosa cambia

Core (`src/persistence/`):
- **`verify_history() -> HistoryInventory`.** Legge e verifica la storia una
  revisione alla volta.
  - Nessuno snapshot può stare fuori da un namespace registrato.
  - Per ogni namespace, le revisioni devono essere esattamente 1..=generazione:
    una mancante, o una testa indietro, è `CorruptStorage`, mai un'assenza.
  - Per ogni revisione, il namespace viene dalla sorgente firmata e deve essere
    quello sotto cui è salvata. Poi `read_snapshot` verifica sorgente, record,
    manifest e fatti, come `load_snapshot`.
  - Restituisce i conteggi: namespace, revisioni, record, fatti.
- **`restore(backup, destination, key_id, provider) -> (Self, HistoryInventory)`.**
  - Apre il backup con la chiave e lo legge soltanto.
  - Lo copia con `backup` di U-OPS-06: `VACUUM INTO`, prenotazione atomica,
    mai dentro il backup, riapertura e confronto del digest.
  - Verifica tutta la storia della copia. Una copia che non si verifica viene
    rimossa: è di questa chiamata, perché `backup` l'ha prenotata.
  - Non scrive altro che la cartella nuova.
- **`HistoryInventory`**: solo conteggi, nessun contenuto.
- **R2-01.** `file_security::checked_root`: se i controlli rifiutano una
  cartella appena creata da `new_root`, la rimuove con `remove_dir`, che non
  rimuove mai una cartella in cui altri hanno scritto.

Desktop (`apps/lintra-desktop`):
- **Nuova operazione IPC v1 `history_archive_restore {schemaVersion}`**
  (`history/preflight.rs`).
  - Richiede la chiave e la cartella `archives`, altrimenti
    `IPC_INVALID_STATE`. Durante una run storica è `IPC_BUSY`.
  - Il backup si sceglie con il dialogo nativo della cartella, lo stesso di
    «Scegli l'archivio». Un dialogo annullato non cambia nulla.
  - La destinazione è `archives/<nome>-ripristino-AAAAMMGG-hhmmss` (UTC).
    `dated_name` generalizza il nome dei backup.
  - La chiave non deve stare dentro la cartella scelta
    (`key_inside_archive`).
  - Il ripristino diventa l'archivio corrente.
  - Risposta: `{schemaVersion, state, restored: {schemaVersion, name,
    namespaces, revisions, records, facts} | null}`, con i conteggi come testo
    u64.
  - Motivi di rifiuto: quelli della scelta, più `restore_exists` e
    `restore_unverified`.
  - Aggiunta alla regola Busy, all'elenco del preflight e ai seed del fuzz,
    che ora coprono 58 operazioni.
- **Frontend.**
  - `ipc.ts`: `historyArchiveRestore` con decoder esatto (regola del nome,
    conteggi u64, ripristino solo con archivio corrente e senza rifiuto,
    chiave obbligatoria).
  - Testi dei due motivi.
  - Pulsante «Ripristina un backup», abilitato con la chiave caricata, e nota.
  - L'esito mostra nome e conteggi.

Documentazione: `HISTORY.md` (operazione, DTO, errori), README del desktop,
`PERSISTENCE_OPERATIONS.md` (nuova sezione; la procedura manuale resta per la
CLI), `MANUAL_DATA_MANAGEMENT.md`, `DURABILITY_AND_RECOVERY.md`,
`KEY_CUSTODY_RECOVERY.md`, `LOCAL_DATA_INVENTORY.md`.

## Test

Core:
- **`a_restore_is_an_isolated_copy_with_its_whole_history_verified`.**
  Archivio con due namespace, fatti storici e tre revisioni.
  - L'inventario è 2/3/3/2 sull'originale e sul ripristino.
  - Ogni snapshot pubblicato si rilegge uguale. Formato 3, cartella 0700.
  - Backup e originale restano identici byte per byte.
  - Rifiuti: destinazione esistente (il ripristino o l'archivio vivo,
    `StorageAlreadyExists`) e destinazione dentro il backup
    (`UnsafeStorageLocation`), tutte lasciate com'erano.
  - Una chiave errata (`KeyMismatch`) e un backup danneggiato non creano
    nulla.
- **`a_restore_whose_history_does_not_verify_is_removed`.** Backup che si
  aprono ma con la storia danneggiata:
  - fatti della revisione 2 tolti;
  - manifest della revisione 1 tolto;
  - testa indietro;
  - revisione 1 tolta per intero.

  In ogni caso `verify_history` dà `CorruptStorage`, il restore lo stesso,
  la copia viene rimossa e il backup resta identico.
- **`a_reserved_folder_its_checks_refuse_is_removed_unless_written`** (R2-01).
  Un hook `cfg(test)` (`AFTER_CREATE`) rifiuta la cartella appena prenotata,
  come farebbe un filesystem non supportato: la cartella viene rimossa. Se
  qualcuno ci ha scritto dentro, resta con il suo contenuto. Il nome torna
  libero.
- **Mutazioni:** senza la rimozione nel restore, senza il controllo delle
  revisioni consecutive o senza la rimozione di R2-01, il test corrispondente
  fallisce.

Desktop:
- `a_backup_is_restored_only_into_a_new_archive_of_the_account`:
  - decodifica esatta;
  - `IPC_INVALID_STATE` senza chiave e senza `archives`;
  - dialogo annullato senza cambiamenti;
  - ripristino del backup fatto dall'app: nome, conteggi, archivio corrente,
    riapertura dal core, backup invariato;
  - chiave errata: `key_mismatch`, archivio corrente tolto, nulla di nuovo;
  - chiave dentro la cartella scelta: `key_inside_archive`.
- `state.rs`: messaggio e stato. Fuzz: seed nuovo.

Node:
- `history.test.mjs`: esito, dialogo annullato e motivi sono accettati. Sono
  rifiutati: senza chiave, ripristino senza archivio corrente, rifiuto con
  archivio, motivi di altre operazioni, nomi fuori regola o con percorso,
  conteggi non testuali o negativi, campi in più.
- `history-view.test.mjs`: il pulsante è abilitato con la chiave e
  disabilitato senza chiave o durante una richiesta; c'è la nota.

## Verifiche

### Locali (CachyOS)

Script `~/.cache/lintra-u-ops-08-tmp/ci.zsh`, che ripete i passi delle workflow
replicabili in locale (Node 26.13.0 del pin, `--locked --offline`). Exit code
reali:

| Passo | Esito |
| --- | --- |
| `cargo fmt --all -- --check` | PASS 0 |
| clippy workspace `-D warnings`, default e `--all-features` | FAIL 101 / 101 al primo giro (`type_complexity` sul tipo dell'hook `AFTER_CREATE`, solo `cfg(test)`); dopo l'alias `Check`, PASS 0 / 0 (`ci2-core-clippy*.log`) |
| `cargo test --workspace` | PASS 0: 1091 passati, 8 ignorati |
| `cargo test --workspace --all-features` | PASS 0: 1099 passati, 8 ignorati |
| `cargo test -p lintra --no-default-features` | PASS 0: 1091 passati, 8 ignorati |
| test di persistenza dopo l'alias | PASS 0: 56 passati, 4 ignorati |
| `npm run lint`, `npm test`, `npm run build` | PASS 0: 253 test Node |
| desktop fmt, `cargo test` (release, `custom-protocol`), clippy, build, `verify-artifact` | PASS 0: 165 passati, 5 ignorati |
| `build:cad-gui` e scenario CAD83 nella GUI reale | PASS 0 / 0 |
| smoke nativo; `--smoke-test` con radice per account (`backups` 0700, allargata e non riparata) | PASS 0 |
| `security_audit.py`, verificatori IPC (tranne il seguente), piano, workspace, unittest | PASS 0 |
| `verify_full_contract.py` | FAIL 1 preesistente (`tests/cli_full.rs`, identico sulla base) |
| `git diff --check 382b244` | PASS 0 |

L'alias tocca solo una dichiarazione `cfg(test)`. Le suite core complete sono
state eseguite prima dell'alias, mentre fmt, clippy e test di persistenza sono
stati rieseguiti dopo.

### CI remota (push del solo branch e dispatch autorizzati l'11/12)

Su `588bdf1`, con `--ref work/U-OPS-08`:
- **CI 48867907135: success**, tutti e cinque i job: Verify Linux e Windows
  MSVC, confronto dei byte JSONL e riapertura degli snapshot dell'altro OS.
  - Su Windows la suite passa 174 test, 5 ignorati, nelle tre varianti.
  - I tre test core nuovi passano in tutte e tre: restore isolato, storia
    danneggiata rimossa, R2-01.
  - Passa anche il test T-PERSIST-12 della copia chiusa.
- **Desktop adapter 48867912186: success.**
  - Windows: 162 passati, 4 ignorati, compreso
    `a_backup_is_restored_only_into_a_new_archive_of_the_account`.
  - Linux con smoke X11: 165 passati, 5 ignorati.
  - NSIS saltato.

Non è una qualifica Windows 11: nessuna prova sulla VM.

## Rework dopo la review di Codex, round 1

Il rapporto `U-OPS-08.review-1.md` (CHANGES_REQUESTED su `1af6305`) segnala
tre MAJOR, riprodotti con la libreria pubblica. Sono tutti fondati e sono
corretti in `src/persistence/sqlite/mod.rs`.

- **R1-01: generazione non verificata.** Il controllo delle revisioni
  costruiva il vettore `1..=generation`: con la generazione al massimo
  `INTEGER` il risultato era un panic (`capacity overflow`), non un errore, e
  la copia restava. Ora le revisioni lette si confrontano con la loro
  posizione e il loro numero con la generazione, senza allocare in base al
  valore memorizzato. Una generazione oltre le righe dà `CorruptStorage` e la
  copia viene rimossa.
- **R1-02: indice `latest` e colonna delle identità.** Le ricerche
  (`lookup_identity`, `lookup_identity_occurrence`) usano la colonna
  `records.identity` e l'indice `latest`, che le prove dei record non coprono.
  Il `foreign_key_check` prova solo che le righe di `latest` puntano a un
  record. Ora `verify_history` verifica due cose:
  - per ogni revisione, che la colonna delle identità corrisponda, in ordine,
    alle identità dei record verificati;
  - con una query a finestra (`LATEST_MISMATCH_SQL`), che `latest` contenga
    esattamente l'occorrenza più recente di ogni identità: nessuna riga
    mancante, vecchia o in più.
  Non c'è riparazione automatica: un indice incoerente rifiuta il ripristino.
- **R1-03: sorgente riscritto prima del rifiuto.** `restore` apriva il backup
  in lettura e scrittura, e SQLite recuperava un journal attivo prima del
  controllo della chiave. Ora il backup si apre con `open_as(…, read_only)`
  (`SQLITE_OPEN_READ_ONLY`), quindi SQLite non può scriverci. Un journal da
  recuperare dà `BackupUnverified` (`restore_unverified` nell'app) con
  qualsiasi chiave, e database e journal restano identici. L'apertura
  ordinaria (`open`) non cambia e continua a recuperare il journal.

### Regressioni

- `a_restore_whose_history_does_not_verify_is_removed`, cinque mutazioni in
  più:
  - generazione `9223372036854775807`;
  - righe di `latest` tolte;
  - puntatore di `latest` riportato alla revisione 1, valido per le foreign
    key;
  - riga di `latest` in più;
  - colonna delle identità di B cambiata insieme al suo indice, coerente per
    `latest`.

  Ognuna dà `CorruptStorage` sia in `verify_history` sia in `restore`, senza
  panic. La copia viene rimossa e i byte del backup restano invariati.
- `a_restore_is_an_isolated_copy_with_its_whole_history_verified`: dopo il
  ripristino, `lookup_identity` e `lookup_identity_occurrence` danno per ogni
  identità pubblicata lo stesso risultato dell'archivio originale, mai
  `None`.
- `a_backup_with_a_hot_journal_is_refused_and_left_as_it_is`:
  - il test lascia nel backup un journal attivo: una transazione che ha
    scaricato pagine nel database senza commit, di cui si catturano i byte di
    database e journal;
  - con la chiave errata e con quella giusta il ripristino dà
    `BackupUnverified`, senza destinazione, con database e journal identici;
  - un `open` ordinario poi recupera il journal e riporta il database al
    backup originale: il journal era davvero attivo.

### CI locale del rework

Lo stesso script `ci.zsh` è stato eseguito sul codice corretto; i log del primo
giro sono in `round0/`.

| Passo | Esito |
| --- | --- |
| fmt core | PASS 0 |
| clippy core, default e `--all-features` | FAIL 101 / 101 al primo giro (`needless_borrow` in un test); dopo la correzione PASS 0 / 0 (`ci2-*`) |
| `cargo test --workspace` / `--all-features` / `--no-default-features` | PASS 0: 1092 / 1100 / 1092 passati, 8 ignorati |
| test di persistenza dopo la correzione | PASS 0: 50 passati, 4 ignorati |
| Node (lint, 253 test, build), desktop (fmt, 165 test, clippy, build, `verify-artifact`), CAD83 nella GUI, smoke e smoke della radice per account | PASS 0 |
| `security_audit.py`, verificatori IPC, piano, workspace, unittest, `git diff --check 382b244` | PASS 0 |
| `verify_full_contract.py` | FAIL 1 preesistente (`tests/cli_full.rs`) |

La correzione di clippy toglie solo un `&` in un test. Le suite complete
precedono la correzione; fmt, clippy e test di persistenza sono stati
rieseguiti dopo.

### CI remota del rework

Su `738e357`, con `--ref work/U-OPS-08`, nel perimetro dell'autorizzazione al
push del branch U-OPS-08:
- **CI 48903440411: success**, tutti e cinque i job.
  - Su Windows MSVC la suite passa 175 test, 5 ignorati, nelle tre varianti.
  - I quattro test di ripristino passano su Windows e Linux: isolato, storia
    danneggiata, journal attivo, R2-01.
- **Desktop adapter 48903444415: success.**
  - Windows: 162 passati, 4 ignorati, compreso il test IPC del restore.
  - Linux con smoke X11: 165 passati, 5 ignorati.
  - NSIS saltato.

Nessuna prova sulla VM Windows 11.

### Mutazioni

Ognuna è stata eseguita su `persistence::sqlite::tests::history` e ripristinata
dopo:

| Mutazione | Esito |
| --- | --- |
| `restore` torna a `Self::open` (lettura e scrittura) | FAILED il test del journal |
| controllo di `latest` disattivato | FAILED il test delle mutazioni |
| controllo della colonna delle identità disattivato | FAILED il test delle mutazioni |
| controllo con `(1..=generation).collect()` | FAILED il test delle mutazioni (panic) |

## Limiti

- **Sincrono.** Il ripristino, come il backup, gira nel comando IPC sul
  thread principale: con un archivio molto grande la finestra resta ferma fino
  alla fine della verifica (`shortcut:` nel codice). `verify_history` tiene in
  memoria una revisione alla volta, come `load_snapshot`.
- **Freschezza.** Il ripristino non prova che il backup sia recente: un backup
  vecchio ma integro si ripristina. L'operatore lo riconosce dalla data nel
  nome e dai conteggi.
- **Indice `latest`.** Verificato in blocco con una query a finestra sulle
  righe di `records` (ordinamento SQLite su file temporaneo): costo
  proporzionale ai record dell'archivio, una volta per ripristino.
- **Journal.** Un backup con un journal da recuperare non si ripristina:
  l'operatore ne apre una copia con l'app o la CLI, che recuperano il journal,
  e da lì fa un nuovo backup.
- **Copie.** Nessuna rotazione o pulizia di backup e ripristini (D05). Un
  ripristino vive accanto agli altri archivi; l'operatore sceglie quale usare.
- **CLI.** Non espone il ripristino: per la CLI resta la procedura manuale.
- **Windows.** Il codice nuovo usa le primitive già qualificate di U-OPS-06.
  Nessuna prova sulla VM Windows 11.

## Chiusura

- **Review Codex:**
  - round 1 su `1af6305`: CHANGES_REQUESTED (`U-OPS-08.review-1.md`), con tre
    MAJOR:
    - R1-01: una generazione incoerente provocava un panic invece di un
      errore e lasciava la copia;
    - R1-02: un indice `latest` incompleto passava la verifica, e le ricerche
      non trovavano identità già pubblicate;
    - R1-03: l'apertura del backup recuperava un journal attivo, riscrivendo
      il sorgente prima del rifiuto della chiave;
  - round 2 su `a43d9d6`: **APPROVED** (`U-OPS-08.review-2.md`). I tre MAJOR
    sono chiusi; nessun nuovo rilievo né condizione prima del merge. Chiusura
    di R2-01 di U-OPS-06 confermata.
- **Verifiche di Codex nel round 2:**
  - su GitHub: CI 48903440411 e Desktop 48903444415 su `738e357`, con i test
    di ripristino e del journal eseguiti su Windows MSVC e Linux;
  - in proprio:
    - Node 253/253 e build;
    - test di persistenza: 50 passati, filtro `upgrade` 6;
    - suite desktop release: 165 passati;
    - fmt e diff check;
    - cinque probe con assert: generazione massima, `latest` vuoto, journal
      attivo con chiave errata e giusta, tmpfs.
  - Non ripetuti da Codex: VM, GUI, suite complete del core, CAD83,
    controlli per mutazione.
- **Integrazione autorizzata dall'autore** il 12 dicembre: fast-forward di
  `integration` da `382b244` a `a43d9d6`, nessun push di `integration`
  (`work/U-OPS-08` era già su origin per la CI).
- **G-OPS2:** tutte le task sono DONE, ma la review non qualifica il gate. Le
  due strade proposte all'autore:
  - PASS con limiti (VM Windows 11, GUI manuale e archivi grandi non provati);
  - attendere una prova backup → restore sulla VM Windows 11.

  Finché l'autore non decide, il gate resta NOT_VERIFIED.
- **Restano NOT_RUN:** VM Windows 11, prova GUI del pulsante, misure su
  archivi grandi.
- `verify_full_contract.py` resta FAIL preesistente (`tests/cli_full.rs`,
  identico alla base).

## Prossima task

Nessuna presa in carico, su indicazione dell'autore. Si sblocca U-OPS-09
(tutte le dipendenze DONE); restano disponibili U-PERF-02 e la ripresa di
U-NORM-04 (WAITING_INTEGRATION). U-REL-01 resta bloccata da U-NORM-04.

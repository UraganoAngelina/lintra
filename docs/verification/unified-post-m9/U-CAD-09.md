# U-CAD-09 — Gate CAD UI finale

Data 11 dicembre 2026. Stato: **DONE** (sezione «Chiusura»).
Gate G-CADUI3: PASS con limiti nel documento del gate
[G-CADUI3.md](G-CADUI3.md), che qualifica anche G-CADUI1 e G-CADUI2.
Prerequisito U-CAD-08 DONE (chiusura `2f1132e`). Branch `work/U-CAD-09` da
`integration` `2f1132e`, worktree `/home/alberto/Desktop/LINTRA/lintra-u-cad-09`.

Acceptance (prompt): «CI Windows/Linux applicabili, disclosure capability,
readiness interna per funzione».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-09.md`;
  `MASTER_PLAN_UNIFICATO.md` §6 punto 7, §7 (G-CADUI0..3, G-REL), riga
  U-CAD-09; `DEPENDENCY_GRAPH.json` (U-CAD-09, `release_gate`);
- `FONTI/MIGRATION_DECISIONS_V1_1_2026-10-30.md` (DEC-MIG-07, RSK-MIG-06);
  `MIGRATION_SCOPE_PARITY.md` («Profili compilabili e instradamento»);
- [G-MIG-9](G-MIG-9.md) (modello del documento di gate, RSK-MIG-06 aperto
  verso G-CADUI), [T-MIG-P9-08](T-MIG-P9-08.md) (visibilità delle capability);
- dossier [U-CAD-01](U-CAD-01.md) … [U-CAD-08](U-CAD-08.md) e
  [U-UI-02](U-UI-02.md) (mappa verso U-CAD);
- `.github/workflows/ci.yml`, `desktop.yml`, `desktop-installer.yml`.

## Preflight

- U-CAD-08 è DONE e integrata (`2f1132e`). Né `G-CADUI3.md` né `U-CAD-09.md`
  esistevano.
- Dopo `4184d15` (prova Windows 11 di U-CAD-08) su `integration` sono cambiati
  solo documenti: la prova VM vale per il prodotto prima di questa task.
- Nessuna task U-CAD aveva CI remota: `origin/integration` è `c2e52ef` (3/12),
  59 commit indietro. Il pattern di G-MIG-9 (P9-06) è push del solo branch e
  avvio manuale delle workflow.
- Nell'app non c'era disclosure: la sezione Storico è visibile, Informazioni
  mostrava solo versione, provenienza e licenze. `MIGRATION_SCOPE_PARITY.md`
  scrive che lo storico non è esposto dalle 89 MIG «prima delle task U-CAD
  previste»: è ancora corretto e non va cambiato.
- **Decisioni dell'autore (11/12), chieste prima di scrivere codice:**
  1. push del solo `work/U-CAD-09`, `ci.yml` e `desktop.yml` con
     `installer=true`; niente push di `integration`;
  2. disclosure anche nell'app: sezione in Informazioni, testo fisso nel
     backend, campo IPC additivo;
  3. G-CADUI1, G-CADUI2 e G-CADUI3 qualificati nello stesso documento; Windows
     11 dalla VM di U-CAD-08, senza un nuovo giro.

## Cosa cambia

| File | Motivo |
|---|---|
| `apps/lintra-desktop/src-tauri/src/disclosure.rs` (nuovo), `main.rs` (`mod disclosure`) | tabella fissa delle funzioni dello storico con stato e limiti, e la sua forma sul filo; tre test: limiti del decoder e id unici, nessuna certificazione e SIOC dichiarato non disponibile, chiavi del DTO |
| `src-tauri/src/state.rs` | `app_info` aggiunge `capabilities`; il test dell'handshake lo confronta con la tabella |
| `src/ipc.ts` | tipo `Capability`, `AppInfo.capabilities`, decoder stretto `readCapabilities` (1–16 voci, id `[a-z_]{1,64}` unici, funzione ≤ 120 e limiti ≤ 300 code point, 1–8 limiti, stato fra due valori) |
| `src/About.tsx`, `src/main.tsx`, `src/style.css` | sezione «Funzioni e limiti» dopo la versione: titolo per funzione, stato per esteso, elenco dei limiti; «Non ancora disponibile» prima della risposta |
| `tests/ipc-vectors.json` | vettore condiviso `info` con la disclosure reale (lo confronta `shared_wire_vectors_match_the_real_dispatcher`) |
| `tests/cad-e2e-transcript.json` | riscritta con `LINTRA_UPDATE_GOLDEN=1`: cambiano solo le due risposte di `app_info` (frame 0 e 112), gli altri 154 frame sono identici |
| `tests/ipc.test.mjs`, `tests/information.test.mjs` | decoder ai limiti esatti (16 voci, 120 e 300 code point con caratteri fuori dal BMP) e 15 rifiuti; resa della sezione con testo escapato e posizione |
| `apps/lintra-desktop/README.md` | il campo `capabilities` |
| `Cargo.toml`, `apps/lintra-desktop/src-tauri/Cargo.toml`, `xtask/Cargo.toml`, i tre `Cargo.lock`, `apps/lintra-desktop/sbom.cdx.json` | `serde_json` 1.0.151 → 1.0.157 (`8fe9933`, «CI remota») |
| `src-tauri/src/history/preflight.rs`, `src-tauri/src/state/cad_e2e.rs` | fixture: cartella privata per il bundle del test CAD83 (`1817f8b`, «CI remota») |
| `G-CADUI3.md` (nuovo), questo dossier, `UNIFIED_IMPLEMENTATION_STATUS.md` | gate, evidenze, riga IN_REVIEW |

Contratto IPC v1: `app_info` cambia in modo additivo lato server, ma il
decoder del client è esatto, quindi client e server vanno insieme (come il
flag `namespace` di U-CAD-07). Nessuna operazione nuova, nessuna modifica al
codice del core, a schemi, permessi Tauri o workflow; l'unica dipendenza che
cambia è `serde_json`. Payload: circa 2
KB, lontano da 1 MiB.

Il testo della disclosure non contiene regole normative: ripete limiti già
scritti nei dossier, con la fonte di ognuno nella tabella «Readiness per
funzione» del gate.

## Verifiche

CI locale Linux, script `~/.cache/lintra-u-cad-09-tmp/ci.zsh` (comandi di
`ci.yml` e `desktop.yml`, come in U-CAD-08, più l'audit della policy di
produzione dopo la build), riepilogo `ci.summary`, log `ci-*.log`. Node
ufficiale 26.13.0.

| Verifica | Esito |
|---|---|
| core fmt, Clippy (default, all-features) | PASS |
| core test default / all-features / no-default-features | PASS, 1081 / 1089 / 1081, 8 ignorati preesistenti; invariati (il core non cambia) |
| Node lint, test, build | PASS, 245/245 (+2) |
| desktop fmt, test release | PASS, 154 passati (+3), 5 ignorati preesistenti |
| `build:cad-gui` e test GUI CAD83 (`cad_gui -- --include-ignored`, Chromium) | PASS, 1/1 in 7,73 s; il bundle di prova va in `node_modules/.cache/lintra-cad-gui`, non in `dist/` |
| desktop Clippy `--all-targets -D warnings`, build release | PASS |
| `xtask verify-artifact`, smoke nativo Wayland | PASS, `NATIVE_DESKTOP_SMOKE_PASS`; eseguibile finale `e07902d8…12fa` (log `ci2-*.log`) |
| `tests/security_audit.py` (T-MIG-P9-08) | PASS, 27/27, `PRODUCTION_POLICY_AUDIT_PASS`: una capability locale, CSP invariata, 5 host ammessi nel bundle |
| verificatori IPC v1 | PASS tranne `verify_full_contract.py`: FAIL preesistente (`tests/cli_full.rs`, identico su `integration`) |
| `check_unified_plan.py`, `check_workspace.py`, unittest degli script, `git diff --check 2f1132e` | PASS |
| `cad_e2e` dopo la riscrittura della trascrizione | PASS (2 passati, GUI ignorata), dentro la suite desktop |

Un commento di `disclosure.rs` è stato corretto durante la CI, prima dei
passi desktop (11:25 contro 11:31 del primo log desktop); dopo, rieseguiti
desktop fmt, `check_unified_plan.py` e `git diff --check`: PASS.
Dopo la CI, in `About.tsx` la chiave React dei limiti è passata dal testo
all'indice (due limiti uguali non danno chiavi duplicate). Rieseguiti sul
sorgente finale: Node lint, 245/245 e build; build desktop release,
`verify-artifact`, smoke Wayland e `security_audit.py` 27/27, tutti PASS
(`ci2-*.log`).

Prove non eseguite: cattura nativa della sezione, Windows 11 in VM
(decisione dell'autore), dialoghi nativi reali. CI remota nella sezione
seguente.

## CI remota

Su `1817f8b`: [CI 48775290187](https://github.com/UraganoAngelina/lintra/actions/runs/48775290187)
e [Desktop 48775295451](https://github.com/UraganoAngelina/lintra/actions/runs/48775295451)
(`installer=true`), **success** in tutti i job: Verify Linux e Windows MSVC,
riapertura degli snapshot, confronto dei byte JSONL; desktop Linux (154
passati, smoke X11, supply chain e advisory PASS), desktop Windows Server
(151 passati, compreso lo scenario CAD83, smoke), installer NSIS rc.5
`fd6dd4b0…2897`. Dettagli e digest degli artefatti in
[G-CADUI3.md](G-CADUI3.md), «CI».

### Primo giro remoto e correzioni

Su `cbe461e` la CI era verde e la Desktop 48766610016 è fallita in due job.
Decisioni dell'autore (11/12): aggiornare la dipendenza invece di
un'eccezione, e fare un giro di diagnosi sul runner Windows.

1. **Advisory su `serde_json` 1.0.151** (RUSTSEC-2026-0649, -0650, -0659,
   pubblicati il 6/12; la -0650 è uno stack overflow nel parsing di un `Value`
   da input non fidato, il percorso dell'IPC). `8fe9933`: pin e lock a
   1.0.157 in core, desktop e xtask, nessun altro crate cambia, SBOM
   rigenerato. CI locale completa rieseguita: tutto PASS salvo il FAIL
   preesistente (`ci.summary`; il primo giro è in `ci-round1/`).
   `supply_chain.py check` e `advisories` PASS (4 advisory con eccezione
   valida).
2. **Test CAD83 sul runner Windows.** Prima esecuzione remota del test di
   U-CAD-08: la prima run finiva in errore tecnico. Il backend non conserva
   la causa, quindi un branch temporaneo `work/U-CAD-09-diag` (mai da
   integrare, cancellato da origin e in locale) l'ha stampata in una run
   Desktop: `ReferenceData(Provider(UntrustedTree { violation:
   SharedMutation }))`. Il controllo di U-FIX-04 rifiutava la cartella del
   test perché sul runner altri account possono scriverci; nella VM la
   cartella era nel profilo utente, e `ci.yml` usa già un `TEMP` con ACL
   controllata. Il core ha ragione. `1817f8b`: il bundle del test sta in una
   cartella privata creata dal core, come la chiave di U-CAD-03 (helper
   `private_dir` del fixture comune). Su Linux 4/4 test `cad_` (GUI
   compresa) e 154 test desktop PASS, Clippy e fmt PASS.

## Limiti

Quelli del gate ([G-CADUI3.md](G-CADUI3.md), «Limiti»). Per questa task:
la disclosure è un testo fisso, quindi va aggiornata a mano quando cambia una
qualifica (il commento in testa a `disclosure.rs` lo dice); la nuova sezione
non ha una cattura nativa né una prova in VM Windows 11.

## Chiusura

Review Codex round 1 su `d86d86f`: **APPROVED**
(`lintra-review-handoffs/U-CAD-09-CODEX-REVIEW.md`), nessun BLOCKER o MAJOR.
Un rilievo MINOR documentale, R1-01: il limite 5 del gate attribuiva allo
smoke nativo la concorrenza del trasporto Tauri, mentre lo smoke prova solo
l'avvio della webview e l'handshake React/IPC. Recepito nella chiusura,
riscrivendo il limite 5 di [G-CADUI3.md](G-CADUI3.md); nessuna modifica al
prodotto o ai test.

Verifiche di Codex: run CI 48775290187 e Desktop 48775295451 controllate su
GitHub (SHA, job, log, installer rc.5 e digest degli archivi); Node 245/245 e
build, fmt desktop, `git diff --check 2f1132e`, `check_unified_plan.py`,
`supply_chain.py check` PASS; `security_audit.py` 27/27 PASS con i metadati
ACL della build dello sviluppatore (il primo tentativo senza metadati è
finito con exit 1, non per il prodotto); trascrizione CAD83 con i soli due
frame `app_info` cambiati. Non ripetuti da Codex: suite Rust complete, test
GUI, smoke, VM e installer.

Integrazione autorizzata l'11 dicembre: fast-forward di `integration` da
`2f1132e` a `d86d86f`, nessun push di `integration` (`work/U-CAD-09` era già
su origin per la CI). G-CADUI1, G-CADUI2 e G-CADUI3 PASS con i limiti del
gate. Restano NOT_RUN un nuovo giro in VM Windows 11 su `1817f8b`, la cattura
nativa della sezione «Funzioni e limiti» e i dialoghi GTK/Win32 reali.
`verify_full_contract.py` resta FAIL preesistente (`tests/cli_full.rs`,
identico alla base). Il gate non qualifica distribuzione interna, dati reali,
profilo FROZEN né G-REL.

## Prossima task

U-REL-01 resta bloccata da U-NORM-04 e U-OPS-08. Disponibili U-OPS-03 e
U-NORM-04 (WAITING_INTEGRATION) e U-PERF-02. Per scelta dell'autore si
riprende U-OPS-03.

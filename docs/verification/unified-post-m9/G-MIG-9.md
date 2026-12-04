# G-MIG-9 — Gate finale della migrazione (MIG-P9)

Data 4 dicembre 2026. Esito: **PASS** con i limiti dichiarati sotto. Review
Codex di T-MIG-P9-07 round 1 APPROVED su `92c2d7e`
(`lintra-review-handoffs/T-MIG-P9-07-CODEX-REVIEW.md`), con un MINOR
documentale (R1) corretto nella chiusura; integrazione per fast-forward di
`integration` autorizzata dall'autore, senza push. La migrazione tecnica è
conclusa; la release interna (G-REL) no.

**Codice qualificato:** `39c1ffa049e413dccdc2e1aac257fd0d0a34a09c`, app desktop
`0.1.1-rc.5`, core e CLI `0.1.1-rc.3`, nessun tag (T-MIG-P9-06). I commit
successivi su `integration` (`2de1823`, `7e06a67` e quelli di questo task)
cambiano solo documentazione ed evidenze: `git diff --name-only 39c1ffa
<SHA>` stampa solo percorsi sotto `docs/` e i `*.md` della radice.

Riferimenti: `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` §10 (G-MIG-9: «signoff
LocalOnly+Full, cutover/rollback eseguiti, Slint removed AFTER approval,
docs/ADR e status sincronizzati, CI final SHA») e riga T-MIG-P9-07 («G9
soltanto con LocalOnly e Full signoff, Windows11 NSIS offline, CachyOS smoke,
rollback, diff final e change log»); §12 (handoff) e §13 (criteri finali).
Il gate chiude la migrazione tecnica. **Non è la release interna**: G-REL
richiede anche G-CADUI3, G-SIOC1, G-OPS2 e G-DUR (scoreboard sotto).

## Voci del gate

| Voce | Evidenza | Esito |
|---|---|---|
| Signoff LocalOnly | [T-MIG-P9-01](T-MIG-P9-01.md): scorecard sulla matrice di `MIGRATION_SCOPE_PARITY.md`, 80/80 scenari nativi su CachyOS, CI di `2edfe80`; firmata da Claude Code e accettata dall'autore con il cutover (P9-03). Fra `2edfe80` e `39c1ffa` nessun sorgente del core o dell'app cambia (`git diff --stat 2edfe80 39c1ffa -- src apps/lintra-desktop/src apps/lintra-desktop/src-tauri/src apps/lintra-desktop/public apps/lintra-desktop/index.html apps/lintra-desktop/vite.config.ts schemas bundles tests/golden` vuoto); su `39c1ffa` rieseguiti CI, suite locali e smoke nativi (P9-06) | PASS, campagna nativa 80 scenari non ripetuta su `39c1ffa` (limite 1) |
| Signoff Full | [T-MIG-P9-08](T-MIG-P9-08.md): Full accettato dall'autore su `2baa48d` ([report](T-MIG-P9-08-FULL-SIGNOFF.md)); riuso su `39c1ffa` per decisione dell'autore del 4/12 con nuova esecuzione Full: scorecard Linux (contratto 18, bridge 13, nativo 13) e 31/31 test Full nei job Windows MSVC ([P9-06](T-MIG-P9-06.md)) | PASS, Windows Full da CI Windows Server (limite 2) |
| Windows 11, NSIS offline | [P8-04](T-MIG-P8-04.md): perMachine, WebView2 `offlineInstaller` senza Internet, due account, install/update/uninstall/reinstall con dati conservati (rc.3/rc.4 dello stesso sorgente, prima di calamine 0.39.0). [P9-06](T-MIG-P9-06.md): Internet bloccato, rc.3 → rc.5 dell'installer CI di `39c1ffa`, exe `88cd0e23…` = ricevuta, dati conservati | PASS (limite 3) |
| CachyOS smoke | [P9-06](T-MIG-P9-06.md) su `39c1ffa`: build della ricetta CI, `NATIVE_DESKTOP_SMOKE_PASS` su Wayland, relocated, audit di sicurezza, scorecard Full nativa | PASS |
| Rollback | [P9-02](T-MIG-P9-02.md): verso Slint `0.1.1-rc.1` (CachyOS e Windows 11) e dell'app Tauri (downgrade rifiutato, disinstallazione con dati conservati, reinstallazione della versione precedente). Procedura nel runbook; dopo P9-04 il legacy resta negli archivi qualificati e nei tag | PASS (limite 4) |
| Cutover dopo i gate | [P9-03](T-MIG-P9-03.md): approvato dall'autore il 4/12 dopo P9-01, P9-02 e P9-08; tag `desktop-v0.1.1-rc.3` | PASS |
| Slint rimosso DOPO l'approvazione | [P9-04](T-MIG-P9-04.md), dopo il cutover: niente `ui/`, spike e workflow UI; guard in CI; sorgente nei tag `ui-v0.1.1-rc.1` e `slint-legacy-final` | PASS |
| Docs/ADR e status sincronizzati | [P9-05](T-MIG-P9-05.md): QG-8, 52 documenti classificati, descrizioni allineate ai gate; questo task aggiorna i registri dei rischi e lo stato | PASS |
| CI final SHA | [CI 47354773784](https://github.com/UraganoAngelina/lintra/actions/runs/47354773784) e [Desktop 47354781681](https://github.com/UraganoAngelina/lintra/actions/runs/47354781681) (installer) su `39c1ffa`: success | PASS |
| Diff final | sezione sotto | PASS |
| Change log | [handoff di manutenzione](../../migration/MAINTENANCE_HANDOFF.md#change-log-della-migrazione) | PASS |

## Quality gate QG-1..8 sul codice finale

| QG | Evidenza su `39c1ffa` |
|---|---|
| QG-1 fmt/clippy/test workspace e frontend | CI 47354773784 e Desktop 47354781681; replica locale (P9-06) |
| QG-2 Linux + Windows MSVC nativi sullo stesso SHA | Verify Linux/Windows, build desktop Linux/Windows, Windows 11 VM |
| QG-3 vincoli dei layer | `scripts/check_workspace.py` (CI e locale): core senza dipendenze GUI, nessuno Slint |
| QG-4 golden byte-identici | `tests/golden` invariato da `cb70bee`; job «Compare Linux and Windows JSONL bytes» success; XLSX Full = CLI nella scorecard |
| QG-5 dipendenze e verifica artefatti | `verify-artifact` desktop, supply chain check e advisories, riproducibilità dell'eseguibile (P8-06) |
| QG-6 memoria streaming | query e pagine in Rust (P6), `one_million_diagnostics_stay_in_rust…`, benchmark P7-04 |
| QG-7 parità visiva semantica | galleria UX (G-MIG-5), catture native P6/P9-01, scorecard Full |
| QG-8 doc sync e registri | P9-05 e questo task (rischi, stato, handoff) |

## Diff final

Baseline della migrazione `cb70bee` (post-M9, `MIGRATION_SCOPE_PARITY.md`),
prodotto finale `39c1ffa`: 231 commit.

- **App nuova:** `apps/lintra-desktop/` (React/TypeScript strict, Tauri 2), 118
  file; Cargo workspace e lock propri.
- **Core (`src/`), 19 file:** API riusate dall'app senza logica normativa
  nuova nel frontend:
  - acquisizione del bundle e preview dell'input (P4-01/02);
  - indice JSONL condiviso, query e pagine limitate (P6);
  - export con provenienza, consenso per le destinazioni condivise e protezione degli input (U-OPS-04, P4-10);
  - guide dei campi (P6);
  - durabilità della pubblicazione dei report e un test di kill;
  - calamine 0.39.0 e zip 9.1.3 per RUSTSEC-2026-0628 (P8-08).

  `git log cb70bee..39c1ffa -- src` elenca i 15 commit.
- **Test del core:** 8 file aggiunti o estesi (export, Full CLI, budget,
  regressione della versione CLI); nessun test indebolito.
- **Golden:** `tests/golden` invariato (`git diff --stat cb70bee 39c1ffa --
  tests/golden` vuoto).
- **Rimossi:** Slint (`ui/`, `spikes/ui-prototype`, tre workflow), dopo il
  cutover (P9-04).
- **CLI:** versione `0.1.1-rc.3` invariata.

## Rischi RSK-MIG-01..10

| Rischio | Evidenza | Stato |
|---|---|---|
| 01 RAM e filtri O(n) a 300k/1M | Pagine e query in Rust (P6), virtualizzazione DOM, benchmark 300k/1M con p95/RSS (P7-04) | Mitigato. Residui: RSS del motore Full sulla forma CAD e query filtrate in U-PERF-02/G-PERF |
| 02 eventi tardivi, completezza | Job Manager con run_ref, terminale conservato fino all'ack (P4), race reali (P7-05) | Chiuso per la migrazione |
| 03 PHI in IPC/DOM/log/cache, XSS | CSP e guard (P1-04), fuzz IPC (P7-01), XSS/CSP offline (P7-02), privacy Linux (P7-03) e WebView2 (P7-08), audit capability (P9-08) | Mitigato. Limite: crash dump non provocato |
| 04 doppia pubblicazione export | Receipt con le singole pubblicazioni, nessuna coppia atomica dichiarata (P4-10, P6-08) | Chiuso |
| 05 CI su SHA antenato | CI e Desktop sullo SHA finale (P9-06), eseguibile riproducibile (P8-06) | Chiuso |
| 06 SIOC/CAD normativi incompleti | Fixture sintetiche, capability disclosure (P9-08); nessuna certificazione implicita | **Aperto**, passa a G-SIOC1 e G-CADUI (U-NORM-04/05, U-CAD-01..09) |
| 07 SQLite contesa/recovery | Suite di regressione del core invariata e verde in CI; l'app non apre SQLite né storia | Chiuso per la migrazione; recovery in G-DUR/U-OPS-06/08 |
| 08 PHI temporanei, crash, restore | Spool 0700 e ACL dell'account, pulizia alla chiusura, permanenza dopo kill (P7-03, P7-08); nessun secure erase promesso | Mitigato con limiti; dati reali governati da G-REAL |
| 09 installer per-machine e dati | Due account, ACL per account, update/uninstall/reinstall con sentinelle (P8-04), rollback (P9-02), update rc.3→rc.5 (P9-06) | Chiuso (limite 3) |
| 10 superficie Full | Scorecard Full (P7-09), signoff e capability (P9-08), nuova esecuzione sullo SHA finale (P9-06) | Chiuso |

## Scoreboard verso la release interna (G-REL)

G-REL richiede cinque gate componenti (`DEPENDENCY_GRAPH.json`,
`release_gate.requires`; master §7): G-MIG-9, G-CADUI3, G-SIOC1, G-OPS2 e
G-DUR, più installer Windows 11 realmente provato (WebView2, due account non
amministratori), SHA dell'artefatto e CI nativa, nessun P0/P1 rilevante e
l'autorizzazione di pubblicazione prevista dal piano. Stato al 4 dicembre
2026, dal registro unificato:

| Gate | Task | Stato | Cosa serve |
|---|---|---|---|
| G-SIOC1 (SIOC cross-run) | U-NORM-04 (WAITING_INTEGRATION), U-NORM-05 | NOT_VERIFIED | Collegare oracle e contesto amministrativo alla nuova app; profilo che applica e collauda la PK cross-run |
| G-CADUI0..3 (CAD storico in GUI) | U-UI-02 (sbloccata da questo gate), U-CAD-01..09 | NOT_VERIFIED | Handoff a CAD, storico T1/T2/T3, preview/review/approve CAS |
| G-OPS1/2 (permessi, backup, restore) | U-OPS-03 (WAITING_INTEGRATION), U-OPS-06, U-OPS-08 | NOT_VERIFIED | Root per account di archivi/report/spool nell'app; BACKUP-B e restore isolato. Decisione dell'autore del 3/12: nessun backup alla prima distribuzione, da riesaminare in U-OPS-06/G-REL |
| G-DUR (durabilità, recovery) | U-REL-03 | PASS software, hardware NOT_TESTED_HARDWARE | Nessuna prova hardware dichiarata |
| G-REL | U-REL-01/02 | NOT_VERIFIED | I cinque gate componenti e le condizioni sopra |

Tracciati nel proprio perimetro, non fra i componenti di G-REL:

| Gate | Task | Stato | Quando conta |
|---|---|---|---|
| G-PERF | U-PERF-02 | NOT_VERIFIED | Profiling end-to-end e bridge React, RSS del motore Full (RSK-MIG-01) |
| G-REAL | U-OPS-09 | NOT_VERIFIED | Solo se si introducono dati personali o lavorativi: checklist delle autorizzazioni effettive; non blocca demo, GUI o test sintetici |

## Review e chiusura

Round 1 APPROVED su `92c2d7e`, nessun BLOCKER o MAJOR. R1 (MINOR): lo
scoreboard metteva U-OPS-09 sotto G-OPS1/2 (nel grafo è G-REAL) e chiedeva per
G-REL «tutti i gate sopra», includendo G-PERF. Corretto nella chiusura con i
cinque componenti del grafo e una tabella separata per G-PERF e G-REAL; nessun
gate, test o dipendenza cambiati.

## Limiti

1. **LocalOnly:** la campagna nativa a 80 scenari è su `2edfe80`. Su
   `39c1ffa` sono rieseguiti CI, suite e smoke; i sorgenti del core e
   dell'app sono identici.
2. **Full su Windows:** test MSVC su Windows Server nella CI; niente scenari
   Full interattivi in Windows 11 (decisione dell'autore, P9-08 e P9-06).
3. **Windows 11:** uninstall/reinstall e due account provati in P8-04 su un
   eseguibile precedente; su `39c1ffa` solo l'aggiornamento rc.3 → rc.5 con
   un account. Intervalli di frame Windows NOT_MEASURED (G-MIG-7).
4. **Rollback verso Slint** provato prima della rimozione; dopo P9-04 si
   ricostruisce dai tag e dagli archivi qualificati. Rollback Tauri fra
   versioni dello stesso sorgente, nessuna compatibilità di storage provata
   (l'app non ha storage persistente oltre a configurazione e profilo).
5. Artefatti solo in locale (`lintra-releases/`), senza backup; nessun tag
   della rc.5; Authenticode assente.
6. Export desktop su una condivisione reale non provato (P9-01).
7. Eccezioni della supply chain da rivedere entro il 2/3/2027.

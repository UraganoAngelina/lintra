# Handoff di manutenzione dell'app desktop React/Tauri

T-MIG-P9-07, 4 dicembre 2026 (Europe/Rome). Chiude la migrazione tecnica
Slint → React/TypeScript/Tauri 2 ([G-MIG-9](../verification/unified-post-m9/G-MIG-9.md)).
Non è la release interna ai colleghi: quella richiede G-REL.

## Stato consegnato

- **Codice:** `39c1ffa049e413dccdc2e1aac257fd0d0a34a09c`, app desktop
  `0.1.1-rc.5`, core e CLI `0.1.1-rc.3`, nessun tag. CI
  [47354773784](https://github.com/UraganoAngelina/lintra/actions/runs/47354773784)
  e Desktop
  [47354781681](https://github.com/UraganoAngelina/lintra/actions/runs/47354781681)
  (con installer) success.
- **Artefatti:** `lintra-releases/desktop-0.1.1-rc.5/` fuori dal repository,
  con `SHA256SUMS` e [manifest](../verification/unified-post-m9/T-MIG-P9-06-evidence/release-manifest.json).
  Rollback: `lintra-releases/desktop-0.1.1-rc.3/` (cutover) e
  `lintra-releases/legacy-slint-0.1.1-rc.1/`, più i tag `desktop-v0.1.1-rc.3`,
  `ui-v0.1.1-rc.1` e `slint-legacy-final`.
- **Branch:** il lavoro è su `integration`. Ogni task ha avuto un branch
  `work/T-MIG-*`, integrato per fast-forward.
- **Firme:** LocalOnly ([P9-01](../verification/unified-post-m9/T-MIG-P9-01.md)),
  Full ([P9-08](../verification/unified-post-m9/T-MIG-P9-08-FULL-SIGNOFF.md),
  riusata su `39c1ffa` per decisione dell'autore, [P9-06](../verification/unified-post-m9/T-MIG-P9-06.md)).

## Cosa fa l'app e dove sta

- `apps/lintra-desktop/`: frontend React/TypeScript strict (`src/`), adapter
  Rust Tauri (`src-tauri/src/`), un solo comando IPC `lintra_ipc` con
  dispatcher in `src-tauri/src/ipc.rs`; Cargo workspace e lock propri.
  Operazioni e build: [README dell'app](../../apps/lintra-desktop/README.md).
- Contratto IPC v1: [ipc-v1](ipc-v1/) (`schemaVersion = 1`, 1 MiB, profondità
  32, niente dati massivi). Lifecycle e ownership dei processi:
  [TAURI_PROCESS_OWNERSHIP](TAURI_PROCESS_OWNERSHIP.md).
- Il core (`src/`) resta l'unica fonte di parsing, validazione, report,
  query/paging ed export; il frontend non contiene regole normative.
- Dati per account su Windows: `%LOCALAPPDATA%\Lintra\config` e `webview`;
  spool della run nel TEMP dell'account. Inventario:
  [LOCAL_DATA_INVENTORY](../LOCAL_DATA_INVENTORY.md).

## Verifiche ordinarie

Comandi ufficiali in `.github/workflows/ci.yml` (core e CLI) e `desktop.yml`
(app, con `installer=true` per l'installer NSIS). In locale:
- core: le repliche in
  [T-MIG-P9-06-evidence/linux](../verification/unified-post-m9/T-MIG-P9-06-evidence/linux/);
  `cargo test` degli strumenti xtask richiede `LINTRA_TEST_BIN` come in CI;
- app: `npm run lint`, `npm test`, `npm run build`, poi `cargo
  fmt/test/clippy/build` su `src-tauri` con `--features tauri/custom-protocol`;
- nativo Linux: `tests/native_smoke.py`, `tests/full_scorecard.py`,
  `tests/security_audit.py` (quest'ultimo non è in CI);
- Windows 11: banco della VM in
  [T-MIG-P9-06-evidence/win11](../verification/unified-post-m9/T-MIG-P9-06-evidence/win11/)
  (snapshot, Internet bloccato, account standard, probe dell'installer).

## Nuovo candidato e rollback

Procedure in [RUNBOOK_RELEASE](../RUNBOOK_RELEASE.md): riproducibilità
(P8-06), rollback e coesistenza (P9-02), cutover (P9-03), Slint archiviato
(P9-04), candidato dopo il cleanup (P9-06). Regole da ricordare:
- un nuovo candidato con file di prodotto diversi richiede una nuova
  versione; la firma Full vale solo se la regola di P9-08 non stampa nulla o
  per una decisione esplicita dell'autore con nuova esecuzione Full;
- l'installer rifiuta il downgrade: per tornare indietro si disinstalla
  (i dati dell'account restano) e si reinstalla la versione precedente;
- versione dell'app in `package.json`, `package-lock.json`, `tauri.conf.json`,
  `src-tauri/Cargo.toml` e lock, `sbom.cdx.json` (con
  `scripts/supply_chain.py sbom`), nomi in `desktop-installer.yml` e vettore
  `app_info` in `tests/ipc-vectors.json`.

## Scadenze e manutenzione periodica

| Cosa | Quando | Dove |
|---|---|---|
| Eccezioni della supply chain | entro il 2/3/2027 | P8-02, `scripts/supply_chain.py advisories` |
| Nuovi advisory | a ogni run Desktop | il job Linux fallisce su un advisory senza eccezione (es. RUSTSEC-2026-0628 in P8-08) |
| Artefatti di Actions | scadono (installer: 7 giorni) | copia di lavoro in `lintra-releases/` |
| Profilo CachyOS | dopo aggiornamenti di WebKitGTK, GTK, Mesa o Hyprland | [CACHYOS_GUI_RUNTIME_PROFILE](../unified-post-m9/CACHYOS_GUI_RUNTIME_PROFILE.md), P8-05 |
| Node | pin 26.13.0 con engine-strict; il sistema locale ha 26.13.1 | `.nvmrc`, `package.json` |
| WebView2 | redistributable incluso nell'installer, versione nella ricevuta | `windows_installer_receipt.ps1` |

## Prove non eseguite e rischi aperti

Dettaglio in [G-MIG-9](../verification/unified-post-m9/G-MIG-9.md) (limiti e
RSK-MIG). In breve:
- niente scenari Full interattivi in Windows 11;
- intervalli di frame Windows non misurati;
- export su una condivisione reale non provato;
- crash dump non provocato;
- artefatti senza backup, nessuna firma Authenticode;
- RSK-MIG-06 (SIOC/CAD) aperto.

## Prossime task disponibili

Dopo l'integrazione di T-MIG-P9-07:
- **U-UI-02** (scorecard LocalOnly/Full e handoff a CAD, gate G-MIG-9):
  dipende solo da T-MIG-P9-07;
- già disponibili: U-OPS-03 e U-NORM-04 (WAITING_INTEGRATION: collegare
  all'app le root per account e il contesto SIOC), U-PERF-02.

Poi U-CAD-01..09 (G-CADUI), U-OPS-06/08 (G-OPS2), U-REL-01/02 (G-REL);
U-OPS-09 (G-REAL) solo se si introducono dati personali o lavorativi.

## Change log della migrazione

| Fase | Gate | Codice e CI del gate | Cosa è entrato |
|---|---|---|---|
| P0 | G-MIG-0 PASS (governance) | `cb70bee` baseline | ADR-MIG-001..004, scope LocalOnly+Full, brief UX, budget |
| P1 | G-MIG-1 PASS | dossier P1-02..07 | WebKitGTK su CachyOS, NSIS offline perMachine su Windows 11, CSP e guard |
| P2 | G-MIG-2 APPROVED design | pacchetto `45fce38`, ratifica 15/11 | contratto IPC v1, lifecycle, ownership |
| P3 | G-MIG-3 PASS | `ce344d4`, CI 43758531087, Desktop 43758529844 | scaffold Tauri/React, CI dual |
| P4 | G-MIG-4 PASS | `1ab34d8`, CI 44706977518, Desktop 44706949307 | worker, cancel, risultati, export LocalOnly+Full nel backend |
| P5 | G-MIG-5 PASS | `3057a02`, CI 45394234948, Desktop 45394240320 | shell, configurazione, analisi, budget, Full, galleria UX |
| P6 | G-MIG-6 PASS | `3b21cce`, CI 45981634381, Desktop 45981639165 | Risultati: filtri, dettaglio, domini, export |
| P7 | G-MIG-7 PASS (decisione 1/12) | `51d56d9`, CI 46632946691, Desktop 46632953655 | sicurezza, privacy, prestazioni, race, a11y, Full end-to-end |
| P8 | G-MIG-8 PASS | `2edfe80`, CI 47133309429, Desktop 47133317441 | CI, supply chain, installer, CachyOS, riproducibilità |
| P9 | G-MIG-9 PASS | `39c1ffa`, CI 47354773784, Desktop 47354781681 | parità firmata, rollback, cutover rc.3 (tag `desktop-v0.1.1-rc.3`), Slint rimosso (`9a95fdd`), documenti, candidato rc.5 |

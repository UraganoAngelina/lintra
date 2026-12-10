# U-CAD-08 — verifica Windows in VM, round 2 (R2-01)

Evidenza VM, non CI remota. 10 dicembre 2026.

- Guest: `Windows11-Lintra-Test`, Windows NT 10.0.26300.0, 2 vCPU, 4 GiB;
  account standard `lintra-agent` via SSH. Snapshot di pre-test del round 1
  `LINTRA-U-CAD-08-PRETEST-20261210`.
- Sorgente: `git archive --format=zip 4184d15` (commit
  `4184d15`, codice e test del round 2), SHA-256
  `45a26ed9b6b6075e4d39991bd531177045cf2cbbbbce0fc122f6a7f77fc16d6c`, uguale
  prima e dopo il trasferimento, estratto in `src-r2`.
- Cartella `target` del round 1 spostata in `src-r2` prima della build: solo
  le dipendenze sono riusate, i crate del workspace si ricompilano (percorsi
  diversi).
- Node 26.13.0 ufficiale (lo stesso del round 1), Rust 1.99.1 MSVC, Microsoft
  Edge 158.0.4370.61 headless per il test GUI (`LINTRA_CAD_GUI_BROWSER`).
- Comandi: [`run2.ps1`](run2.ps1), quelli del job `windows` di `desktop.yml`
  (stesse `RUSTFLAGS`) più `npm run build:cad-gui` e il test
  `cad_gui -- --include-ignored`. Il passo `edge-version` è un'espressione
  PowerShell senza exit code (campo vuoto in `exit-codes.txt`).
- Log UTF-8 per passo (convertiti dai log PowerShell UTF-16); i passi senza
  output non hanno log.

| Passo | Exit | Risultato |
| --- | --- | --- |
| `npm ci`, `npm run lint`, `npm test`, `npm run build` | 0 | 243/243 |
| `npm run build:cad-gui` | 0 | tipi dello script e bundle |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | 0 | |
| `cargo test … --release --target x86_64-pc-windows-msvc --features tauri/custom-protocol -j 2` | 0 | 148 passed, 4 ignorati (3 preesistenti e il test GUI) |
| idem filtrato `cad_e2e -- --nocapture` | 0 | 2 passed (scenario IPC e controllo dei percorsi Windows), test GUI ignorato |
| idem `cad_gui -- --include-ignored --nocapture`, Edge headless | 0 | 1 passed: l'app React vera completa lo scenario, `"ok": true`; stesse operazioni contate che su Linux |
| `cargo clippy … --all-targets -- -D warnings` | 0 | |
| `cargo build …` | 0 | `lintra-desktop.exe` SHA-256 `f7580c41c295139289df8b45edbc57c0dbac4761dfbcbfaab15d6818f9f5e5a4` |

Non eseguiti su Windows: smoke nativo, rebuild riproducibile, suite del core
(nessun file del core cambia dal round 1).

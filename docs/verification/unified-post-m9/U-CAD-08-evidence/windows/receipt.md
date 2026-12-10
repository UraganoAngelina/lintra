# U-CAD-08 — verifica Windows in VM (R1-01)

Evidenza VM, non CI remota. 10 dicembre 2026.

- Guest: `Windows11-Lintra-Test`, Windows NT 10.0.26300.0 (Windows 11
  Enterprise Evaluation), 2 vCPU, 4 GiB; account standard `lintra-agent` via
  SSH; snapshot di pre-test `LINTRA-U-CAD-08-PRETEST-20261210` a VM spenta.
- Sorgente: `git archive --format=zip 7f29812` (commit
  `7f29812555a58482e49a331959fc5601e68a4627`), SHA-256
  `3b27e4c7a92cb3e3553939ac7f90a31b7a5dc071f22ce401056daf154cbf1bef`, uguale
  prima e dopo il trasferimento; nessun file locale dell'host.
- Node 26.13.0 ufficiale (`node-v26.13.0-win-x64.zip`, SHA-256
  `dcc60d59…150a` uguale a `SHASUMS256.txt` di nodejs.org); Rust 1.99.1 MSVC
  dal `rust-toolchain.toml`.
- Comandi: [`run.ps1`](run.ps1), quelli del job `windows` di `desktop.yml`
  (stessi `RUSTFLAGS`: remap, `+crt-static`, `/Brepro`) più il test del core
  toccato, con le `RUSTFLAGS` MSVC di `ci.yml`. Non eseguiti: smoke nativo,
  rebuild riproducibile e la suite completa del core (nessun file di prodotto
  cambia; il core cambia solo nella fixture di `cad_history_runtime`).
- Exit code: [`exit-codes.txt`](exit-codes.txt); log UTF-8 per passo (i log
  PowerShell UTF-16 sono stati convertiti; `desktop-fmt` non ha output).

| Passo | Exit | Risultato |
| --- | --- | --- |
| `npm ci`, `npm run lint`, `npm test`, `npm run build` | 0 | 243/243, compreso `cad-e2e.test.mjs` |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | 0 | |
| `cargo test … --release --target x86_64-pc-windows-msvc --features tauri/custom-protocol -j 2` | 0 | 147 passed, 3 ignorati preesistenti; `cad83_t1_t2_t3_two_namespaces_through_the_real_ipc` ok, trascrizione uguale a quella registrata su Linux |
| idem filtrato `cad_e2e -- --nocapture` | 0 | 1 passed |
| `cargo clippy … --all-targets -- -D warnings` | 0 | |
| `cargo build …` | 0 | `lintra-desktop.exe` SHA-256 `b40a8eb35be9a77ca4ff9a2a3eff3487f1d72dcc1baae9503f4d31d750b59af7` |
| `cargo test --target x86_64-pc-windows-msvc --locked --test cad_history_runtime` | 0 | 14 passed, 1 ignorato preesistente |

Su Windows il crate desktop ha 150 test (147 + 3 ignorati); su Linux 154
(150 + 4): alcuni test esistono solo per un sistema (`cfg`).

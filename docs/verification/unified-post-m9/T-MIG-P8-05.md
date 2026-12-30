# T-MIG-P8-05 — UI CachyOS: build, smoke e runtime locale

Data 3 dicembre 2026. Stato: **DONE** (3 dicembre): review Codex round 1
CHANGES_REQUESTED (R1 MAJOR, quattro log esclusi da `.gitignore`), round 2
**APPROVED** su `7baf863` senza nuovi rilievi
(`lintra-review-handoffs/T-MIG-P8-05-CODEX-REVIEW.md`); integrazione per
fast-forward di `integration` a `7baf863`, senza push. Rischi residui del
rapporto (§8): qualifica limitata a questo host e alle versioni registrate,
nessuna portabilità Linux o riproducibilità binaria dedotta, la prova non
dimostra la rilevazione dei duplicati. Prerequisiti
T-MIG-P8-01 e T-MIG-P8-03 DONE (integrati in `9afbb6f`, con P8-04). Branch
`work/T-MIG-P8-05` da `integration` `9afbb6f`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-05`. Commit `512a702` (script ed
evidenze), `59aedc5` (dossier) e il rework 1 (sotto).

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-05.md` («Build personale e
smoke sulla macchina CachyOS reale, non release GUI Linux ufficiale»);
`FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` riga P8-05; `MASTER_PLAN_UNIFICATO.md`
D14 e §6 («Linux soltanto build e smoke personale sul PC
CachyOS/Hyprland/Wayland»); `docs/adr/ADR-MIG-002.md` (GUI Linux solo
build/smoke personale); dossier T-MIG-P1-03 e
`CACHYOS_GUI_RUNTIME_PROFILE.md` (stessa qualifica sullo spike); dossier
T-MIG-P8-03 (rischio residuo: inventario runtime di WebKitGTK rinviato a
questa task). Il `TASK_PROMPTS/T-MIG-P8-05.md` originale non è nel kit.

## Cosa è cambiato

- `scripts/tauri_runtime_relocated_smoke.py`: secondo argomento opzionale con
  l'harness di smoke (senza argomento resta quello dello spike, come in
  P1-03); la copia relocated mantiene il nome dell'eseguibile.
- `scripts/tauri_runtime_missing_library.py`: oltre all'ack dello spike
  rifiuta anche `LINTRA_DESKTOP_READY`, così la negativa vale per l'app.
- `docs/unified-post-m9/CACHYOS_GUI_RUNTIME_PROFILE.md`: sezione sull'app di
  prodotto con ambiente, comandi e manifest.
- Evidenze in `T-MIG-P8-05-cachyos-20261203/` con `SHA256SUMS`.

**Non cambiati:** codice dell'app (frontend e Rust), configurazione Tauri,
workflow CI, core, CLI, DSL, golden, lock, IPC, persistenza. Lo script
d'inventario è invariato.

## Build sulla macchina reale

Ricetta del job Linux di `desktop.yml` replicata in locale
(`00-local-ci-replica.sh`, log `00-local-ci-replica.log.gz`) sul sorgente
`9afbb6f`. Le modifiche agli script non entrano nel binario.

| Passo | Esito |
| --- | --- |
| `npm run lint` | PASS, exit 0 |
| `npm test` | PASS, 207/207, exit 0 |
| `npm run build` | PASS, exit 0 |
| `cargo fmt … -- --check` | PASS, exit 0 |
| `cargo test … --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol` (path rimappati) | PASS, 99 pass, 4 ignored, exit 0 |
| `cargo clippy … --all-targets -- -D warnings` | PASS, exit 0 |
| `cargo build …` | PASS, exit 0 |
| `cargo xtask verify-artifact --product desktop …` | PASS, `artifact_verified=true`, 15 librerie, `openssl_sys=absent` |
| `python3 scripts/supply_chain.py check` | PASS |
| `python3 -m unittest discover -s scripts/tests` | PASS 43/43 |
| `python3 scripts/check_workspace.py` | PASS, exit 0 |

Deviazioni dalla CI: Node 26.13.1 di sistema (pin 26.13.0), quindi
`node_modules` copiato dal worktree P8-04 con `package-lock.json` identico
invece di `npm ci`; `-j 4` invece di `-j 2`; prefisso di rimappatura del
checkout = percorso del worktree. `supply_chain.py advisories` (rete) NOT_RUN.

Eseguibile `lintra-desktop`, 16.741.936 byte, SHA-256
`5ee96d3a2e432a46d1d0cb73fc66cd560a5aa729b7d06426955cc0ae8d5c9831`.

## Smoke e runtime su CachyOS / Hyprland / Wayland

Host: CachyOS x86_64, Hyprland 0.57.2, sessione Wayland (`GDK_BACKEND=wayland`,
`DISPLAY` rimosso per lo smoke), WebKitGTK 2.54.3, GTK 3.24.52, libsoup 3.8.1,
GLib 2.90.1, Mesa 26.3.1, bubblewrap 0.13.1. RAM disponibile prima delle
prove circa 9,5 GB.

| Prova | Esito |
| --- | --- |
| `native_smoke.py` su Wayland (`01-wayland-smoke.txt`) | PASS: exit 0, una sola riga `LINTRA_DESKTOP_READY`, stderr vuoto |
| Relocated: copia byte-identica fuori dal checkout, altra CWD (`02-relocated-smoke.txt`) | PASS, `RELOCATED_NATIVE_SMOKE_PASS` |
| WebKit mascherata in un mount namespace (`03-missing-webkit.txt`) | PASS: il loader nomina `libwebkit2gtk-4.1.so.0`, exit 127, nessun ack, hash della libreria host invariato `0f7f414e…` |
| Inventario runtime (`runtime-profile.json`, `04-inventory.txt`) | 151 ELF (eseguibile, processi WebKit Web/Network/GPU, injected bundle, bwrap, xdg-dbus-proxy), 99 pacchetti OS con versioni e licenze, nessuna libreria mancante, nessun RPATH/RUNPATH; `source_git_head` `9afbb6f` |
| Analisi reale dalla GUI (`native_run.py`, 250.000.000 record sintetici, 1,75 GB su disco) | PASS: file scelto dal dialogo GTK, run di 67,0 s, 13 frame distinti, tastiera reattiva entro 0,1 s durante il run, RSS dell'app 165.904–165.936 KiB, crescita del renderer 42.124 KiB (limite 64 MiB), terminale «Nessuna violazione nei controlli eseguiti» con report disponibile, come in P5-05 |

Il primo `native_run.py` con i 4.000.000 record predefiniti è finito in
5,2 s e l'harness lo ha rifiutato (soglia di 60 s fissata da P5-05):
rilanciato con 250.000.000 record, lo stesso volume di P5-05. Nessun processo
o file residuo (`~/lintrarun` rimosso dall'harness).

La docstring di `native_run.py` descrive l'input come duplicati di chiave,
ma lo schema SYNTHETIC non li segnala: l'esito «Nessuna violazione» è lo stesso
registrato in P5-05 (`T-MIG-P5-05-native/run/run-terminal.png`). Non toccato
qui perché fuori scope.

Nelle catture la barra di Hyprland copre il bordo sinistro della finestra:
`grim` riprende l'area dello schermo, non la sola finestra.

## Criterio di accettazione

| Criterio | Evidenza |
| --- | --- |
| Build personale sulla macchina CachyOS reale | Ricetta di `desktop.yml` replicata, tutti i passi exit 0, verifier desktop verde |
| Smoke sulla macchina reale | Smoke React/IPC su Wayland, relocated, negativa, inventario, analisi reale dalla GUI |
| Non release GUI Linux ufficiale | Nessun pacchetto, AppImage o upload; profilo valido solo per questo host |

## Verifiche CI

- Locale: replica dei passi Linux di `desktop.yml` sopra, PASS tranne
  advisories NOT_RUN.
- CI remota: NOT_RUN (nessun push). Il commit non tocca prodotto o workflow;
  il job Linux di `desktop.yml` è un build X11 in Xvfb su Ubuntu e non
  sostituisce questa qualifica.
- Windows: non pertinente (task solo Linux).

## Rework 1 (review Codex round 1: CHANGES_REQUESTED, R1 MAJOR)

R1 accettato: i quattro log `01-wayland-smoke.txt`, `02-relocated-smoke.txt`,
`03-missing-webkit.txt` e `04-inventory.txt` erano elencati in `SHA256SUMS`
ma esclusi dal commit dalla regola globale `.gitignore:16:*.txt`, quindi
`sha256sum --check` falliva in un checkout pulito. Aggiunti con `git add -f`,
come le altre evidenze `.txt` già versionate; byte, nomi e digest originali
invariati, `.gitignore` non toccato, nessuna prova rieseguita. Verifica: in un
checkout pulito del nuovo SHA tutti i 12 file del manifest sono presenti e
`sha256sum --check SHA256SUMS` termina con exit 0.

## Rischi residui

- Profilo personale: vale per questo host; dopo aggiornamenti rolling di
  WebKitGTK, GTK, Mesa o Hyprland vanno ripetuti build, smoke e inventario.
- L'inventario copre la chiusura ELF dei processi WebKit e degli helper;
  plugin caricati tardi (GStreamer, driver, accessibilità) restano del sistema.
- Riproducibilità dell'eseguibile non provata (T-MIG-P8-06).
- G-MIG-8 resta aperto: servono P8-06, P8-07 e P8-08.

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P8-06 (dipende
da P8-03, P8-04, P8-05).

## Correzione dopo l'ultrareview (30 dicembre 2026)

T-UR-229: `00-local-ci-replica.sh` si ferma prima di ogni comando se il checkout
manca o non è a `9afbb6f`. La versione eseguita è `439b6566…`; log ed esiti
sono i suoi e non sono stati rifatti.

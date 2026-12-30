# G-MIG-8 — Gate CI, packaging e installazione (MIG-P8)

Data 3 dicembre 2026. Esito: **PASS** con i limiti dichiarati sotto. Review
Codex di T-MIG-P8-08 round 1 APPROVED su `1d4ad8a`
(`lintra-review-handoffs/T-MIG-P8-08-CODEX-REVIEW.md`); integrazione per
fast-forward di `integration`, senza push.

**Codice qualificato:** `2edfe801ff42b017576cebf57bcffb06daf0bdb5`
(`work/T-MIG-P8-08`, pushato con l'autorizzazione dell'autore). È `integration`
`c2e52ef` più l'aggiornamento di calamine e zip chiesto dal gate degli advisory
(sotto). Le evidenze sono nel commit successivo, che non cambia file di prodotto.

Riferimento: `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` §8 MIG-P8 e riga
T-MIG-P8-08 («G-MIG-8 solo con URL CI verificabili e prove run artifact, o
DONE_UNVERIFIED»); voci del gate dal prompt atomico: «Windows11 NSIS offline e
WebView2 offlineInstall perMachine, installer/uninstaller multi-account, backup
pre-upgrade, build CachyOS personale, CI CLI/core invariata». Il gate non è la
release interna (G-REL).

## Voci del gate

| Voce | Evidenza | Esito |
|---|---|---|
| Windows 11: NSIS offline, WebView2 `offlineInstaller`, perMachine | P8-04, VM Windows 11 senza Internet: WebView2 assente installato dal redistributable incluso, chiave HKLM, Program Files. Su `2edfe80`: installer costruiti e verificati in CI (ricevuta: `perMachine`, `offlineInstaller`, redistributable firmato Microsoft `45769d66…`) | PASS, VM sull'eseguibile precedente (limite 1) |
| Installer/uninstaller multi-account | P8-04: due account standard, install, aggiornamento rc.3→rc.4, disinstallazione, reinstallazione; dati per account conservati byte per byte e non leggibili dall'altro account | PASS, stesso limite 1 |
| Backup pre-upgrade | Non applicabile per decisione dell'autore del 3 dicembre: alla prima distribuzione di Lintra non ci sarà backup. La desktop non ha ancora database o storia persistente, quindi l'aggiornamento non tocca formati persistenti (P8-04). BACKUP-B (D07) resta legato a U-OPS-06/08 e G-REL | non applicabile, non verificato |
| Build CachyOS personale | P8-05: eseguibile di prodotto costruito e provato su CachyOS/Hyprland/Wayland; P8-07: artefatto CI estratto e provato. Su `2edfe80`: build release e smoke sul CachyOS dell'autore (`e280c8a2…`, `NATIVE_DESKTOP_SMOKE_PASS`) | PASS |
| CI CLI/core invariata | Comandi dei passi di `ci.yml` invariati. P8-01 aggiunge solo l'avvio sul push del branch di default (`857b6f9`); P8-02 fa girare i job Windows da una copia del checkout su disco NTFS (`7daa619`). Codice del core invariato tranne l'errore XLSX in `Box` (sotto) e la barriera di un test di durabilità, corretta in P8-03 (`324b67d`). calamine e zip aggiornati per advisory, con autorizzazione dell'autore (P8-02 e P8-08). CI 47133309429: Verify Linux e Windows MSVC, CLI riproducibile e verificata, golden JSONL Linux/Windows identici | PASS, con le eccezioni dichiarate |
| CI dual Rust + TypeScript (P8-01) | Desktop 47133317441: lint, test e build frontend, fmt/test/Clippy/build Rust su Linux e Windows MSVC | PASS |
| SBOM, licenze, advisory (P8-02) | Desktop 47133317441: `SUPPLY_CHAIN_CHECK_PASS`, `SUPPLY_CHAIN_ADVISORIES_PASS` (osv.dev: 480 versioni, 4 advisory, nessuno senza eccezione valida) | PASS |
| Verifier artefatto desktop separato dal CLI (P8-03) | Desktop 47133317441: `artifact_verified=true` Linux; CI 47133309429: verifier CLI Linux e Windows | PASS |
| Riproducibilità, checksum, provenienza (P8-06) | Desktop 47133317441: `reproducible=true` Linux `126e9bc8…` e Windows `15507f3b…`, frontend riproducibile | PASS |
| Smoke per OS dell'estrazione (P8-07) | CachyOS e Windows 11 sugli artefatti di `5021446` | PASS, sull'eseguibile precedente (limite 1) |

## Run remote

| Run | SHA | Esito |
|---|---|---|
| [CI 47133309429](https://github.com/UraganoAngelina/lintra/actions/runs/47133309429) | `2edfe80` | success: Verify Linux e Windows MSVC, reopen snapshot nelle due direzioni, pixel tema e regressione UI, confronto byte JSONL Linux/Windows; `Qualify UI archives` skipped (solo con `ui_packaging`) |
| [Desktop 47133317441](https://github.com/UraganoAngelina/lintra/actions/runs/47133317441), `installer=true` | `2edfe80` | success: Linux (build, smoke X11, verifier, riproducibilità, supply chain), Windows (build, smoke, riproducibilità), installer NSIS con ricevuta |
| [CI 47114136507](https://github.com/UraganoAngelina/lintra/actions/runs/47114136507) | `c2e52ef` | success |
| [Desktop 47114142288](https://github.com/UraganoAngelina/lintra/actions/runs/47114142288), `installer=true` | `c2e52ef` | **failure** solo nel gate advisory: `calamine 0.38.0: advisory RUSTSEC-2026-0628 without exception`; Windows e installer success |

Artefatti della Desktop 47133317441 (scadenza 10 dicembre 2026): eseguibile
Windows (6.917.027 byte), eseguibile Linux (6.761.181 byte), installer
(606.450.872 byte, due setup e ricevuta). Metadati, digest Actions e righe di
gate in [T-MIG-P8-08-evidence/ci/](T-MIG-P8-08-evidence/ci/).

## Correzione richiesta dal gate

RUSTSEC-2026-0628 (calamine, panic e allocazioni illimitate con file
xls/xlsb/ods costruiti ad arte) è uscito il 3 dicembre, dopo la run P8-06.
L'autore ha scelto l'aggiornamento invece di un'eccezione. Dettagli in
[T-MIG-P8-08](T-MIG-P8-08.md).

## Limiti

1. **Prove Windows 11 sull'eseguibile precedente.** Le prove nella VM (P8-04,
   P8-07) sono sull'eseguibile prima di calamine 0.39.0 e zip 9.1.3. Il
   cambiamento tocca le librerie di import degli schemi e di scrittura XLSX;
   configurazione NSIS, redistributable WebView2 e script dell'installer non
   cambiano. Su `2edfe80` gli installer sono costruiti e verificati in CI, su
   Windows Server. L'autore ha deciso di non ripetere la VM (3 dicembre).
2. **Backup pre-upgrade** non applicabile per decisione dell'autore, non
   verificato.
3. calamine e zip aggiornati anche nel core e nel CLI, quindi la CI CLI/core
   non è letteralmente invariata: autorizzazioni dell'autore in P8-02 e P8-08,
   uscite identiche sul workbook normativo e sugli export.
4. Riproducibilità e risultati per OS valgono per toolchain, runner e versioni
   registrati; artefatti Actions temporanei, non release (G-REL).
5. Senza WebView2 il prodotto mostra un dialogo e poi va in panic Tauri
   (exit 101), registrato in P8-07.

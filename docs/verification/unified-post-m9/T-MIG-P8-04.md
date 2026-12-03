# T-MIG-P8-04 — Windows NSIS offline e installazione WebView2

Data 2 dicembre 2026. Stato: **DONE** (3 dicembre): review Codex round 1
**APPROVED** su `e0e9394` con un rilievo MINOR non bloccante (M1, sotto)
(`lintra-review-handoffs/T-MIG-P8-04-CODEX-REVIEW.md`); integrazione per
fast-forward di `integration` a `e0e9394`, senza push. Rischi residui del
rapporto (§8): runtime assente ottenuto per rimozione nella VM e non su un OS
nuovo; negativi dinamici della ricevuta e disinstallazione interattiva con
eliminazione dati NOT_RUN; WebView2 non fissato; installer non firmato, rc.4
solo di prova; verifier Windows, riproducibilità e gate aggregati alle task
successive. Prerequisiti
T-MIG-P8-01 e T-MIG-P8-02 DONE (integrati in `df794a4`, con P8-03). Branch
`work/T-MIG-P8-04` da `integration` `df794a4`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-04`. Commit funzionali `518aaad` e
`d48ba41` (installer e CI); il probe della VM e le evidenze sono nel commit
del dossier.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-04.md` («NSIS
offlineInstaller+perMachine Windows11 senza rete; update/uninstall/reinstall
conservano dati sintetici per-account»; nota: due account, esecuzione non
admin, permessi dello storage per account); `MASTER_PLAN_UNIFICATO.md` §6
punto 6 e G-MIG-8; `docs/adr/ADR-MIG-002.md` (perMachine in Program Files,
esecuzione non elevata, WebView2 offlineInstaller con payload verificato, dati
per account in `%LOCALAPPDATA%\Lintra`, uninstall conservativo, due account
reali); dossier T-MIG-P1-02 (stesso meccanismo provato sullo spike). Il
`TASK_PROMPTS/T-MIG-P8-04.md` originale non è nel kit.

## Decisioni dell'autore (2 dicembre 2026)

1. **Icona:** l'app mark fornito dall'autore
   (`lintra_ui_references/Simbolo Lintra a Nastro Blu e Ciano.png`), non
   ridisegnato, al posto dei segnaposto dello spike.
2. **WebView2:** verifica a ogni build (versione, SHA-256, firma Microsoft),
   senza fissare la versione.
3. **Aggiornamento:** un secondo installer `0.1.1-rc.4` dello stesso sorgente,
   solo per la prova, mai distribuito; la versione nel repository non cambia.
4. **Percorsi:** su Windows i dati per account in `%LOCALAPPDATA%\Lintra`, mai
   nel profilo Roaming.
5. Push del branch e dispatch di Desktop (con installer) e CI.
6. VM: ripetere il caso «runtime assente» con l'installer del prodotto; due
   account standard in vera sessione desktop.

## Cosa cambia

- **`src-tauri/tauri.windows.conf.json`** (nuovo): bundle NSIS
  `installMode: perMachine`, WebView2 `offlineInstaller` silenzioso,
  `allowDowngrades: false`, italiano e inglese, publisher «Lintra». Linux non
  produce bundle (`tauri.conf.json` invariato, `active: false`).
- **Icone** (`src-tauri/icons/128x128.png`, `icon.ico` con 256…16 px): dal
  mark dell'autore con ImageMagick 7.1.2-36, solo ritaglio, centratura su
  quadrato trasparente e ridimensionamento; la rigenerazione dà byte
  identici. `assets-provenance.json` registra sorgente (SHA-256
  `7064297a…`), comandi e hash; `assets.test.mjs` verifica hash e misure.
- **`src-tauri/src/main.rs`**, solo Windows: `resource-budget.json` in
  `%LOCALAPPDATA%\Lintra\config` e profilo WebView2 in
  `%LOCALAPPDATA%\Lintra\webview` (`data_directory`). Senza
  `%LOCALAPPDATA%` l'avvio fallisce invece di ripiegare su un'altra cartella.
  Linux invariato (XDG). Nessuna migrazione: l'app non è mai stata
  distribuita. Test `windows_account_data_stays_under_local_app_data_lintra`.
- **`.github/workflows/desktop-installer.yml`** (nuovo, riusabile): costruisce
  l'installer rc.3 e quello di prova rc.4, poi
  `tests/windows_installer_receipt.ps1` li apre con 7-Zip (senza eseguirli) e
  fallisce se non trova un solo `lintra-desktop.exe` e un solo redistributable
  WebView2 con firma Authenticode `Valid` di Microsoft Corporation; ricevuta
  JSON e installer come artifact (7 giorni), nessuna pubblicazione.
  `desktop.yml` lo chiama solo con l'input manuale `installer: true` (il
  dispatch richiede il workflow sul branch di default; stesso schema di
  `ci.yml` con `ui-package.yml`). Push e pull request invariati.
- **`tests/windows_installer_probe.ps1`** (nuovo): probe della VM, eseguito da
  un task Interactive/Limited nella sessione console dell'account standard
  (vedi sotto).
- **`tests/windows_capture.ps1`**, `docs/RESOURCE_BUDGETS.md`,
  `docs/migration/ipc-v1/BUDGET.md`, `docs/LOCAL_DATA_INVENTORY.md`: i nuovi
  percorsi Windows.

## Cosa NON cambia

Core, CLI, golden, lock, IPC, frontend React, policy CLI/Slint/desktop di
xtask, job Linux. Nessun servizio, task pianificato, updater o telemetria nel
prodotto. Nessuna firma del codice dell'installer (fuori scope; da decidere
per G-REL). Nessun BACKUP-B: l'adapter desktop non ha ancora database o storia
persistente (LocalOnly), quindi l'aggiornamento non tocca formati
persistenti; BACKUP-B resta legato a U-OPS-06/08.

## Test locali (CachyOS, albero di `518aaad`)

Replica `~/.cache/lintra-T-MIG-P8-04/run.sh`, tutti exit 0: lint, 207/207 test
frontend, build; adapter con rimappatura fmt, test 99 passed e 4 ignored,
Clippy, build; `verify-artifact --product desktop`; smoke nativo;
`supply_chain.py check`; 43 test degli script; `git diff --check`. Il diff
collaudato e il commit `518aaad` hanno lo stesso SHA-256 (`af006925…`).
Cross-check Windows locale **NOT_RUN** (manca mingw per `libsqlite3-sys`): il
codice Windows è compilato dalla CI MSVC.

## CI remota (push e dispatch autorizzati dall'autore)

Su `d48ba41`:
- Desktop [46923686578](https://github.com/UraganoAngelina/lintra/actions/runs/46923686578)
  con `installer: true`: **success** in tutti i job (Windows MSVC, Linux,
  installer NSIS).
- CI [46923689613](https://github.com/UraganoAngelina/lintra/actions/runs/46923689613):
  **success** in tutti i job (`Qualify UI archives` skipped per il suo input).
- Il primo dispatch diretto di `desktop-installer.yml` è stato rifiutato da
  GitHub (HTTP 404, workflow assente sul branch di default): da qui `d48ba41`.

Ricevuta dell'installer ([installer-receipt.json](T-MIG-P8-04-win11-20261202/installer-receipt.json)),
verificata sul download:

| Installer | SHA-256 | `lintra-desktop.exe` installato |
|---|---|---|
| `Lintra_0.1.1-rc.3_x64-setup.exe`, 303.151.242 byte | `8273cdc9…` | `ca29a4a1…` |
| `Lintra_0.1.1-rc.4_x64-setup.exe` (solo prova), 303.151.785 byte | `647ace0d…` | `ad3df6d8…` |

Redistributable incluso in entrambi: `MicrosoftEdgeWebView2RuntimeInstaller.exe`,
294.302.984 byte, SHA-256 `45769d66809a9652…`, firma `Valid`, Microsoft
Corporation (thumbprint `B2989172…`). La `file_version` 1.3.319.41 è quella
del programma di installazione; la versione del runtime installato,
158.0.4370.45, è letta nel registro della VM.

## Windows 11 (VM `Windows11-Lintra-Test`)

Windows 11 Enterprise Evaluation build 26300, snapshot
`LINTRA-P8-04-PRETEST-20261202` creato prima e ripristinato dopo. Installer
scaricati dalla CI con hash uguali alla ricevuta, ricontrollati nella VM prima
di ogni installazione. Account standard `lintra-agent` e `lintra-test2`
(creato per la prova), autologon temporaneo con Sysinternals Autologon (firma
Microsoft, `5d96bbc4…`, password casuali mai stampate, nessuna password in
chiaro in Winlogon). Cartella del banco `C:\LintraP804` con ACL Users solo
lettura/esecuzione. [Manifest e log](T-MIG-P8-04-win11-20261202/manifest.json).

| Passo | Esito |
|---|---|
| Rete | Regola outbound Block verso Internet; `1.1.1.1:443` e `8.8.8.8:443` irraggiungibili prima, durante e dopo |
| Runtime assente | WebView2 157.0.4341.60 spostato e deregistrato (procedura P1-02), nessun eseguibile né registrazione |
| Installazione rc.3 `/S` (amministratore) | exit 0; WebView2 **158.0.4370.45 installato dal redistributable incluso** (`/installsource offline /offlinedir`), senza rete; chiave Uninstall in **HKLM**, `C:\Program Files\Lintra` con `lintra-desktop.exe` (`ca29a4a1…`, uguale alla ricevuta) e `uninstall.exe`; nessun servizio |
| `lintra-agent`, stage install | **PASS** (tentativo 2, vedi sotto): sessione console 1 non elevata, finestra «Lintra» visibile e chiusa normalmente (exit 0), `--smoke-test` `LINTRA_DESKTOP_READY` exit 0, profilo in `%LOCALAPPDATA%\Lintra\webview`, niente in `%APPDATA%\it.lintra.desktop` o `%LOCALAPPDATA%\it.lintra.desktop`, Program Files invariato e scrittura negata |
| `lintra-test2`, stage install | **PASS**, come sopra; lettura dei dati di `lintra-agent` (elenco, sentinella, budget) **negata** 3/3 |
| Aggiornamento a rc.4 `/S` | exit 0; HKLM 0.1.1-rc.4, exe `ad3df6d8…` (ricevuta rc.4); dati dei due account **identici byte per byte** |
| `lintra-test2`, stage update | **PASS**, accesso ai dati di `lintra-agent` negato 3/3 |
| Disinstallazione `/S` | exit 0; exe, cartella e chiave HKLM rimossi, nessun collegamento Lintra nel menu Start comune o sul desktop pubblico; budget, sentinelle e profili WebView dei due account **conservati** |
| Reinstallazione rc.4 `/S` | exit 0; dati dei due account identici |
| `lintra-agent`, stage reinstall | **PASS**, accesso ai dati di `lintra-test2` negato 3/3 |
| `lintra-test2`, stage reinstall | **PASS**, accesso ai dati di `lintra-agent` negato 3/3 |
| Ripristino | spegnimento, revert dello snapshot, verifica: niente Lintra, account `lintra-test2`, banco, regola, task, autologon o policy; WebView2 di nuovo 157.0.4341.60; alias `lintra-win` e `lintra-win-admin` funzionanti |

I dati sintetici per account (scritti dal probe allo stage install, mai
riscritti): un `resource-budget.json` in `Lintra\config` e una sentinella in
`Lintra`.

**Rettifica dopo la review (M1, 3 dicembre).** Il probe gira in Windows
PowerShell e `Set-Content -Encoding utf8` scrive il BOM: il parser del budget
rifiuta entrambi i file (`InvalidConfiguration`), come ricostruito da Codex
dagli hash registrati `f93800cd…` e `971555b9…`. Queste evidenze provano la
conservazione byte per byte di un file sintetico per account e l'isolamento,
non il caricamento di un budget valido dal nuovo percorso; i risultati
registrati restano quelli originali. La correzione del probe (JSON senza BOM e
verifica dello stato budget `configured`) non è stata eseguita in VM. ACL della
cartella `Lintra`: SYSTEM, Administrators e il solo account proprietario.

Catture ispezionate: `lintra-agent` install e reinstall, `lintra-test2`
reinstall mostrano l'app (pagina Analisi, «Servizio locale pronto»), icona
nuova su barra e desktop.

**Problemi del banco, non del prodotto:**
1. `lintra-agent` tentativo 1 FAIL «App did not close normally»: il probe
   usava `Process.MainWindowHandle`, che punta a un'altra finestra del
   processo (già noto a `windows_capture.ps1`). Il probe ora cerca la
   finestra visibile «Lintra» e le invia WM_CLOSE. La cattura del tentativo 1
   mostra comunque l'app aperta. Risultato conservato
   (`accounts/lintra-agent/attempt1-install-result.json`); rimossi solo i due
   file sintetici di quel tentativo prima di ripetere.
2. Le catture di `lintra-test2` install e update sono identiche e mostrano la
   pagina privacy del primo accesso di Windows sopra il desktop. I controlli
   funzionali (finestra visibile nella sessione, chiusura exit 0, smoke READY)
   erano PASS. Disattivata la pagina con la policy `DisablePrivacyExperience`
   (solo VM, annullata dal revert), lo stage reinstall di `lintra-test2` mostra
   l'app.
3. L'installer di prova rc.4 cambia la versione dell'installer e dell'exe; la
   versione mostrata dall'app viene da `Cargo.toml` e resta 0.1.1-rc.3.

## Rischi residui

- Runtime assente ottenuto con rimozione controllata in una VM, non con
  un'installazione di Windows nuova.
- Versione del WebView2 non fissata: cambia da build a build; la ricevuta la
  verifica e la registra.
- Installer non firmato: SmartScreen può avvisare; la firma è da decidere per
  G-REL.
- La casella «Elimina i dati dell'applicazione» del disinstallatore NSIS
  interattivo, secondo il template di Tauri, agisce sulle cartelle
  dell'identifier (`%APPDATA%`/`%LOCALAPPDATA%\it.lintra.desktop`), che l'app
  non usa più: non è stata provata (solo disinstallazione silenziosa).
- L'eseguibile Windows del desktop non ha ancora un verifier come quello Linux
  di P8-03 (P8-08).
- Riproducibilità dell'installer non provata (P8-06).

Prossima tecnicamente disponibile: T-MIG-P8-05.

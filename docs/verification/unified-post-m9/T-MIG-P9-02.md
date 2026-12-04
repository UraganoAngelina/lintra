# T-MIG-P9-02 — Piano rollback e coesistenza verificato

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1
**APPROVED** su `bbdfc8b` senza rilievi
(`lintra-review-handoffs/T-MIG-P9-02-CODEX-REVIEW.md`), nel perimetro e con i
limiti dichiarati. Integrazione per fast-forward di `integration` a `bbdfc8b`,
senza push. G-MIG-9 resta NOT_VERIFIED. Prerequisito
T-MIG-P9-01 DONE (integrato in `198b082`). Branch `work/T-MIG-P9-02` da
`integration` `198b082`, worktree `/home/alberto/Desktop/LINTRA/lintra-p9-02`.

**Prodotto provato:** codice `2edfe801ff42b017576cebf57bcffb06daf0bdb5`. `198b082`
ha gli stessi file di prodotto: dopo `2edfe80` cambiano solo documentazione e
stato. Questa task cambia solo documenti e script di prova.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-02.md` («Prova rollback nativa e
  versioned release; no deleting legacy yet»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga T-MIG-P9-02, scheda MIG-P9,
  G-MIG-9, checklist prima del cutover);
- `MASTER_PLAN_UNIFICATO.md` (D14, «Slint conservato fino a cutover qualificato
  e rollback dimostrato»);
- ADR-MIG-001 e ADR-MIG-002 («il rollback usa l'artefatto vecchio qualificato»);
- `MIGRATION_DECISIONS_CURRENT.md` (DEC-MIG-01, CNF-MIG-01), `MIGRATION_BRIDGE.md`,
  `INTERNAL_USE.md`, `RUNBOOK_RELEASE.md`;
- dossier T-P16-08 (release Slint qualificata), T-MIG-P8-04 (installer, banco
  VM), T-MIG-P8-08, T-MIG-P9-01.

Il `TASK_PROMPTS/T-MIG-P9-02.md` originale non è nel kit.

## Preflight

- **Cosa si fa rollback.** Fino al cutover esistono due GUI. Il rollback
  ratificato è verso la GUI legacy Slint (ADR-MIG-001/002), usando una release
  qualificata e versionata: `lintra-ui 0.1.1-rc.1`, sorgente `aa7be4f`,
  qualificata in T-P16-08 (CI 41036453232) con digest d'archivio e
  d'eseguibile. Il sorgente `ui/` è cambiato dopo `aa7be4f` (15 file): il
  rollback usa l'archivio qualificato, non una build del sorgente attuale.
- **Rollback dell'app Tauri a una versione precedente.** L'app desktop non ha
  ancora release (G-REL). Le due versioni versionate disponibili sono gli
  installer rc.3 e rc.4 della stessa CI (Desktop 47133317441 su `2edfe80`,
  ricevuta con digest). rc.4 è l'installer di prova di P8-04. Il prompt chiede
  una «versioned release»: rc.4 → rc.3 prova il meccanismo, non una release
  pubblicata.
- **Downgrade.** `tauri.windows.conf.json` ha `allowDowngrades: false`
  (P8-04), quindi il rollback rc.4 → rc.3 passa da disinstallazione e
  installazione. Il downgrade diretto è una prova negativa.
- **Coesistenza.** Slint non salva impostazioni (preflight Slint-Tauri §6,
  `INTERNAL_USE.md`); Tauri scrive in `%LOCALAPPDATA%\Lintra` e su Linux nelle
  cartelle XDG di `it.lintra.desktop`. La prova controlla che nessuna delle due
  tocchi i file dell'altra.
- **Windows minimo.** Un solo account standard (`lintra-agent`): l'isolamento
  fra due account è già provato in P8-04 e qui non cambia nulla.
- **Nessuna rimozione.** Né `ui/` né il packaging Slint vengono toccati.

## Cosa cambia

- **`docs/RUNBOOK_RELEASE.md`**: nuova sezione «App desktop: rollback e
  coesistenza con Slint (T-MIG-P9-02)». È il piano: coesistenza, rollback verso
  Slint rc.1 (verifica del digest, cartella nuova, `SHA256SUMS`, `--version`),
  rollback dell'app Tauri (disinstalla, installa la versione precedente
  verificata, controlla i dati), cosa non si afferma.
- **`apps/lintra-desktop/tests/legacy_rollback_smoke.py`** (nuovo): prova
  CachyOS. Verifica il digest prima di estrarre, estrae in una cartella nuova,
  controlla nomi, `SHA256SUMS`, `BUILD.json` e `--version`. Poi apre l'app
  Tauri con dati sintetici in cartelle XDG private e, mentre gira, esegue
  `--packaging-check` e `--packaging-startup-check` del legacy. Alla fine
  richiede dati Tauri invariati, nessun file del legacy nelle cartelle XDG e lo
  smoke Tauri READY.
- **`apps/lintra-desktop/tests/windows_legacy_probe.ps1`** (nuovo): la stessa
  prova su Windows 11, nella sessione console di un account standard. Apre
  anche il legacy normalmente (finestra visibile, cattura del desktop con le due
  app, chiusura con exit 0). Richiede dati ed eseguibile Tauri invariati e
  nessun file nuovo in `%LOCALAPPDATA%\Lintra` (escluso il profilo WebView2) o
  in `%APPDATA%`.
- **`apps/lintra-desktop/tests/windows_installer_probe.ps1`**: fase
  `rollback` aggiunta al `ValidateSet`. Fa gli stessi controlli di `update` e
  `reinstall` (dati della fase `install` invariati, finestra, smoke, profilo,
  Program Files).

## Prove native

### CachyOS (Hyprland, WebKitGTK)

Tauri: eseguibile `e280c8a2…` (build release di `1d4ad8a`, prodotto uguale a
`2edfe80`, lo stesso di T-MIG-P9-01). Legacy: archivio Linux qualificato
`ffc7655c…`.

| Prova | Esito |
|---|---|
| [Positiva](T-MIG-P9-02-evidence/linux/linux-legacy.json) | **PASS**: eseguibile legacy `37ed4b28…` (= T-P16-08), `--version` `lintra-ui 0.1.1-rc.1 (commit aa7be4f…)`, `ui_self_check=ok schemas=1 pixels=307200`, `ui_native_startup=ok`; app Tauri viva per tutta la prova; budget e sentinella Tauri invariati; nessun file del legacy nelle cartelle XDG; smoke Tauri dopo il rollback `LINTRA_DESKTOP_READY` exit 0 |
| [Negativa](T-MIG-P9-02-evidence/linux/linux-legacy-negative.json), digest sbagliato | **PASS**: archivio rifiutato prima dell'estrazione, exit 1 |

Primo tentativo positivo: FAIL per due file in `cache/mesa_shader_cache`, la
cache shader del driver grafico, che scrive anche il processo WebKit dell'app
Tauri ancora aperta. Non è un dato di Lintra: lo script la esclude
(commento nel codice) e il secondo tentativo passa.

### Windows 11 (VM `Windows11-Lintra-Test`)

Windows 11 Enterprise Evaluation build 26300. Snapshot
`LINTRA-P8-04-PRETEST-20261202` ripristinato prima e dopo. Banco
`C:\LintraP902` (ACL Users solo lettura ed esecuzione, parsing dei probe prima
dell'uso), Internet bloccato in uscita (1.1.1.1 e 8.8.8.8 irraggiungibili).
Autologon Sysinternals con firma Microsoft `Valid` (`5d96bbc4…`), password
casuale mai stampata. Script amministrativi e record di ogni passo in
[`win11/admin`](T-MIG-P9-02-evidence/win11/admin/) e
[`win11/records`](T-MIG-P9-02-evidence/win11/records/); risultati
dell'account in [`win11/agent`](T-MIG-P9-02-evidence/win11/agent/).

Artefatti, con hash ricontrollati nella VM:

| Artefatto | SHA-256 | Fonte |
|---|---|---|
| `Lintra_0.1.1-rc.4_x64-setup.exe` | `25bb4795…` | ricevuta CI 47133317441 su `2edfe80`; exe installato `4238b777…` |
| `Lintra_0.1.1-rc.3_x64-setup.exe` | `7bcead8b…` | stessa ricevuta; exe installato `45c97a4a…` |
| `lintra-ui-0.1.1-rc.1-x86_64-pc-windows-msvc.zip` | `ac265cc3…` | T-P16-08; exe `e329efda…` |

| Passo | Esito |
|---|---|
| Installazione rc.4 `/S` (amministratore) | exit 0, HKLM `0.1.1-rc.4` |
| `lintra-agent`, fase `install` | **PASS**: sessione console 1 non elevata, finestra «Lintra» chiusa con exit 0, smoke READY, exe `4238b777…`, dati sintetici scritti, Program Files invariato e scrittura negata |
| `lintra-agent`, legacy accanto a Tauri | **PASS** (tentativo 2): digest e cinque nomi, `SHA256SUMS`, exe `e329efda…`, `--version` con `aa7be4f`, self-check e avvio nativo exit 0; con l'app Tauri aperta, finestra legacy visibile ([cattura](T-MIG-P9-02-evidence/win11/agent/P9-02/legacy-and-tauri-desktop.png)) e chiusa con exit 0; Tauri ancora aperta, poi chiusa con exit 0; budget, sentinella ed exe Tauri invariati; nessun file aggiunto in `%LOCALAPPDATA%\Lintra` fuori dal profilo WebView2, nessuna cartella Lintra in `%APPDATA%` |
| Downgrade diretto: rc.3 `/S` sopra rc.4 | **rifiutato**: exit 2 in meno di 5 minuti, senza dialoghi bloccanti; versione HKLM ed exe rc.4 invariati |
| Disinstallazione rc.4 `/S` | exit 0; exe, cartella, chiave HKLM e collegamenti rimossi; budget, sentinella e profilo WebView2 (185 file) conservati |
| Installazione rc.3 `/S` | exit 0, HKLM `0.1.1-rc.3`, exe `45c97a4a…` |
| `lintra-agent`, fase `rollback` | **PASS**: finestra e smoke READY con rc.3, budget e sentinella con gli stessi hash della fase `install` |
| Ripristino | spegnimento, revert dello snapshot, verifica: niente Lintra, banco, regola, task, autologon, dati o cartella legacy dell'account |

Problemi del banco, nessuno del prodotto:
1. **Legacy non eseguito al primo avvio.** Il wrapper `run-stage.ps1` (v1)
   usciva con `$LASTEXITCODE` = `$null` dopo la fase `install` riuscita. Il
   probe non lancia comandi nativi, quindi la variabile resta vuota. La v2
   controlla il valore e rende `-Stage` opzionale. Nelle evidenze c'è solo la
   v2: la v1 è stata sovrascritta, il suo hash (`38086f70…`) è nel record
   `01-acl`. Il probe legacy è stato
   avviato nella stessa sessione console già aperta, senza ripetere `install`.
2. **Probe legacy, tentativo 1 FAIL** ([risultato](T-MIG-P9-02-evidence/win11/agent/P9-02/attempt1-legacy-result.json)):
   `Sort-Object` di PowerShell ignora maiuscole e minuscole, la lista attesa
   era in ordine ASCII. Corretto ordinando anche la lista attesa; il confronto
   dei nomi resta esatto. La cartella di estrazione ora si crea solo dopo il
   controllo dei nomi. Il tentativo 1 aveva lasciato una cartella vuota, che
   l'amministratore ha verificato vuota e rimosso
   ([record](T-MIG-P9-02-evidence/win11/records/06-legacy-retry.json)).
3. **Record mancante.** Il passo `05-legacy-now` è stato eseguito (lo
   confermano `05b-check` e i risultati), ma il suo record non esiste:
   `vmrun.py` non decodificava l'output di `query user` in codepage italiana.
   Ora decodifica con `errors="replace"`.

## Cosa NON cambia

Prodotto (core, CLI, adapter desktop, frontend, golden, lock, workflow),
sorgente e packaging Slint, configurazione dell'installer. Nessuna rimozione
del legacy. Nessun BACKUP-B: l'app desktop non ha storage persistente (P8-04,
G-MIG-8).

## Test e CI

| Verifica | Comando | Esito |
|---|---|---|
| Test degli script | `python3 -m unittest discover -s scripts/tests` | PASS, 50 test, exit 0 |
| Workspace e confine core/CLI | `python3 scripts/check_workspace.py` | PASS, exit 0 |
| Sintassi | `python3 -m py_compile apps/lintra-desktop/tests/legacy_rollback_smoke.py`; parsing PowerShell nella VM (`01-acl`, `05-legacy-now`, `06-legacy-retry`) | PASS |
| `git diff --check` | sul commit | PASS |
| Prova CachyOS | `python3 apps/lintra-desktop/tests/legacy_rollback_smoke.py <archivio> ffc7655c… <lintra-desktop> <result.json>` | PASS, più la negativa |
| Prova Windows 11 | banco in `win11/admin` | PASS (vedi sopra) |
| Rust, frontend, build | — | NOT_RUN: nessun file di prodotto cambiato, vale la CI di `2edfe80` (CI 47133309429, Desktop 47133317441) |
| CI remota sul commit | — | NOT_RUN: nessun push autorizzato |

Nessuna workflow esegue i nuovi script: sono prove native personali come
`extracted_smoke.py` e `windows_installer_probe.ps1`.

## Rischi residui

- Il rollback Tauri è provato fra rc.4 e rc.3 dello stesso sorgente. Una vera
  release precedente non esiste ancora (G-REL).
- Il rollback verso Slint perde l'interfaccia Full: Slint fa solo LocalOnly e
  le analisi Full restano sulla CLI (`validate-flow`).
- La release Slint rc.1 è di `aa7be4f` (30/10). Il suo comportamento normativo
  è quello qualificato allora. La prova di oggi non riconfronta i risultati
  delle due GUI: lo fanno i golden della CI per il core.
- Senza storage persistente il rollback non prova compatibilità di formati: la
  prova servirà con U-OPS-06/08.
- Windows: un solo account, nessuna prova da utente con il solo installer
  scaricato dal browser (gli installer arrivano dalla ricevuta CI).

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P9-08 (signoff
Full, firma umana). T-MIG-P9-03 (cutover) richiede P9-01, P9-02 e P9-08.

# T-MIG-P8-07 — Smoke multi-OS estrazione e casi negativi

Data 3 dicembre 2026. Stato: **DONE** (3 dicembre): review Codex round 1
CHANGES_REQUESTED (R1 MAJOR digest dello zip verificato dopo l'avvio, R2 MAJOR
app Windows non chiusa su errore dello script), round 2 **APPROVED** su
`a0b0232` senza nuovi rilievi (`lintra-review-handoffs/T-MIG-P8-07-CODEX-REVIEW.md`);
integrazione per fast-forward di `integration` a `a0b0232`, senza push. Rischi
residui del rapporto (§8): senza WebView2 dialogo modale e poi panic Tauri
exit 101, non un'uscita controllata; negativa senza isolamento di rete;
risultati limitati alle versioni registrate; artefatti Actions temporanei.
Prerequisiti
T-MIG-P8-04, T-MIG-P8-05 e T-MIG-P8-06 DONE (integrati in `735ddb3`). Branch
`work/T-MIG-P8-07` da `integration` `735ddb3`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-07`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-07.md` («Risultato registrato
per ciascun OS con versioni WebView e limiti, non una CI generica»);
`FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` riga P8-07; `MASTER_PLAN_UNIFICATO.md`
D14 (Windows 11 prodotto, Linux solo build e smoke personale CachyOS);
`AGENTS.md`, VM Windows 11 ad uso selettivo; dossier T-MIG-P8-04 (installer e
WebView2), T-MIG-P8-05 (runtime CachyOS, negativa WebKit) e T-MIG-P8-06
(artefatti CI con `BUILD.json` e `SHA256SUMS`); T-MIG-P1-02 e P1-07 (WebView2
presente/assente). Il `TASK_PROMPTS/T-MIG-P8-07.md` originale non è nel kit.

## Cosa si prova e cosa no

«Estrazione» qui vuol dire l'artefatto desktop che la CI pubblica da P8-06:
lo zip di Actions con eseguibile, `BUILD.json` e `SHA256SUMS`. Su ciascun OS
del prodotto (Windows 11 e il CachyOS personale) lo zip originale viene
scaricato, estratto in una cartella nuova con spazi e lettere accentate nel
nome, verificato, avviato, e poi sottoposto a due casi negativi: un byte
alterato e il runtime WebView mancante. I runner della CI (Ubuntu 24.04 con
Xvfb, Windows Server 2025) restano CI generica e non contano come risultato
per OS.

Scope Windows deciso dall'autore: VM minima, solo account standard
`lintra-agent`, nessun privilegio amministrativo, nessuno snapshot, nessuna
rimozione reale di WebView2. Il caso «runtime assente» con WebView2 rimosso e
provisioning offline è già provato da P1-02 e P8-04 (installer) e non si
ripete. Il login nella sessione console della VM l'ha fatto l'autore a mano;
la password non compare in script, log o evidenze.

Non coperto: installer NSIS (P8-04), riproducibilità (P8-06), prove fra
account diversi, rete (la VM era online, la negativa controlla solo che non
partano processi EdgeUpdate).

## Cosa è cambiato

- `apps/lintra-desktop/tests/extracted_smoke.py`: harness Linux (Python
  stdlib). Controlla il digest dello zip contro quello dichiarato da Actions,
  accetta solo i tre file attesi al primo livello (niente cartelle, nomi
  diversi o path traversal) prima di scrivere qualcosa, verifica che
  `SHA256SUMS` copra esattamente gli altri due file e che `BUILD.json`
  indichi lo stesso eseguibile, lancia `tests/native_smoke.py` sull'eseguibile
  estratto, registra OS e versione di WebKitGTK, rifiuta la copia con un byte
  alterato e usa `scripts/tauri_runtime_missing_library.py` (P8-05) per la
  negativa WebKit. Cancella la cartella di estrazione e scrive un JSON.
  `--self-test` prova le regole su artefatti sintetici.
- `apps/lintra-desktop/tests/extracted_smoke.ps1`: stessa sequenza per
  Windows PowerShell 5.1 (la VM non ha Python). Va eseguito nella sessione
  console di un utente standard (task pianificato `/IT`), e lo verifica.
  Negativa: `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` punta a una cartella vuota;
  il dialogo d'errore deve comparire entro 30 s con il testo atteso, viene
  letto via UI Automation e chiuso con `WM_CLOSE`; poi l'app deve finire con
  codice diverso da zero, senza `READY` e senza nuovi processi EdgeUpdate.
- `scripts/tests/test_extracted_smoke.py`: esegue il self-test con gli altri
  test degli script, quindi in CI su Linux e Windows.

Prodotto, core, CLI, workflow, lock e IPC non cambiano.

## Artefatto provato

Desktop run 47086727225 su `50214469` (commit funzionale del rework P8-06),
artefatti in scadenza il 10 dicembre 2026, scaricati con
`gh api …/actions/artifacts/<id>/zip`:

| Zip | Digest Actions = digest locale | Eseguibile |
|---|---|---|
| `lintra-desktop-linux-5021446…` (6.761.254 byte) | `95d1649f…` | `66276a43…` |
| `lintra-desktop-windows-5021446…` (6.910.657 byte) | `4f0df386…` | `061cf705…` |

## Risultati per OS

| | CachyOS (personale) | Windows 11 (VM) |
|---|---|---|
| Sistema | CachyOS, kernel 7.3.5-2-cachyos, Wayland/Hyprland | Windows 11 Enterprise Evaluation 26H2, build 26300.9457, x64 |
| WebView | WebKitGTK `webkit2gtk-4.1 2.54.3-1` | WebView2 Runtime 158.0.4370.45 (HKLM) |
| Utente | `alberto`, sessione grafica | `lintra-agent` standard, non elevato, sessione console 1 |
| Cartella | `/tmp/Lintra prova àè <casuale>/artifact` | `%TEMP%\Lintra prova àè <casuale>\artifact` |
| Zip, inventario, `SHA256SUMS`, `BUILD.json` | PASS | PASS |
| Smoke `--smoke-test` | PASS: `NATIVE_DESKTOP_SMOKE_PASS`, exit 0, un `LINTRA_DESKTOP_READY` | PASS: exit 0, un `LINTRA_DESKTOP_READY`, stessa sessione console |
| Byte alterato | PASS: rifiutato, `digest mismatch: lintra-desktop` | PASS: rifiutato, `digest mismatch: lintra-desktop.exe` |
| Runtime mancante | PASS: WebKit mascherato, loader exit 127 (`libwebkit2gtk-4.1.so.0`), libreria host invariata | PASS: dialogo «Could not find the WebView2 Runtime…», dopo la chiusura exit 101, nessun `READY`, nessun nuovo processo EdgeUpdate |
| Cartella rimossa | sì | sì |
| Esito | `EXTRACTED_SMOKE_PASS`, exit 0 | `EXTRACTED_SMOKE_PASS`, exit 0 |

[CachyOS](T-MIG-P8-07-smoke-20261203/cachyos.json),
[Windows 11](T-MIG-P8-07-smoke-20261203/windows11.json),
[dialogo](T-MIG-P8-07-smoke-20261203/windows11-missing-runtime-dialog.png)
(schermata della VM durante una corsa diagnostica dello stesso caso); `windows11.json`
nella VM aveva fine riga CRLF (sha256 `5185c0880c6d3448…`), qui è normalizzato a LF
come fa Git,
[manifest](T-MIG-P8-07-smoke-20261203/MANIFEST.sha256).

## Limiti emersi

1. **Windows senza WebView2: messaggio chiaro ma uscita per panic.** Tauri
   mostra un dialogo modale e aspetta l'utente. Chiuso il dialogo, il setup
   fallisce e Tauri va in panic (`tauri-2.12.5/src/app.rs:1444`, «Failed to
   setup app: … Could not find the webview runtime»), exit 101. L'interfaccia
   non parte e non parte nessuna riparazione online, ma non è un'uscita
   controllata. Il dialogo invita a scaricare WebView2 da
   Microsoft: in un ambiente offline la strada corretta è l'installer NSIS
   (P8-04), che include il runtime. Cambiarlo tocca il prodotto, fuori scope.
2. **Lo zip di Actions non conserva il bit di esecuzione** dell'eseguibile
   Linux: dopo l'estrazione serve `chmod +x`. Su Windows non conta.
3. **Il registro dice «Windows 10»** (`ProductName`) anche su Windows 11:
   l'harness registra il valore grezzo e `windows_11 = true` dalla build
   (≥ 22000). Il watermark della VM conferma Windows 11 Enterprise Evaluation.
4. All'uscita dello smoke Windows WebView2 scrive su stderr
   `Failed to unregister class Chrome_WidgetWin_0. Error = 1412`: messaggio
   di Chromium alla chiusura, exit 0, nessun effetto.
5. Eseguibile Linux compilato su Ubuntu 24.04 e provato sul CachyOS
   personale: vale per questo host e queste versioni, nessuna portabilità
   Linux dedotta (come P8-05).
6. La negativa Windows simula il runtime mancante con la variabile ufficiale
   di WebView2, senza rimuoverlo (scelta dell'autore).

## Come si è arrivati al PASS su Windows

Tre esecuzioni dell'harness Windows nella sessione console:

1. FAIL dell'harness: leggeva la sessione dell'app dopo l'uscita (vuota) e
   trattava la negativa come uscita entro 60 s. L'app invece era ferma sul
   dialogo d'errore (schermata della VM).
2. FAIL dell'harness: dialogo trovato e testo letto via UI Automation, ma il
   pulsante OK non era raggiungibile come controllo premibile.
3. PASS: sessione letta all'avvio, dialogo chiuso con `WM_CLOSE`.

L'app e l'artefatto sono gli stessi nelle tre esecuzioni; è cambiato solo
l'harness.

## Comandi ed esiti

| Comando | Esito |
|---|---|
| `python3 apps/lintra-desktop/tests/extracted_smoke.py --self-test` | PASS, exit 0 |
| `python3 apps/lintra-desktop/tests/extracted_smoke.py <zip linux> sha256:95d1649f… cachyos.json` | PASS, exit 0 |
| VM: `schtasks /Create … /IT` + `/Run` → `powershell -File extracted_smoke.ps1 -Zip <zip windows> -ExpectedSha256 sha256:4f0df386… -Output windows11.json` | PASS, exit 0 (terza esecuzione) |
| `python3 -B -m unittest discover -s scripts/tests` | PASS, 50 test, exit 0 |
| `git diff --check` | PASS, exit 0 |
| `sha256sum --check MANIFEST.sha256` | PASS |

Non eseguiti: CI remota sul branch (nessun push autorizzato; il nuovo test
gira con gli altri test degli script in `ci.yml` e `ui-package.yml`);
PSScriptAnalyzer o PowerShell locale (non installati: l'esecuzione reale
nella VM è la verifica dello script).

## Stato lasciato nella VM

Task pianificati `LintraP807Smoke` e `LintraP807Neg` rimossi, cartella
`C:\Users\lintra-agent\LintraP807` rimossa, nessuna cartella `Lintra prova*`
rimasta in `%TEMP%`, nessun processo `lintra-desktop`. Resta il profilo
WebView2 `%LOCALAPPDATA%\Lintra\webview` di `lintra-agent`, creato dagli
smoke (contenuto non ispezionato). Nessun
privilegio amministrativo usato, nessuno snapshot.

## Rischi residui

- Uscita per panic senza WebView2 (limite 1), da decidere se correggere nel
  prodotto.
- Risultato valido per le versioni registrate: un aggiornamento automatico di
  WebView2 o di WebKitGTK richiede una nuova prova.
- Gli artefatti provati scadono il 10 dicembre e non sono una release (G-REL).
- G-MIG-8 resta aperto fino a T-MIG-P8-08.

## Rework 1 (review Codex round 1)

Rapporto: `lintra-review-handoffs/T-MIG-P8-07-CODEX-REVIEW.md`,
CHANGES_REQUESTED su `5592d3e`, due rilievi MAJOR, entrambi accolti.

**R1, digest esterno verificato troppo tardi.** I due harness segnavano il
digest dello zip diverso da quello di Actions, ma proseguivano lo stesso con
estrazione e avvio, e fallivano solo alla fine. `SHA256SUMS` dentro lo zip non
può garantire lo zip stesso. Ora entrambi si fermano subito: scrivono un esito
con `rejected_before_extraction=true` ed escono con 1, senza creare cartelle né
avviare processi. In Python OS e WebView si leggono dopo questo controllo. Il
self-test (eseguito da `scripts/tests/test_extracted_smoke.py`) prova uno zip
coerente con digest esterno sbagliato, con `tempfile.mkdtemp` e
`subprocess.Popen` sostituiti da funzioni che falliscono. Una mutazione che
salta il controllo anticipato fa fallire il self-test.

**R2, app Windows non chiusa su errore.** Fra l'avvio della negativa e
`Stop-App` un errore o un'interruzione lasciava l'app ferma sul dialogo. Ora
ogni app avviata dallo script (smoke e negativa) è dentro un `try/finally` con
`Close-App`: se è ancora viva la termina, attende e rilascia il processo,
prima che il `finally` esterno rimuova la cartella. Tocca solo il processo
avviato dallo script, mai processi per nome. Lo switch `-InjectDialogFailure`
lancia un errore subito dopo l'avvio della negativa, come prova del percorso.

Prove nella VM, sessione console di `lintra-agent` (login dell'autore, nessun
admin né snapshot), eseguite da un task `/IT` con lo script corretto e lo stesso
zip ([esiti](T-MIG-P8-07-rework1/rework1-runs.json)). Dopo ogni prova sono stati
contati i processi `lintra-desktop` e le cartelle `Lintra prova*` in `%TEMP%`:

| Prova | Esito | Processi / cartelle dopo |
|---|---|---|
| Digest atteso tutto zero | exit 1, `zip digest differs from Actions`, [esito](T-MIG-P8-07-rework1/windows11-digest-mismatch.json) senza estrazione né smoke | 0 / 0 |
| `-InjectDialogFailure` | exit 1 con l'errore iniettato, nessun esito scritto | 0 / 0 |
| Percorso nominale | `EXTRACTED_SMOKE_PASS`, exit 0, [esito](T-MIG-P8-07-rework1/windows11.json) | 0 / 0 |

Su CachyOS, con lo script corretto: digest sbagliato rifiutato con exit 1 e
nessuna cartella `Lintra prova*` in `/tmp`
([esito](T-MIG-P8-07-rework1/cachyos-digest-mismatch.json)); percorso nominale
PASS ([esito](T-MIG-P8-07-rework1/cachyos.json)). Risultati per OS invariati
rispetto alla tabella sopra: stessi eseguibili (`66276a43…`, `061cf705…`),
stesse versioni WebView, stessi esiti dei negativi (Windows exit 101 dopo il
dialogo). Le evidenze di `T-MIG-P8-07-smoke-20261203/` restano come storia del
round 1. Gli esiti Windows sono stati normalizzati a LF come il round 1.
[Manifest](T-MIG-P8-07-rework1/MANIFEST.sha256).

| Comando | Esito |
|---|---|
| `python3 apps/lintra-desktop/tests/extracted_smoke.py --self-test` | PASS, exit 0 |
| Self-test su una copia senza il controllo anticipato | FAIL atteso (`extraction or launch after a digest mismatch`) |
| `python3 -B -m unittest discover -s scripts/tests` | PASS, 50 test, exit 0 |
| VM: le tre prove della tabella | come in tabella |
| `git diff --check integration HEAD` | PASS |

Stato VM dopo il rework: task `LintraP807Rework` e cartella
`C:\Users\lintra-agent\LintraP807` rimossi, nessun processo `lintra-desktop`.
Non eseguiti: CI remota (nessun push), PowerShell locale.

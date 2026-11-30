# T-MIG-P7-06 — A11y, keyboard, DPI e localizzazione

Data 30 novembre 2026. Stato: **IN_REVIEW** (non DONE). Prerequisito
T-MIG-P7-02 DONE. Branch `work/T-MIG-P7-06` da `integration` `afddb06`,
worktree `/home/alberto/Desktop/LINTRA/lintra-p7-06`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-06.md`; MIGRATION_PLAN v1.1
riga P7-06 («Parità di flussi e contrasti ratificati; pixel compare non
identico cross-engine»); MASTER_PLAN_UNIFICATO (riga P7-06, G-MIG-7);
`MIGRATION_SCOPE_PARITY.md` (redesign responsive, keyboard/focus/a11y,
nessun overflow incontrollato); `MIGRATION_DECISIONS_CURRENT.md` (CNF-MIG-03:
nessuna uguaglianza pixel Slint/WebView); brief
`ui-design-documentation/MIGRATION_TAURI_BRIEF.md`, sezioni «Direzione e
fonti visive» e «Acceptance UX e visiva»; dossier P1-05 (DPI), P5-01
(scala 2×), P5-08 (keyboard/UX approvata) e P6-01…P6-10. Il
`TASK_PROMPTS/T-MIG-P7-06.md` originale non è nel kit.

## Preflight

- **Ratificato dal brief:** testo ad almeno 4,5:1 nei due temi; focus e
  stato non affidati al solo colore; ogni controllo con label e stati
  leggibili; Tab nell'ordine di lavoro, tabella fino al dettaglio senza trap;
  annunci accessibili; reduced-motion; render per tema, scala 1×/2× e
  viewport 640×480, 1024×768, 1366×768, 1920×1080, 1920×1200; DPI 200% con
  scroll e focus nella work area, senza dimensioni forzate fuori monitor.
- **Già coperto:** test di contrasto su 9 coppie (P5-01), 80 scenari nativi
  solo da tastiera (P5-08, estesi in P6), scala 2× della shell (P5-01),
  Windows 200% per Analisi (P5-08). Queste prove precedono Risultati,
  dettaglio, domini ed export (P6) o non li coprono a 2× e alle viewport
  grandi.
- **Monitor disponibili:** 1920×1080 e 1920×1200 a scala 1, con work area
  1780×1040 e 1780×1160 (barre e margini riservati). Una finestra di
  1920×1080 uscirebbe dal monitor, cosa che il brief vieta: le viewport
  grandi si verificano a work area piena.
- **Pixel:** il confronto è per semantica, geometria e catture, non per
  uguaglianza di pixel con Slint (CNF-MIG-03).

## Cosa cambia

Solo test, harness e configurazione del comando di test: nessun file in
`src/` o `src-tauri/` cambia.

- `tests/a11y.mjs` (nuovo): oracolo sul markup statico. Ogni elemento
  interattivo ha un nome accessibile. `for`, `aria-labelledby`,
  `aria-describedby` e `aria-controls` puntano a id esistenti. Gli id sono
  unici e le immagini hanno `alt`.
- `tests/a11y-setup.mjs` (nuovo) e `package.json`: `npm test` carica il
  modulo con `node --import`. Ogni `renderToStaticMarkup` della suite passa
  dall'oracolo, e un render non conforme fa fallire il test che lo produce.
  È un rafforzamento del gate.
- `tests/a11y.test.mjs` (nuovo): casi positivi e negativi dell'oracolo, più
  la prova che l'hook è attivo.
- `tests/shell.test.mjs`: il contrasto passa da 9 a 26 coppie testo/sfondo
  e il focus da 3 a 7 sfondi. Un guardiano legge `style.css` e le classi dei
  componenti e fallisce se un colore di testo o di sfondo non ha una coppia
  verificata. Gli sfondi solo grafici sono elencati a parte.
- `tests/native_capture.py`: `WORKAREA_SCENARIOS`, i flussi di Risultati
  di P6 a work area piena su un monitor nominato.

## Contrasto

[Matrice calcolata](T-MIG-P7-06-native/contrast-matrix.txt), formula WCAG 2
come nel test. Il gate è il test; la matrice è solo una stampa informativa.

- Testo: tutte le 26 coppie usate superano 4,5:1 nei due temi. Le più basse
  sono `success/success-bg` chiaro 5,09, `muted/selected-bg` chiaro 5,49,
  `error/error-bg` e `warn/warn-bg` chiaro 5,75.
- Focus (`accent`): almeno 3:1 su tutti i 7 sfondi focalizzabili; minimo
  6,51 (`warn-bg` scuro).
- Non testo (osservazione, non ratificata): `accent-bar` sul `surface`
  chiaro vale 2,13:1. È la barra di selezione della navigazione e il
  riempimento della barra di avanzamento. La selezione ha anche sfondo,
  colore del testo e `aria-current`; l'avanzamento ha anche fase e testo.
  Lo stato non dipende dal solo colore, come chiede il brief. I colori delle
  serie dei grafici valgono almeno 3,64:1 e i valori sono scritti accanto.

## Semantica, tastiera, movimento e lingua

- **Label e riferimenti:** con l'hook attivo, i 254 render dei test esistenti (tutti
  i componenti `.tsx`; `main.tsx` li compone) non hanno problemi. Mutazione:
  tolta la `aria-label` di «Pagina precedente», 4 test falliscono con il
  pulsante senza nome.
- **Contrasto, mutazioni:** `muted` chiaro portato a `#8a96a6` → fallisce
  `light muted/bg 2.78`. Una coppia nuova (`brand-slate` su `chart-track`)
  → il guardiano la segnala.
- **Reduced motion:** l'unica animazione (barra della run) si ferma sotto
  `prefers-reduced-motion`. Le altre sono transizioni di colore da 120–150 ms,
  senza movimento.
- **Lingua:** `<html lang="it">`. Testi, label e annunci sono in italiano. I
  numeri usano sempre `it-IT` esplicito o il raggruppamento già testato di
  Risultati. Alcuni messaggi delle diagnostiche sono in inglese
  nello schema sintetico: arrivano da Rust e non vengono riscritti nel
  renderer.
- **Tastiera e flussi:** campagna nativa completa sul binario del branch:
  80 scenari solo da tastiera, più la chiusura durante una run da 245 MB.
  Comprendono selezione, file, budget, run, cancel, Risultati, filtri,
  dettaglio, guida, domini, reference, export, Full, iniezioni e
  Informazioni, a 640×480, 1024×768 e 1366×768, nei due temi.
  [Ricevuta](T-MIG-P7-06-native/full-campaign-receipt.json): ogni
  sequenza cambia i pixel rispetto alla base della stessa dimensione e ha la
  propria immagine; i file esportati coincidono con quelli attesi; il
  collector loopback ha ricevuto 0 connessioni; la chiusura durante la run
  esce con codice 0 in 0,02 s senza spool. Le immagini restano in
  `~/.cache/lintra-p706-out/full-campaign/` (hash nella ricevuta).

## Viewport grandi e scala 2×

Binario `8b0a26f757e188b4e307f1d6651ed27adb32e5cd6572d3287666096b96dad875`.

| Monitor | Scala | Work area (CSS) | Scenari | Esito |
|---|---|---|---|---|
| eDP-1 1920×1080 | 1 | 1780×1040 | 8 + base | PASS ([ricevuta](T-MIG-P7-06-native/workarea-1920x1080/receipt.json)) |
| HDMI-A-1 1920×1200 | 1 | 1780×1160 | 8 + base | PASS ([ricevuta](T-MIG-P7-06-native/workarea-1920x1200/receipt.json)) |
| headless 1920×1080, temporaneo | 2 | 820×500 (1640×1000 fisici) | 7 della shell + 8 | PASS ([ricevuta](T-MIG-P7-06-native/scale2/receipt.json)) |

Gli scenari sono: Analisi, griglia, griglia nel tema alternativo, dettaglio,
valori del dominio, export, dettaglio Full con contesto S/T e Informazioni
con l'ultimo report. A work area piena griglia e dettaglio stanno affiancati
e il pannello di dettaglio scorre al proprio interno. A 2× le stesse viste si
impilano. Il focus resta visibile sui valori del dominio, sul formato di
export e sul titolo dopo la navigazione. L'output headless è stato creato con
`hyprctl output create headless` e `hl.monitor({scale = 2})`, poi rimosso; i
monitor reali sono rimasti invariati.

## Osservazione aperta: scorrimento orizzontale nello stato export

Nella cattura dell'export a 640×480 (già in P6-08) e a 820×500 a 2× compare,
oltre a quella interna della griglia, una barra di scorrimento orizzontale
di pagina. La sua proporzione indica un contenuto largo ≈1.370 px CSS. Il
dettaglio a 640×480 e le altre viste scorse non la mostrano. Ho
riprodotto la vista con lo stesso CSS in WebKitGTK offscreen (markup statico
di AppShell, Risultati, griglia ed export, testi corti e lunghi) a 640 e 820
px: `scrollWidth` è uguale alla viewport e solo la tabella supera il bordo,
dentro il proprio contenitore scorrevole. Non ho trovato la causa e non ho
cambiato il CSS senza averla verificata. Il contenuto resta raggiungibile da
tastiera. Non è una regressione di questa task; serve una verifica nel DOM
vivo (per esempio con una build di debug con inspector), da decidere con
l'autore.

## Test

| Comando | Esito |
|---|---|
| `npm run lint` | PASS (0) |
| `npm test` (con l'hook a11y) | PASS (0), 204 test (200 + 4) |
| `npm run build` | PASS (0) |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS (0) |
| `cargo test … --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 2` | PASS (0), 98 passed, 4 ignored |
| `cargo clippy … --all-targets … -- -D warnings` | PASS (0) |
| `cargo build … --release …` | PASS (0), binario `8b0a26f7…` |
| `python3 tests/security_audit.py` / `native_smoke.py <bin>` | PASS (0) / PASS (0) |
| `native_capture.py <bin> <out>` (campagna completa) | PASS (0), 80 scenari + chiusura durante la run |
| `LINTRA_CAPTURE_ONLY=workarea- native_capture.py <bin> <out> eDP-1` / `HDMI-A-1` | PASS (0) / PASS (0) |
| `native_capture.py <bin> <out> LINTRA-P706` (scala 2) | PASS (0), 15 scenari |
| Mutazioni (label, contrasto, coppia nuova) | i test falliscono come atteso |
| Windows 11 / WebView2 al 200%, CI remota | NOT_RUN (checkpoint del blocco P7) |

`npm ci` è bloccato da engine-strict (Node 26.13.1 contro il pin 26.13.0):
`node_modules` copiati da P7-05, stesso lockfile.

## Rischi residui

- Nessuna prova su Windows/WebView2 in questa task: il 200% di Windows c'è
  per Analisi (P5-08), non per le viste di P6.
- L'oracolo legge il markup statico. Lo stato dinamico (focus dopo un
  aggiornamento, annunci al momento giusto) resta coperto dalle catture
  native e dai test esistenti, non da questo controllo.
- Lo scorrimento orizzontale nello stato export resta senza causa nota.
- Nessuna prova con lettori di schermo reali (Orca/NVDA): il brief non la
  ratifica e non è stata eseguita.

Prossime tecnicamente disponibili: T-MIG-P7-07.

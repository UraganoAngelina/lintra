# T-MIG-P7-06 — A11y, keyboard, DPI e localizzazione

Data 30 novembre 2026. Stato: **DONE**. Review Codex round 1
`CHANGES_REQUESTED` su `c031815` (R1 MAJOR, R2 e R3 MINOR,
`lintra-review-handoffs/T-MIG-P7-06.review-1.md`), round 2 APPROVED su
`bb407cd` (`lintra-review-handoffs/T-MIG-P7-06-CODEX-REVIEW.md`).
Integrazione autorizzata dall'autore per fast-forward di `integration`,
senza push. Windows/WebView2 al 200% e CI remota NOT_RUN, al checkpoint del
blocco P7; G-MIG-7 NOT_VERIFIED. Prerequisito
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

Test, harness e configurazione del comando di test. Nel prodotto cambia
una sola dichiarazione CSS (round 2, R1): `position: relative` su
`.grid-table td`. Nessun file `.ts`/`.tsx` o di `src-tauri/` cambia.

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
  e il focus da 3 a 7 sfondi. Un guardiano (`colourProblems`) legge
  `style.css` e le stringhe dei componenti e fallisce in due casi. Il
  primo: un colore di testo o di sfondo non compare in nessuna coppia
  verificata. Il secondo (round 2, R2): un testo e uno sfondo dichiarati
  insieme, nella stessa regola CSS o nella stessa stringa (per esempio una
  `className`), non formano una delle 26 coppie. Gli sfondi solo grafici
  sono elencati a parte. Il guardiano non vede le coppie che nascono solo
  per eredità, cioè il testo di un figlio sullo sfondo di un antenato:
  quelle sono elencate a mano nelle 26 coppie della tabella.
- `tests/native_capture.py`: `WORKAREA_SCENARIOS`, i flussi di Risultati
  di P6 a work area piena su un monitor nominato.

## Contrasto

[Matrice calcolata](T-MIG-P7-06-native/contrast-matrix.md), formula WCAG 2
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
  → il guardiano la segnala. Round 2: la regola del revisore
  `color: var(--muted); background: var(--accent)` (scuro 1,12:1, due token
  già verificati in altre coppie) e la stessa coppia in una `className` sono
  casi negativi fissi del test. Mutazione: il colore di `.skip-link`
  portato a `selected-ink` su `surface` fa fallire il guardiano.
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

Binario del round 1 `8b0a26f757e188b4e307f1d6651ed27adb32e5cd6572d3287666096b96dad875`.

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

## Scorrimento orizzontale di pagina: causa e correzione (review R1)

Al round 1 l'export a 640×480 (già in P6-08) e a 820×500 a 2× mostrava,
oltre a quella interna della griglia, una barra di scorrimento orizzontale
di pagina, senza causa nota.

**Misura nel runtime.** Ho usato un binario diagnostico: lo stesso sorgente
con [una sonda](T-MIG-P7-06-native/r1-overflow/probe.js) aggiunta in coda al
bundle compilato. La sonda non è nel prodotto né nei sorgenti. Ogni 400 ms
scrive in un riquadro fisso `scrollWidth` di pagina, i contenitori
scorrevoli e gli elementi oltre il bordo destro, e la cattura nativa la
fotografa. Prima della correzione, nell'export a 640×480 si leggeva
`vw=640 html.sw=1349 body.sw=640`. Gli elementi oltre il bordo erano sei
`span.sr-only` in `position: absolute`, a x = 1258–1349
([cattura](T-MIG-P7-06-native/r1-overflow/before-export-640x480.png)).

**Causa.** `PreviewText` aggiunge a un'anteprima incompleta lo span
nascosto « (anteprima incompleta)», con la classe `sr-only` di Tailwind
(`position: absolute`). Nelle celle della griglia nessun antenato è
posizionato, quindi il blocco contenitore dello span è la viewport. Lo span
sfugge così al ritaglio della cella e del contenitore scorrevole
`.grid-viewport`, e la sua posizione statica, alla fine del testo troncato,
allarga lo scorrimento della pagina. L'offscreen del round 1 non lo
riproduceva perché i testi di prova erano anteprime complete, senza lo span.
La barra si vedeva solo nell'export perché le barre overlay di WebKitGTK
compaiono quando la pagina scorre. Con la sonda lo stesso allargamento si
misura anche nei valori del dominio.

**Correzione.** `position: relative` su `.grid-table td`
(`src/style.css`, una dichiarazione). La cella, che ha già
`overflow: hidden`, diventa il blocco contenitore dello span e lo ritaglia.
Lo span resta nell'albero accessibile, e lo scorrimento della tabella nel
proprio contenitore non cambia (`grid-viewport sw=1014` prima e dopo). Un
test in `grid.test.mjs` fallisce se la regola perde `position: relative`
(mutazione verificata).

**Dopo la correzione**, con la stessa sonda:

| Stato | Viewport CSS | `html.scrollWidth` | Cattura |
|---|---|---|---|
| Export | 640×480 | 640 (era 1349) | [after-export-640x480](T-MIG-P7-06-native/r1-overflow/after-export-640x480.png) |
| Valori del dominio | 640×480 | 640 | [after-domain-values-640x480](T-MIG-P7-06-native/r1-overflow/after-domain-values-640x480.png) |
| Dettaglio | 640×480 | 640 | [after-detail-640x480](T-MIG-P7-06-native/r1-overflow/after-detail-640x480.png) |
| Export, scala 2 | 820×500 | 820 | [after-export-scale2-820x500](T-MIG-P7-06-native/r1-overflow/after-export-scale2-820x500.png) |
| Valori del dominio, scala 2 | 820×500 | 820 | [after-domain-values-scale2-820x500](T-MIG-P7-06-native/r1-overflow/after-domain-values-scale2-820x500.png) |

Gli elementi ancora elencati dalla sonda sono quelli ritagliati dentro
`.grid-viewport`: celle in `position: relative` e i loro span. Non
allargano la pagina. Binari diagnostici: prima `dc50b994…`, dopo
`526c77a7…`. Nessuno dei due è un artefatto consegnato.

**Binario finale senza sonda** (`cc21338e3b732d0c80afc6ca7d3541f0b6b4e72eea8595f831cbf35c42286d35`):

- I 37 scenari di Risultati della campagna (`LINTRA_CAPTURE_ONLY=results-`,
  640×480 e 1366×768, export inclusi) passano
  ([ricevuta](T-MIG-P7-06-native/r1-overflow/final/results-receipt.json)).
  Nell'export a 640×480 la barra di pagina non c'è più
  ([cattura](T-MIG-P7-06-native/r1-overflow/final/results-export-640x480.png)).
- A scala 2 (output headless temporaneo, poi rimosso) export e valori del
  dominio passano, senza barra di pagina
  ([ricevuta](T-MIG-P7-06-native/r1-overflow/final/scale2-receipt.json),
  [export](T-MIG-P7-06-native/r1-overflow/final/scale2-workarea-results-export.png),
  [dominio](T-MIG-P7-06-native/r1-overflow/final/scale2-workarea-results-domain-values.png)).
- Confronto pixel con le stesse catture di `c031815`: 13 su 37 sono
  identiche. Nelle altre cambiano poche strisce (barre overlay, cursore,
  la barra di pagina sparita), con due eccezioni. In
  `results-filter-cleared` la pagina, quando il focus arriva su «Azzera»,
  si ferma più in basso: il pulsante è visibile e a fuoco in entrambe. In
  `results-domain-values-1366x768` scompaiono le barre di scorrimento della
  pagina. Le celle e la tabella sono invariate. Le immagini restano in
  `~/.cache/lintra-p706-out/r1/`.

Le ricevute di work area e scala 2 del round 1 (sezione precedente,
binario `8b0a26f7…`) restano valide per tutto ciò che non dipende dalle
celle della griglia. Le viste con la griglia sono state ripetute qui.

## Test

| Comando | Esito |
|---|---|
| `npm run lint` | PASS (0) |
| `npm test` (con l'hook a11y) | PASS (0), 206 test (round 2: + R1 cella, + R2 coppie) |
| `npm run build` | PASS (0) |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS (0) |
| `cargo test … --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 2` | PASS (0), 98 passed, 4 ignored |
| `cargo clippy … --all-targets … -- -D warnings` | PASS (0) |
| `cargo build … --release …` | PASS (0), binario `cc21338e…` (round 1: `8b0a26f7…`) |
| `python3 tests/security_audit.py` / `native_smoke.py <bin>` | PASS (0) / PASS (0) |
| `native_capture.py <bin> <out>` (campagna completa) | PASS (0), 80 scenari + chiusura durante la run |
| `LINTRA_CAPTURE_ONLY=workarea- native_capture.py <bin> <out> eDP-1` / `HDMI-A-1` | PASS (0) / PASS (0) |
| `native_capture.py <bin> <out> LINTRA-P706` (scala 2) | PASS (0), 15 scenari |
| Round 2, `cc21338e…`: `LINTRA_CAPTURE_ONLY=results-` / scala 2 export e dominio | PASS (0), 37 scenari / PASS (0) |
| Round 2, binari diagnostici con sonda (prima / dopo la correzione) | `html.scrollWidth` 1349 → 640 a 640×480; 820 a scala 2 |
| Mutazioni (label, contrasto, coppia nuova; round 2: `position: relative` tolto, `.skip-link` su coppia non verificata) | i test falliscono come atteso |
| Windows 11 / WebView2 al 200%, CI remota | NOT_RUN (checkpoint del blocco P7) |

`npm ci` è bloccato da engine-strict (Node 26.13.1 contro il pin 26.13.0):
`node_modules` copiati da P7-05, stesso lockfile.

## Rischi residui

- Nessuna prova su Windows/WebView2 in questa task: il 200% di Windows c'è
  per Analisi (P5-08), non per le viste di P6.
- L'oracolo legge il markup statico. Lo stato dinamico (focus dopo un
  aggiornamento, annunci al momento giusto) resta coperto dalle catture
  native e dai test esistenti, non da questo controllo.
- Nella campagna di round 2 sono ripetute solo le viste di Risultati. Le
  altre non contengono la griglia e restano quelle del round 1.
- Nessuna prova con lettori di schermo reali (Orca/NVDA): il brief non la
  ratifica e non è stata eseguita.

Prossime tecnicamente disponibili: T-MIG-P7-07.

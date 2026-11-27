# T-MIG-P7-02 — XSS, content injection e CSP offline

Data 27 novembre 2026. Stato: **DONE**. Review Codex round 1 APPROVED su
`b1360c9` con un MINOR documentale (R1, misura del traffico vs esecuzione),
recepito in `3e6c3e3` (`lintra-review-handoffs/T-MIG-P7-02.review-1.md`).
Integrazione autorizzata dall'autore per fast-forward di `integration`,
senza push. Windows/WebView2 e CI remota NOT_RUN, al checkpoint del blocco
P7; G-MIG-7 NOT_VERIFIED. Prerequisito
T-MIG-P7-01 DONE (`integration` `f5472e2`). Branch `work/T-MIG-P7-02` da
`f5472e2`, worktree `/home/alberto/Desktop/LINTRA/lintra-p7-02`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-02.md`; MIGRATION_PLAN v1.1
riga P7-02 («No execution/no remote call; DOM text-only, policy production
inspected») e G-MIG-7; `docs/migration/ipc-v1/SECURITY.md` e
`audit_permissions.py` (audit dello spike P1, che chiede al prodotto «i
propri manifest effettivi e negativi»); prova nativa P1-04 dello spike
(`spikes/tauri-runtime`: sonda CSP, collector loopback); `tauri.conf.json`,
`capabilities/desktop.json`, `build.rs`, `security.rs`, `main.rs`
(navigazione e guard delle richieste). Il `TASK_PROMPTS/T-MIG-P7-02.md`
originale non è nel kit.

## Preflight

- Difese già presenti: CSP deny-by-default, navigazione limitata
  all'origine locale (`on_navigation`), guard delle richieste WebView2 su
  Windows, un solo comando IPC. Nessun `innerHTML`/`dangerouslySetInnerHTML`
  nei sorgenti; test puntuali di testo ostile nel pannello di dettaglio
  (P6-03).
- Mancavano: l'audit della policy **di produzione** (quello esistente
  riguarda lo spike), un audit sistematico del renderer, una prova nativa
  del prodotto con dati ostili e zero traffico.
- Non si aggiunge una sonda di test al bundle di release (lo spike usava un
  flag `--security-test`): le prove restano esterne all'app.

## Cosa cambia (solo test e strumenti)

**`tests/security_audit.py`** (25 controlli, ricevuta
[`T-MIG-P7-02-native/policy-audit.json`](T-MIG-P7-02-native/policy-audit.json)):
legge ciò che la build ha prodotto.
- ACL: capability generata = dichiarata (locale, finestra `main`, sola
  `allow-lintra-ipc`); il manifest dell'app espone solo `lintra_ipc`, senza
  permission di default né set; `build.rs` dichiara solo `lintra_ipc`.
- Configurazione: CSP direttiva per direttiva (`default-src 'none'`,
  `script-src`/`style-src`/`font-src`/`img-src 'self'`, `connect-src ipc:
  http://ipc.localhost`, `object-src`/`base-uri`/`frame-src`/`form-action
  'none'`), nessun `unsafe-*`, wildcard, `data:`, `blob:` o host remoto;
  nessuno switch di modifica CSP o asset protocol; una finestra, devtools
  off; nessun `withGlobalTauri`, plugin o feature opzionale di Tauri.
- Runtime: tauri 2.12.5, tauri-runtime-wry 2.12.3, wry 0.57.2,
  webview2-com 0.39.1, webkit2gtk 2.0.2, identici allo spike la cui
  applicazione della CSP è stata qualificata nativamente in P1-04; la CSP del
  prodotto differisce da quella dello spike solo per `img-src 'self'` (loghi
  locali; immagini remote comunque bloccate).
- `dist`: un solo script modulo e un foglio di stile dall'origine dell'app,
  nessuno script o stile inline, nessun `modulepreload`, nessun URL
  assoluto nel documento. URL nel bundle: solo namespace XML/SVG, link di
  errore di React e testi di licenza mostrati in Informazioni (apache.org,
  scripts.sil.org): stringhe mai caricate. Nessun `eval`, `new Function`,
  `document.write`, XHR, WebSocket, EventSource, beacon, `window.open`,
  worker. Le sole occorrenze di sink sono interne alle librerie e non
  raggiungibili dai dati: `fetch` del polyfill `modulepreload` di Vite
  (attivo solo con link `modulepreload`, assenti; `connect-src` lo
  bloccherebbe comunque), `innerHTML` di react-dom (solo per
  `dangerouslySetInnerHTML`, assente nei sorgenti, e lo shim dello script),
  `postMessage` dello scheduler di React (`MessageChannel` interno).

**`tests/injection.test.mjs`** (6 test Node):
- audit dei sorgenti del renderer: nessun sink HTML (`innerHTML`,
  `dangerouslySetInnerHTML`, `insertAdjacentHTML`, `DOMParser`, `srcdoc`…),
  di valutazione (`eval`, `Function`, timer con stringa, `import()`), di rete
  (`fetch`, XHR, WebSocket, EventSource, beacon, `window.open`, `location`);
  attributi `href`/`src`/`style`/`action` solo costanti (skip link, due
  loghi);
- dieci payload ostili (img/onerror, script, svg/onload, `javascript:`,
  iframe/object, `@import`/link, attributo spezzato, template, entità)
  renderizzati in ogni componente che mostra testo da Rust: righe della
  griglia (codice, campo, messaggio, atteso, letto, tracciato), pannello di
  dettaglio (ogni componente, tracciato, guida), contesto di qualsiasi
  tracciato, valori del dominio, grafici (etichette SVG e alternative
  testuali), provenienza del report in Informazioni. Sui tag reali del
  markup: nessun elemento attivo o di caricamento, immagini solo i loghi,
  nessun handler `on*`, nessun attributo URL verso schemi o host; il payload
  compare come testo escapato.

**Banco nativo** (`tests/native_capture.py`): bundle ostile (nome del
tracciato e dei campi con `<img … onerror>` e `<script src>` verso
`127.0.0.1:49183`, valore ammesso `"<a>"`), input `<i><b>`, collector TCP
loopback su quella porta. Scenari `injection-results`, `injection-detail`,
`injection-domain-values` (1366×768): testo ostile mostrato letteralmente
in griglia, messaggio, nome campo, guida e dominio; **0 connessioni** al
collector ([receipt](T-MIG-P7-02-native/receipt.json)).

## Prova dello strato CSP sul binario di produzione (mutazione, non committata)

Con React che fa l'escape, nessun markup attivo nasce dai dati, quindi la CSP
non viene mai esercitata. Per provarla sul binario del prodotto: cella
«Campo» della griglia resa con `dangerouslySetInnerHTML`, build completa,
stessi scenari. La cattura mostra il markup diventato reale (la cella mostra
solo «F1»: `<img>` e `<script>` sono elementi del DOM), e il collector
registra **0 connessioni**. Questa misura riguarda il traffico, non
l'esecuzione: l'`onerror` tenta una navigazione (`location=…`) che anche il
guard `on_navigation(local_asset_origin)` di `src-tauri/src/main.rs`
rifiuterebbe, quindi zero connessioni non distingue «handler bloccato dalla
CSP» da «handler eseguito, navigazione rifiutata». Il blocco degli handler
inline resta sostenuto dalla policy ispezionata (`img-src 'self'`,
`script-src 'self'` senza `unsafe-inline`; uno `<script>` inserito con
innerHTML non viene eseguito per specifica) e dalle evidenze dello spike; una
misura diretta richiede una sonda di esecuzione indipendente da rete e
navigazione, da valutare al checkpoint P7 (review Codex R1). Gli stessi test
Node falliscono
su quella mutazione (audit dei sorgenti e griglia). Evidenze in
`lintra-review-handoffs/T-MIG-P7-02-evidence/` (binario mutato
`f52a3ae2…`); sorgente ripristinato e ricompilato prima della campagna
finale.

## Cosa NON cambia

Codice di produzione Rust e TypeScript, CSP, capability, configurazione,
contratto IPC, core, CLI, golden, dipendenze, workflow.

## Acceptance

| Requisito | Prova |
| --- | --- |
| Nessuna esecuzione | testo ostile mai markup (6 test Node, catture native); con markup iniettato apposta il blocco degli handler è sostenuto da policy ispezionata e spike, non misurato direttamente (R1) |
| Nessuna chiamata remota | collector loopback 0 connessioni su dati ostili e sotto mutazione (misura del traffico, non dell'esecuzione); CSP senza origini remote; bundle senza canali di rete raggiungibili |
| DOM solo testo | audit dei sorgenti (nessun sink HTML, attributi URL/stile costanti) e rendering dei componenti con dati Rust |
| Policy di produzione ispezionata | `security_audit.py`: ACL e manifest generati, CSP, finestre, devtools, plugin, runtime, `dist` |

## Test

| Verifica | Esito |
| --- | --- |
| `python3 tests/security_audit.py` (dopo `npm run build` e `cargo build`) | PASS (0): 25 controlli |
| `npm run lint` / `npm test` / `npm run build` | PASS / 196 PASS (6 nuovi) / PASS |
| `cargo fmt -- --check` / `cargo test …` / `cargo clippy … -D warnings` / `cargo build …` (desktop, target Linux) | PASS / 92 passed, 1 ignored / PASS / PASS (Rust invariato) |
| `native_smoke.py` (sessione reale) | PASS (0), binario `67d6569218e9d9a7a42d0baf18fd7c5649163b5969340faaa7bc243c9fa4037e` |
| `LINTRA_CAPTURE_ONLY=injection- python3 tests/native_capture.py <bin> <out>` | PASS (0): 3 scenari + baseline, collector 0 connessioni, stesso binario |
| Mutazione `dangerouslySetInnerHTML` (Node e nativo) | Node: 2 FAIL (sorgenti, griglia); nativo: markup reale, collector 0 |
| Windows/WebView2, CI remota | NOT_RUN: al checkpoint del blocco P7 (scenari Windows di iniezione da aggiungere al banco in quell'occasione) |

## Rischi residui

- La prova nativa è su WebKitGTK (Linux); su WebView2 la stessa CSP e il
  guard delle richieste sono qualificati dallo spike P1-04 e dal checkpoint
  P6, ma la campagna di iniezione Windows resta al checkpoint P7.
- Il collector misura connessioni verso un indirizzo loopback noto; un
  caricamento verso un altro host non sarebbe contato. È coperto dalla CSP
  (nessuna origine remota) e dall'audit del bundle, non dal collector.
- Zero connessioni al collector non prova da solo che l'`onerror` iniettato
  sotto mutazione non sia stato eseguito: il guard di navigazione ne
  rifiuterebbe comunque la destinazione. Il blocco degli handler poggia su
  policy ispezionata e spike; sonda di esecuzione diretta al checkpoint P7.
- L'audit del bundle fissa le occorrenze di sink interne alle librerie
  nelle versioni bloccate: un aggiornamento di React o Vite richiederà di
  rivederle (il controllo fallisce in modo esplicito).
- Il form di analisi (catalogo, tracciati, parametri) e il monitor del run
  non sono nel set di rendering ostile: mostrano identificatori e nomi del
  bundle con gli stessi componenti di testo, ma questa task non lo prova
  con payload dedicati.

Prossime tecnicamente disponibili: T-MIG-P7-03 (con
P7-01 e P7-02) e T-MIG-P7-06; restano disponibili T-MIG-P7-04 e T-MIG-P7-05.

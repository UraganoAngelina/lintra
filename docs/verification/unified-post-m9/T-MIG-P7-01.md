# T-MIG-P7-01 — Negative tests IPC e payload fuzz

> **Nota (T-UR-098 e T-UR-165, 27 dicembre 2026).** Le 32 operazioni sono quelle di allora. Oggi la
> campagna ha un seme per ognuna delle operazioni del client e del dispatcher, confrontate per nome.

Data 27 novembre 2026. Stato: **DONE**. Review Codex round 1 APPROVED su
`86e77bf` con un MINOR (R1, oracolo delle risposte), round 2 APPROVED su
`6a614e5` con R1 risolto (`lintra-review-handoffs/T-MIG-P7-01-CODEX-REVIEW.md`).
Integrazione autorizzata dall'autore per fast-forward di `integration`,
senza push. MSVC e CI remota dei nuovi test NOT_RUN, al checkpoint del blocco
P7; G-MIG-7 NOT_VERIFIED. Prerequisito
T-MIG-P6-09 DONE; G-MIG-6 PASS (prerequisito di ingresso della fase P7),
`integration` `b6aa4b8`. Branch `work/T-MIG-P7-01` da `b6aa4b8`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p7-01`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-01.md`; MIGRATION_PLAN v1.1
riga P7-01 («Server rejects typed and no panic; negative test evidence») e
G-MIG-7; IPC v1 (`schemaVersion = 1`, 1 MiB, profondità 32, codici ed
categorie chiusi); `ipc.rs`, `state.rs` (`AppState::handle`), decoder di
configurazione, job, risultati, dettaglio ed export; `ipc.ts` (forme dei 32
payload). Il `TASK_PROMPTS/T-MIG-P7-01.md` originale non è nel kit.

## Preflight

- Nessuna implementazione precedente di P7-01. Esistevano test negativi
  puntuali per ogni modulo (DTO esatti, limiti di byte e profondità,
  duplicati, versioni, 8 vettori condivisi con Node), ma nessuna campagna
  che passasse dal punto d'ingresso reale con input generati su tutte le
  operazioni e verificasse l'assenza di panic.

## Cosa cambia

Solo test: `src-tauri/src/state/fuzz.rs` (dichiarato in `state.rs` come
modulo `cfg(test)`). Due test sul vero dispatcher, `AppState::handle`, quello
che il comando Tauri `lintra_ipc` chiama:

**Payload fuzz delle 32 operazioni IPC v1.** Per ogni operazione una sessione
reale (bundle SYNTHETIC incorporato) va da `app_info` a catalogo,
configurazione, piano, input, preparazione, run, query, pagina, selezione,
fonti del dominio, lettura del dominio, `report_about` ed export; il payload
valido dell'operazione porta quindi handle vivi e arriva agli handler, non
solo ai decoder. Poi lo stesso payload riceve:
- `schemaVersion` assente, `null`, 0, 2, `"1"`, 1.0, -1;
- un campo sconosciuto e `__proto__`;
- ogni campo rimosso;
- ogni campo sostituito con 24 valori ostili (tutti i tipi JSON, 2^53,
  `u64::MAX`, stringhe numeriche non canoniche, NUL, override bidi, 70 e
  2 000 caratteri, profondità 31, un handle casuale ben formato);
- gli stessi valori un livello sotto nei DTO annidati (`run`, `value`,
  `filters`), più un campo sconosciuto annidato;
- 120 combinazioni casuali di più campi.

**Fuzz dell'envelope e dei byte.** 2 000 sequenze casuali (UTF-8 non valido
compreso), ogni prefisso di un frame valido, 3 000 frame con byte cambiati,
inseriti o tolti, ogni campo dell'envelope rimosso o sostituito, operazioni
malformate o sconosciute, profondità 40, 1 MiB + 1 byte, corpo JSON invece di
byte grezzi, finestra o origine non autorizzate.

Per ogni chiamata: nessun panic (`catch_unwind`, il test fallisce con
l'input); risposta di al più 1 MiB, JSON, `schemaVersion = 1`, `result`
oppure `error` con codice e categoria del set chiuso di IPC v1; l'id della
richiesta viene rimandato solo se l'envelope è stato decodificato (allora è
un id valido presente nella richiesta). Le mutazioni strutturali (campo
mancante o sconosciuto, tipo JSON diverso da quello del seme, versione)
devono essere errori di **protocollo**, cioè rifiutate prima di toccare lo
stato. A fine campagna il dispatcher risponde ancora (lock mai avvelenato).
Generatore xorshift a seme fisso: input riproducibili.

Esito: **11 604 chiamate** (6 281 payload, di cui 1 087 con rifiuto di
protocollo obbligatorio; 5 323 envelope/byte), nessun panic, nessuna
risposta fuori contratto. **Nessun difetto del prodotto** trovato; nessuna
modifica al codice di produzione.

## Rework dopo la review Codex round 1 (R1, MINOR)

La review di `86e77bf` (APPROVED) ha rilevato che l'oracolo delle risposte
non controllava `error.schemaVersion` né l'assenza di chiavi in più
nell'envelope: una regressione del producer su questi punti non avrebbe fatto
fallire le campagne. Scelta dell'autore: rafforzare l'oracolo.

- `typed` richiede ora le chiavi esatte di CONTRACT.md: risultato
  `schemaVersion`, `request_id`, `kind`, `payload`; errore `schemaVersion`,
  `request_id`, `kind`, `error`; DTO d'errore `schemaVersion` (= 1),
  `category`, `code`.
- Nuovo test `the_reply_oracle_refuses_frames_outside_the_contract`: i tre
  frame indicati da Codex (versione interna 2, versione sostituita da una
  chiave in più, chiave sconosciuta nell'envelope) e altri quattro (chiave in
  più in un risultato, categoria sbagliata, codice sconosciuto, versione
  esterna 2) sono rifiutati dall'oracolo.
- Le risposte reali delle due campagne (11 604 chiamate) soddisfano
  l'oracolo rafforzato.

Mutazioni rieseguite con log (`lintra-review-handoffs/T-MIG-P7-01-evidence/`):
`unwrap` sul `limit` di `results_page` (2 FAIL), campi sconosciuti accettati
da `app_info`/`client_ready` (1 FAIL), **producer degli errori con
`schemaVersion` interno 2** (2 FAIL: prova R1 da capo a fondo); codice reale
3/3.

## Cosa NON cambia

Codice di produzione Rust e TypeScript, contratto IPC v1, core, CLI, golden,
dipendenze, workflow, renderer.

## Acceptance

| Requisito | Prova |
| --- | --- |
| Il server rifiuta con errori tipizzati | ogni risposta del fuzz nel set chiuso di codici/categorie; mutazioni strutturali sempre errori di protocollo con stato intatto |
| Nessun panic | `catch_unwind` su 11 604 chiamate; mutazione «`unwrap` sul limit di pagina» → FAIL «panic on input» |
| Evidenza dei test negativi | i due test, i conteggi stampati (`IPC_PAYLOAD_FUZZ`, `IPC_ENVELOPE_FUZZ`) e le mutazioni sotto |

## Test

| Verifica | Esito |
| --- | --- |
| `cargo fmt -- --check` (desktop) | PASS (0) |
| `cargo test --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 2` | PASS (0): 92 passed, 1 ignored (3 nuovi, dopo il rework R1) |
| `cargo clippy … --all-targets … -- -D warnings` / `cargo build …` | PASS / PASS |
| Mutazioni (solo `state::fuzz`, con log) | `unwrap()` sul `limit` di `results_page`: 2 FAIL (panic intercettato); campi sconosciuti accettati da `app_info`/`client_ready`: 1 FAIL; `schemaVersion` 2 nel DTO d'errore del producer: 2 FAIL; codice reale 3/3 |
| `npm run lint` / `npm test` | PASS / 190 PASS (frontend invariato) |
| `native_smoke.py` (sessione reale) | PASS (0), binario `9c3992a352560e76a1660806ddeb3d9c8f408c9ee0869e7863db991baead5750` (invariato dopo il rework: solo test) |
| Catture native | NOT_RUN: nessun cambiamento visibile |
| MSVC, CI remota | NOT_RUN in questa task: i test sono indipendenti dalla piattaforma (sul ramo Windows il flag del guard WebView2 è impostato come nei test esistenti); entrano nella CI al checkpoint del blocco P7 |

## Rischi residui

- Il fuzz è generativo e a seme fisso, non guidato da copertura (nessuna
  dipendenza di fuzzing aggiunta): copre forme e valori ostili noti, non
  ogni sequenza possibile.
- Le operazioni che richiedono uno stato non prodotto dalla sessione (budget
  in attesa di conferma, export realmente avviato dal dialogo nativo) sono
  provate con handle ben formati ma sconosciuti; i loro percorsi nominali
  restano coperti dai test di P5-05 e P6-08.
- Run Full e catalogo esterno non sono nella sessione di fuzz (il bundle è
  quello incorporato); i decoder sono gli stessi per le due modalità.

Prossime tecnicamente disponibili: T-MIG-P7-02,
T-MIG-P7-04, T-MIG-P7-05.

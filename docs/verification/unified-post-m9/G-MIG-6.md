# G-MIG-6 — Checkpoint del blocco P6 (risultati, domini, export)

Data 27 novembre 2026. **PASS** sul codice
**`3b21ccef9944d45bb56c107e1713472ba1db5176`** (`integration`,
T-MIG-P6-01..P6-10 DONE), evidenze e strumenti di prova nel commit
**`002cba6f447dd18718daf68296f69a199fba2740`** (nessun file di prodotto
cambiato). Review Codex round 1 APPROVED senza rilievi
(`lintra-review-handoffs/G-MIG-6-CODEX-REVIEW.md`; log delle due CI in
`G-MIG-6-evidence/`). Integrazione autorizzata dall'autore per fast-forward.
Le CI remote sotto si riferiscono a `3b21cce`, non al commit delle evidenze. Il gate qualifica i risultati della GUI React/Tauri; non è qualifica
di release, installer o Windows 11 (G-MIG-8, G-REL).

Riferimento: `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` §10, G-MIG-6
(QG-4/QG-6/QG-7): filtri, dettaglio, domini, export completi
**LocalOnly+Full**, goldens e comparazione per SHA. Decisioni dell'autore del
27 novembre: CI remota e Windows una sola volta per il blocco, dopo P6-10;
push autorizzato e procedura come per G-MIG-5 (VM Windows e CI remota).

Questo branch (`work/G-MIG-6`) aggiunge solo strumenti di prova e
documentazione: nessun file di prodotto cambia rispetto a `3b21cce`.

## Run remote sullo SHA

| Run | Workflow / ref | Esito |
| --- | --- | --- |
| 45981634381 | CI, `workflow_dispatch` su `integration` (`3b21cce`) | success: Verify Linux e Windows MSVC, reopen snapshot nelle due direzioni, pixel UI e tema, **confronto byte JSONL Linux/Windows**; `Qualify UI archives` skipped (solo con `ui_packaging`) |
| 45981639165 | Desktop adapter, `workflow_dispatch` su `integration` (`3b21cce`) | success: build e smoke Linux X11; build Windows (lint, test e build frontend, fmt/test/Clippy/build MSVC, `native_smoke.py`) |

Push di `integration` (da `3a91a11` a `3b21cce`) autorizzato dall'autore il
27 novembre.

## Windows 11 VM (`Windows11-Lintra-Test`)

Sorgenti: `git archive 3b21cce` (zip SHA-256 `f84e8f30…cb97`); `dist` del
frontend compilato su Linux dagli stessi sorgenti (`apps/lintra-desktop/src`
identico a `3b21cce`; in VM node 26.13.1 non soddisfa il pin di `npm ci`);
hash dei pacchetti verificati dopo il trasferimento. Toolchain 1.99.1 MSVC.

| Verifica (comandi di `desktop.yml`, target `x86_64-pc-windows-msvc`) | Esito |
| --- | --- |
| `cargo fmt -- --check` | PASS (0) |
| `cargo test --locked --release … --features tauri/custom-protocol -j 2` | PASS (0): 88 passed, compresi `golden_parity` (15 golden con contenuto XLSX, dettaglio Full cross-trace) |
| `cargo clippy … --all-targets … -- -D warnings` | PASS (0) |
| `cargo build …` | PASS (0), `lintra-desktop.exe` SHA-256 `37ae9c3d71a5534a68eee3e84789e2fbb879bd187793cbae38b013ef1c2d5da5` |
| `windows_capture.ps1 <exe> <out> -Flows <fixtures> -Only results-` (sessione console 1, `lintra-agent` non elevato, task pianificato interattivo) | **PASS 10/10** (9 scenari P6 + baseline), exit 0: [receipt](G-MIG-6-windows/receipt.json) |

Scenari Windows (area di lavoro 1264×713 CSS, tema chiaro): griglia di
100 000 diagnostiche, filtro riga, guida al campo, valori del dominio
dichiarato, dataset di riferimento verificato (SHA-256 e chiavi), export
JSONL, risultati Full, dettaglio Full con contesto, export Full XLSX.
Fixture: `tests/windows_fixtures.py` (stessi byte e bundle del banco Linux).

File salvati dall'app su Windows, confrontati con la CLI (`lintra` dallo
stesso albero, `8bfe2641…d728`):
- `r.jsonl` 2672 byte, SHA-256 `00b012d5c46436f4f0baa5f800f22e2f808d2b7898d331d56f104533a2e41d1d`
  = output `lintra validate` su `fields.txt` (e = export Linux di P6-08);
- `rf.xlsx` 7842 byte: `python3 tests/full_xlsx_oracle.py <cli> G-MIG-6-windows/rf.xlsx`
  **PASS**, celle di Errori e Riepilogo = `lintra validate-flow` (3
  diagnostiche, 68 righe di riepilogo; esclusi orario, durata e `bundle_*`).

Il task pianificato è stato rimosso. VM: snapshot di pre-test
`LINTRA-G-MIG-6-PRETEST-20261127` creato prima della prova.

## Condizioni

| Condizione | Evidenza |
| --- | --- |
| Filtri esatti, LocalOnly+Full | `golden_parity` (ogni codice, linea, tracciato e campo dei 15 golden) su Linux e MSVC; test P6-02; nativo Linux e Windows (filtro riga) |
| Dettaglio | golden e dettaglio Full cross-trace (guida e posizione del campo del tracciato giusto, contesto S/T) su Linux e MSVC; catture Linux e Windows |
| Domini statici e reference/verifiche | test P6-05/06 su Linux e MSVC; catture Linux e Windows del dominio e del dataset verificato; evidenza degradata mai «valida» (P6-06) |
| Export canonico | JSONL/CSV/XLSX = writer canonico e golden (XLSX cella per cella) su Linux e MSVC; file nativi Linux e Windows = CLI |
| Full cross-trace | 3 golden SIOC Full; dettaglio con contesto di due tracciati; catture Full Linux e Windows |
| QG-4 golden byte-identici e ordine | 15 golden byte per byte dal percorso desktop (Linux e MSVC); `Compare Linux and Windows JSONL bytes` success; JSONL esportato uguale su Linux, Windows e CLI |
| QG-6 memoria streaming | paging bounded e `one_million_diagnostics_stay_in_rust_and_pages_stay_bounded` su Linux e MSVC; CI Verify (memoria e SQLite sintetici) success |
| QG-7 parità visiva semantica per OS | catture P6 Linux (dossier P6-01..P6-10) e Windows (questo record): stessi contenuti, nessuna pixel-identità richiesta |

## Strumenti aggiunti (solo test)

- `tests/windows_capture.ps1`: 9 scenari P6; `-Only <prefisso>` (scenari
  scelti più le baseline di stessa dimensione e tema, senza la chiusura
  durante il run); opzione `bundle` per un bundle di fixture diverso dal
  Full (`reference`); copia dei file esportati accanto alle catture, con
  dimensione e SHA-256 nel receipt.
- `tests/windows_fixtures.py`: genera le fixture con i builder del banco
  Linux (`--no-big` salta il file da 245 MB degli scenari P5).
- `tests/full_xlsx_oracle.py`: accetta anche un `.xlsx` (il workbook
  salvato su Windows), oltre al receipt Linux.

## Incidente durante il checkpoint

Il primo avvio dei gate MSVC è stato interrotto: il disco dell'host era
pieno (0 byte liberi), il disco virtuale non poteva crescere e la VM si è
spenta. Con l'autorizzazione dell'autore sono state cancellate solo le
cartelle `target/` di 23 worktree di task già integrate (artefatti
ricompilabili; nessun sorgente, commit o evidenza). Windows: evento 41
(spegnimento imprevisto), `chkdsk C: /scan` senza errori, volume integro
(evento 98). I gate sono stati rieseguiti da capo dopo il riavvio; contano
solo i risultati di quel secondo giro.

## Fuori dal gate

Installer NSIS, aggiornamento e WebView2 offline (G-MIG-8), scala 200% (già
qualificata in P5-08 per la shell), campagna nativa completa (nessuno stato
già catturato cambia), `npm ci` con i pin esatti, release (G-REL).

Prossima tecnicamente disponibile: T-MIG-P7-01 (prerequisito di ingresso
della fase P7, G-MIG-6 APPROVED, soddisfatto).

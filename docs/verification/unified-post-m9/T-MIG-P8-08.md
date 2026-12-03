# T-MIG-P8-08 — Gate CI/release/artifact e policy CLI intatta

Data 3 dicembre 2026. Stato: **DONE** (3 dicembre): review Codex round 1
**APPROVED** su `1d4ad8a` senza rilievi (`lintra-review-handoffs/T-MIG-P8-08-CODEX-REVIEW.md`):
G-MIG-8 verificato nel perimetro e con le decisioni e i limiti dichiarati;
nessuna nuova qualifica Windows 11 su `2edfe80`, BACKUP-B non applicabile e non
PASS, compatibilità di calamine 0.39.0 provata sul solo workbook normativo.
Integrazione per fast-forward di `integration` a `1d4ad8a`, senza push.
Prerequisiti
T-MIG-P8-01…P8-07 DONE (integrati in `c2e52ef`). Branch `work/T-MIG-P8-08` da
`integration` `c2e52ef`, worktree `/home/alberto/Desktop/LINTRA/lintra-p8-08`.
Commit funzionale `2edfe80` (calamine e zip); gate, dossier ed evidenze nel
commit successivo.

Esito del gate: [G-MIG-8](G-MIG-8.md), **PASS proposto** sul codice
`2edfe80` con i limiti dichiarati.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-08.md` («G-MIG-8 solo con URL CI
verificabili e prove run artifact, o DONE_UNVERIFIED»; G-MIG-8 non è la
release interna); `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` §8 MIG-P8;
`MASTER_PLAN_UNIFICATO.md` D07 (BACKUP-B) e righe P8; dossier P8-01…P8-07 e il
modello dei gate precedenti (`G-MIG-6.md`, T-MIG-P7-08). Il
`TASK_PROMPTS/T-MIG-P8-08.md` originale non è nel kit.

## Decisioni dell'autore (3 dicembre)

1. Push di `integration` (`51d56d9` → `c2e52ef`, fast-forward) e dispatch di
   `ci.yml` e `desktop.yml` con `installer=true`.
2. **Backup pre-upgrade:** non applicabile; alla prima distribuzione di Lintra
   non ci sarà backup.
3. RUSTSEC-2026-0628 su calamine 0.38.0: **aggiornare a 0.39.0** (non
   un'eccezione).
4. Push del solo `work/T-MIG-P8-08` e dispatch sul branch per la CI dello SHA
   corretto.
5. Nessuna nuova prova nella VM Windows 11 dopo l'aggiornamento: dichiarato
   come limite.

## Cosa è cambiato

La Desktop 47114142288 su `c2e52ef` è fallita solo nel gate degli advisory:
RUSTSEC-2026-0628, pubblicato il 3 dicembre alle 10:45 UTC, dopo la run P8-06.
Con file xls/xlsb/ods costruiti ad arte calamine va in panic o fa allocazioni
illimitate. Lintra chiama solo `Xlsx::new` (`src/schema/importer.rs`), ma
l'autore ha scelto l'aggiornamento.

- `Cargo.toml`: calamine `=0.38.0` → `=0.39.0`. calamine 0.39.0 richiede
  `zip` ^9.1, quindi `zip` passa da `=9.0.5` a `=9.1.3` nel core
  (dev-dependency), in xtask e nella desktop: è la versione più bassa che lo
  soddisfa, senza advisory noti su osv.dev. Lock aggiornati nei tre progetti:
  calamine 0.39.0, zip 9.1.3, typed-path 0.13.0, nuova `cfb` 0.16.0 con
  `fnv` (e `uuid` e le sue dipendenze nel lock di xtask). SBOM rigenerato.
- `src/report/xlsx.rs`: `XlsxReportError::Backend` contiene ora
  `Box<XlsxError>`. Con zip 9.1 l'`XlsxError` di rust_xlsxwriter è più grande e
  ogni `Result` di report/export superava `clippy::result_large_err`
  (`ExportFailure` ≥ 144 byte). Messaggio, `source()` e `From<XlsxError>` non
  cambiano; nessun altro codice confronta la variante.
- `tests/xlsx_writer.rs`: il test della stringa troppo lunga confronta il
  contenuto del `Box`.
- `docs/verification/unified-post-m9/G-MIG-8.md`, questo dossier ed evidenze.

## Cosa NON è cambiato

Logica del core e del CLI, golden, schemi, bundle, IPC, frontend React,
configurazione NSIS e WebView2, script dell'installer, workflow, xtask
(solo lock e pin di zip), `release.py`.

## Verifiche locali (CachyOS, albero di `2edfe80`)

Comandi di `ci.yml` e `desktop.yml` (Linux), con `CARGO_BUILD_JOBS=4`.
[Riepilogo](T-MIG-P8-08-evidence/local-ci-summary.txt).

| Comando | Esito |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| Clippy workspace default e `--all-features`, `-D warnings` | PASS (il primo tentativo falliva su `result_large_err`, da cui il `Box`) |
| `cargo test --workspace` default e `--all-features` | PASS, 1116 passati, 9 ignorati ciascuno |
| `cargo test -p lintra --no-default-features` | PASS, 1071 passati, 8 ignorati |
| `scripts/check_workspace.py` | PASS |
| `original_sioc_workbook_is_imported_through_the_production_adapter` con `LINTRA_SIOC_XLSX` sul workbook normativo | PASS |
| xtask fmt, Clippy, `test -- --include-ignored` con `LINTRA_TEST_BIN` | PASS, 22 |
| test degli script | PASS, 50 |
| desktop: `npm run build`, fmt, test, Clippy, build release Linux, `native_smoke.py` | PASS, 99 test; eseguibile `e280c8a2…` |
| `supply_chain.py sbom`, `check`, `advisories` | PASS (480 versioni, 4 advisory con eccezione valida) |

Confronti prima/dopo, con il CLI release costruito dallo stesso albero
con calamine 0.38.0 e con 0.39.0
([dati](T-MIG-P8-08-evidence/calamine-zip-comparison.json)):

- `lintra schema import` sul workbook normativo SIOC (`6be8ae60…`): draft,
  stdout e stderr **identici byte per byte** (draft `36e34696…`, lo stesso di
  P8-02).
- `lintra validate … --xlsx` su un input sintetico con 2 record non validi:
  `errors.jsonl` identico nelle quattro esecuzioni. Il report XLSX cambia
  anche fra due esecuzioni dello stesso binario (orario d'inizio, durata).
  Sostituite le date, tutte le voci sono identiche tranne `sheet1.xml`, che
  differisce per la cella numerica che cambia a ogni esecuzione, esattamente
  come fra due esecuzioni della versione vecchia. Ordine delle voci,
  compressione e date interne dello zip uguali.

Intoppo: il primo giro locale è fallito con `ld … Bus error` per disco pieno.
Liberati circa 16 GB cancellando le cartelle `target/` di build delle task
P8-01 e P8-02, già integrate (solo cache, `CACHEDIR.TAG`), poi rifatto tutto.

## CI remota

| Run | SHA | Esito |
|---|---|---|
| CI 47114136507 | `c2e52ef` | success |
| Desktop 47114142288 (`installer=true`) | `c2e52ef` | failure solo nel gate advisory (RUSTSEC-2026-0628) |
| CI 47133309429 | `2edfe80` | success in tutti i job |
| Desktop 47133317441 (`installer=true`) | `2edfe80` | success: Linux, Windows, installer NSIS |

Dettaglio e righe di gate in [G-MIG-8](G-MIG-8.md) e
[T-MIG-P8-08-evidence/ci/](T-MIG-P8-08-evidence/ci/). Ricevuta degli installer
della Desktop 47133317441: rc.3 `7bcead8b…` (eseguibile installato
`45c97a4a…`), rc.4 `25bb4795…`; scaricati in locale, SHA-256 coincidenti. La ricevuta
nell'artefatto ha fine riga CRLF (sha256 `b1ae32a156171832…`); qui è normalizzata a LF
come fa Git.

## Rischi residui

- Le prove Windows 11 (P8-04, P8-07) restano sull'eseguibile precedente
  (decisione dell'autore).
- calamine 0.39.0 avverte che può rifiutare file accettati prima; sul
  workbook normativo l'uscita è identica, altri workbook non sono stati
  provati.
- BACKUP-B non verificato: non applicabile a questo gate per decisione
  dell'autore; resta da riprendere in U-OPS-06/08 e G-REL.
- Panic Tauri senza WebView2 (P8-07).
- Artefatti Actions a 7 giorni (10 dicembre); G-REL aperto.

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P9-01 (dipende
da T-MIG-P8-08).

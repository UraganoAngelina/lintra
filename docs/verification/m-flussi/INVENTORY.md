# M-FLUSSI, F0: inventario preliminare

Milestone «flussi cablati + import GUI» (requisiti R1–R5, T1–T5 del documento
dell'autore del 15 dicembre 2026). Inventario fatto prima di toccare codice,
su `integration` `63af84d`, branch `work/M-FLUSSI`.

Decisioni dell'autore, 15 dicembre 2026:
- **Workflow attuale.** Inventario, report ed evidenze stanno in
  `docs/verification/m-flussi/`, non in `.ai_bridge/` (protocollo dismesso il
  18 novembre). La review è di Codex, come per le task U-*. «LANE-3» qui
  vuol dire: le modifiche al parser degli schemi o all'importer xlsx
  richiedono l'approvazione dell'autore.
- **SIOC e CAD incorporati nel binario.** La cartella esterna vince su quelli
  incorporati (R1.3).
- **`<COMMIT_VERIFICATO_WIN11>` = `843e7f7`,** registrato come ASSUNTO
  (installer 0.2.0 `1cb9f407`). L'autore dichiara che è stato provato sui
  Windows 11 dei colleghi.
- **G-REL della 0.2.0 rimandato:** nessuna distribuzione.

## F0.1 Flussi formalizzati

| Flusso | Dove | Versione | Tracciati, in ordine (lunghezza record in byte) | Parametri | Dati di riferimento |
| --- | --- | --- | --- | --- | --- |
| SYNTHETIC | **incorporato**, `bundles/embedded/schemas/SYNTHETIC/v1/flow.json` (`src/bundle.rs:141`) | `v1` | `T1` (6) | nessuno | `reference-data/example-codes.json` |
| CAD | esterno, `schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json` | `2024-06.runtime-candidate.1` | `A` (218), `B1` (198), `B2` (41), `C` (45), `D` (39) | `sending_ulss`, `year`, `quarter` | `data/icd9-membership.json`, `data/prestations-membership.json` (SHA nel flow) |
| SIOC | esterno, `schemas/operational/SIOC/2026-04-20.cross-run-monthly.1/flow.json` | `2026-04-20.cross-run-monthly.1` | `1` (206), `2` (271), `3` (135) | `organisation_namespace`, `reporting_year`, `reporting_month` | nessuno |

Altri schemi nel repository, non operativi:
- `schemas/sioc/2026-04-20.{structural-minimal.1,structural-minimal.2,cross-run.1}`:
  il padre di SIOC con 4.1 e 4.2 e le versioni strutturali;
- `schemas/cad/components/`: componenti CAD.

Entrambi gli schemi operativi hanno `encoding.mode = runtime_required`, cioè
la codifica si sceglie all'esecuzione (la CLI accetta solo `utf8`), e
`position_unit = byte`. Le capability richieste:
- CAD: persistenza (`snapshot`, `namespace_binding`, `audit`), join,
  `temporal.*`, `history.existence.v1`;
- SIOC: `persistence.cross_run.v1`.

Se diano un esito anche nella validazione Full/LocalOnly senza archivio va
verificato in R1, prima di scrivere le fixture.

**Stato reale rispetto alla premessa di R1.** L'app non ha un flusso
«placeholder» scritto nella GUI. Ha un catalogo che Rust costruisce dal
bundle risolto (DET A.1, `src/bundle_resolution.rs:162`), su quattro livelli
nell'ordine:
1. opzioni;
2. `LINTRA_SCHEMA_DIR` e `LINTRA_REFERENCE_DATA_DIR`;
3. `schemas/` e `reference-data/` accanto all'eseguibile;
4. lo snapshot incorporato.

Senza cartelle esterne l'app installata vede solo lo snapshot incorporato,
cioè SYNTHETIC. Con il bundle esterno, CAD e SIOC sono già selezionabili; lo
storico CAD/SIOC è nella sezione «Storico».

## F0.2 Dove la GUI prende il flusso sintetico

- `src/bundle.rs:137-148`: `EmbeddedBundle::builtin()` incorpora
  `SYNTHETIC/v1` e il suo manifest.
- `src/bundle_resolution.rs:195-198`: il livello 4 (`BundleSource::Embedded`)
  si usa quando mancano i livelli 1–3.
- `apps/lintra-desktop/src-tauri/src/configuration.rs:2256-2264`:
  `Configuration::resolve()` chiama `AnalysisBundle::resolve` con
  l'ambiente di sistema e il percorso dell'eseguibile.
- `apps/lintra-desktop/src-tauri/src/state.rs:405-416`: la configurazione si
  risolve **una sola volta per sessione**, alla prima richiesta di catalogo,
  e resta in cache. Uno schema aggiunto dopo non compare senza riavvio:
  R1.2 e R4.5 richiedono di cambiarlo.
- Il frontend non ha nomi di flusso scritti a mano. Le occorrenze di «CAD» in
  `src/*.ts(x)` sono commenti con ID di task (U-CAD-05…) e un commento sul
  profilo storico in `History.tsx:42`. Il grep di R1.2 va fatto sulle
  stringhe `"SIOC"` e `"CAD"`: oggi è vuoto.
- SYNTHETIC compare anche nei test Tauri (`configuration.rs`, `cad_e2e`,
  `fuzz`, `perf`) e nella disclosure (`disclosure.rs:53`, testo «Provato solo
  con dati sintetici», non il nome del flusso).

## F0.3 Comandi CLI (`target/debug/lintra --help`, stesso albero)

```
lintra validate      --flow <flow> --schema-version <v> --summary <path> --encoding utf8 --trace <trace> --input <path>
                     [--errors|--output <jsonl>] [--xlsx <path>] [--schema-dir <dir> --reference-data-dir <dir>]
                     [--bundle-manifest <path>] [--reference-policy continue|strict] [--resource-budget <json>]
                     [--proceed-over-budget] [--allow-shared-export]
lintra validate-flow --flow <flow> --schema-version <v> --summary <path> --encoding utf8 --trace-input <ID=PATH>...
                     [--errors <jsonl>] [--xlsx <path>] [stesse opzioni di bundle]
lintra schema list   --schema-dir <dir>
lintra schema lint   --flow <flow> --schema-version <v> --schema-dir <dir> --encoding utf8
lintra schema import --input <xlsx> --blueprint <json> --profile <json> --output <path> [--type-aliases <json>]
lintra reference-data …
lintra history …     (archivio e storico, fuori da questa milestone)
```

Non c'è un comando `export` separato: la CLI scrive JSONL (`--errors`), XLSX
(`--xlsx`) e il riepilogo (`--summary`) durante la validazione. La GUI esporta
`jsonl | csv | xlsx` (`apps/lintra-desktop/src/ipc.ts:912`). Il CSV esiste
solo nella GUI: va verificato in R3 se la CLI deve scriverlo per la parità
R3.10.

## F0.4 Controlli di T-MIG-P8-04 e T-MIG-P8-07

Nel registro unificato `p8-04` e `p8-07` sono T-MIG-P8-04 («Windows NSIS
offline e installazione WebView2») e T-MIG-P8-07 («Smoke multi-OS estrazione
e casi negativi»). In `docs/MASTER_IMPLEMENTATION_PLAN.md` T-P8-04 è invece
il comando `schema lint`. Uso il registro unificato, perché il titolo di R2
parla di installer. Calamine è entrato in P8-08 (RUSTSEC-2026-0628 su 0.38.0,
oggi `=0.39.0` in `Cargo.toml:60`).

Controlli automatici, rieseguibili in R2.2 (comando dal dossier):

| ID | Controllo | Fonte |
| --- | --- | --- |
| P804-01 | `npm run lint`, test frontend, `npm run build` | P8-04 «Test locali» |
| P804-02 | adapter Tauri: `cargo fmt --check`, `cargo test`, `cargo clippy`, build | idem |
| P804-03 | `verify-artifact --product desktop` | idem |
| P804-04 | smoke nativo (`--smoke-test`, `LINTRA_DESKTOP_READY`) | idem |
| P804-05 | `scripts/supply_chain.py check` | idem |
| P804-06 | `python3 -m unittest discover -s scripts/tests` | idem |
| P804-07 | `git diff --check` | idem |
| P804-08 | CI `desktop.yml` con `installer: true`: job Windows MSVC, Linux e NSIS verdi; ricevuta dell'installer | P8-04 «CI remota» |
| P807-01 | `python3 apps/lintra-desktop/tests/extracted_smoke.py --self-test` | P8-07 «Comandi ed esiti» |
| P807-02 | `extracted_smoke.py <zip linux> sha256:<digest Actions> <out>`: estrazione in una cartella con spazi e lettere accentate, inventario, `SHA256SUMS`, `BUILD.json`, smoke, byte alterato rifiutato, runtime mancante | idem |
| P807-03 | `python3 -B -m unittest discover -s scripts/tests` | idem |

Controlli manuali o in VM di P8-04 e P8-07: installazione offline, due
account, aggiornamento, disinstallazione, `extracted_smoke.ps1` su Windows 11.
R2.2 chiede solo quelli automatici; questi sono coperti da R2.1 (ASSUNTO) e
R2.7.

## F0.5 CSV, codifica, fine riga (`docs/DETAILED_DESIGN.md`)

- **CSV**, §A.2: `CsvSink` scrive solo RFC 4180, UTF-8 senza BOM, `,`, CRLF;
  nessun dialetto Excel. Coincide con R3.4.
- **JSONL**, §A.2: UTF-8 senza BOM, ogni record termina con `\n`, identico
  byte per byte fra i sistemi; è la fonte canonica.
- **XLSX**, §A.2: fogli `Riepilogo` ed `Errori`; ogni dato è una cella di
  testo; oltre 1.048.576 righe continua in `Errori (2)`… (R3.11).
- **Codifica di ingresso**, §33: `EncodingSpec` Utf8, Windows1252,
  Iso8859_1, Other; lettura per byte. Oggi la CLI accetta solo `utf8`.
- **Fine riga**, §29: `NewlinePolicy` AutoLfOrCrlf / LfOnly / CrlfOnly; mai
  rimuovere gli spazi finali del record.
- **BOM**, §30: `BomPolicy::Reject` di default, con un errore di preflight
  esplicito.
- **Valore grezzo** (R3.6): §A.2 elenca `actual` fra le colonne. Senza trim,
  per la regola del §29.

## F0.6 Test attuali

Elenchi presi su `63af84d` (checkout principale, stesso commit), con
`cargo 1.97`, il 15 dicembre 2026:

| Workspace | Comando | Exit | Test (`: test`) | Evidenza (SHA-256) |
| --- | --- | --- | --- | --- |
| core e CLI | `cargo test --workspace --locked -- --list` | 0 | **1108** | `evidence/f0-tests-core.list` (`f09965ce…`) |
| adapter Tauri | `cd apps/lintra-desktop/src-tauri && cargo test --locked -- --list` | 0 | **176** | `evidence/f0-tests-desktop.list` (`672daf47…`) |

Il frontend ha i suoi test (Vitest): la base è il conteggio di `npm test`
alla prima esecuzione di R1, riportato nel report.

## Lacune e conflitti

| # | Requisito | Lacuna o conflitto |
| --- | --- | --- |
| L1 | R1.2, R1.3, R4.5 | DET A.1 prende il bundle **intero da una sola fonte**: esterno *oppure* incorporato, mai misto («without mixing levels or snapshots», `bundle_resolution.rs:161`; l'audit registra un solo `bundle_source`). R1.2 vuole ZZTEST in aggiunta a SIOC e CAD, e R4.5 lo stesso per uno schema importato: serve un'unione per flusso, con la fonte registrata per flusso. È una modifica al design approvato. |
| L2 | R4.1 | «La cartella esterna degli schemi» di un'app installata per macchina è il livello 3, `C:\Program Files\Lintra\schemas`, che l'operatore non può scrivere. Per salvare uno schema importato serve una cartella per account (per esempio `%LOCALAPPDATA%\Lintra\schemas`): oggi non è un livello di A.1. |
| L3 | R4.1–R4.5 | L'importer xlsx (`src/schema/importer.rs:1`) è uno strumento offline di authoring. Prende l'xlsx **più** un blueprint revisionato a mano (campi, tipi e regole) e un profilo di mappatura delle celle, verifica che l'xlsx corrisponda e restituisce un **draft non eseguibile**. Dall'xlsx da solo non nasce uno schema validabile. Le regole di CAD e SIOC sono scritte a mano dalle fonti normative (e la regola di progetto vieta di inventarle). R4.4: per SIOC c'è `schemas/xlsx/SIOC_…v05.xlsx`, ma lo schema operativo ha controlli che l'xlsx non contiene; CAD ha solo PDF. Atteso N.A. per CAD e «non equivalente per costruzione» per SIOC. |
| L4 | R3.1, R3.3, R3.8 | «JSON» nel documento: l'app e la CLI scrivono **JSONL** (un oggetto per riga, fonte canonica, §A.2). Con 0 segnalazioni il JSONL è un file vuoto, non `[]`. Propongo: JSON = JSONL, con un JSON Schema per riga (R3.3) e «0 righe» al posto di «array vuoto». |
| L5 | R3.10 | Il CSV esiste solo nella GUI; la CLI non ha `--csv`. Per la parità serve un `--csv` nella CLI che chiami lo stesso writer. |
| L6 | R1.5 | Full in Lintra non esegue i tracciati in sequenza. Fa due passate (PASS1 su ogni tracciato, poi PASS2 con le correlazioni), con un ordine per fase. Il criterio «ordine nel log = ordine dello schema» va letto per fase. |
| L7 | R2.3, R2.4, T3 | Il target Windows del progetto è MSVC e si compila solo in CI (il cross mingw non c'è: `libsqlite3-sys`, P8-04). R2.3, R2.4 sull'exe Windows e T3 richiedono la CI remota, cioè push e dispatch autorizzati. Altrimenti sono BLOCKED. |
| L8 | R1.11 | Mockup: i riferimenti sono `lintra_ui_references`. Selettore del flusso e import xlsx vanno confrontati lì; se mancano, LACUNA MOCKUP. |

### Decisioni dell'autore sulle lacune (15 dicembre 2026)

- **L1: unione per flusso.**
  - Il bundle è SIOC e CAD incorporati, più i flussi della cartella esterna;
    sullo stesso flusso vince quello esterno.
  - Ogni esecuzione registra la fonte del flusso usato.
  - DET A.1 va emendato di conseguenza.
- **L2 e L3: import «solo struttura» dall'xlsx (LANE-3).**
  - È un nuovo importer: dall'xlsx da solo ricava posizioni, lunghezze, tipi
    e obbligatorietà, senza controlli normativi.
  - Lo schema risultante dichiara di essere solo strutturale.
  - Serve un profilo per formato di workbook.
  - Lo schema importato si salva in una cartella per account.
  - Le modifiche al parser restano soggette all'approvazione dell'autore,
    sul diff.
- **L4 e L5: JSON = JSONL, più `--csv` nella CLI.**
  - Un JSON Schema per ogni riga JSONL è versionato nel repository.
  - «0 segnalazioni» = file vuoto.
  - La CLI scrive il CSV con lo stesso writer della GUI.

L6, L7 e L8 sono letture, non decisioni:
- L6: l'ordine si legge per fase;
- L7: CI remota con push e dispatch da autorizzare al momento;
- L8: confronto con `lintra_ui_references`.

## Piano a task

Una task per volta, ciascuna con commit `Task: <ID>`, dossier e review Codex:

| Task | Requisiti | Contenuto |
| --- | --- | --- |
| M-FLUSSI-01 | F0 | Questo inventario |
| M-FLUSSI-02 | R1.1–R1.3, R4.5 (catalogo) | CAD e SIOC incorporati con i dati di riferimento; SYNTHETIC solo nei test; unione per flusso con la fonte per flusso; DET A.1 emendato; catalogo ricaricabile senza riavvio |
| M-FLUSSI-03 | R1.4–R1.11 | LocalOnly e Full per ogni flusso e tracciato dalla GUI; fixture scritte a mano (D4); parità GUI↔CLI; robustezza |
| M-FLUSSI-04 | R4 (LANE-3) | Importer solo strutturale, import dalla GUI, cartella per account, conferma di sovrascrittura, lavoro fuori dal thread UI |
| M-FLUSSI-05 | R3 | Export: `--csv` nella CLI, JSON Schema del JSONL, equivalenza dei tre formati, XLSX con soffice, destinazione non scrivibile |
| M-FLUSSI-06 | T1–T5, R2, §7 | Gate di qualità, CI Windows, regressione P8-04/P8-07, manifest dell'installer, documentazione utente, report finale |

L'ordine segue il §0.4 del documento: R1 → R4 → R3 → T → R2.

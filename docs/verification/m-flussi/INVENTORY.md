# M-FLUSSI, F0: inventario preliminare

Milestone «flussi cablati + import GUI» (requisiti R1–R5, T1–T5 del documento
dell'autore del 15 dicembre 2026). Inventario fatto prima di toccare codice,
su `integration` `63af84d`, branch `work/M-FLUSSI`.

Stato: **DONE**. Review Codex: round 1 `ab442f2` CHANGES_REQUESTED (F1, F2,
M1), round 2 `1ba0098` CHANGES_REQUESTED (F2 residuo, M2), round 3 `d9dc355`
APPROVED. Integrata il 16/12/2026 insieme a M-FLUSSI-02, con il fast-forward
di `integration` a `3eef6cb`, autorizzato dall'autore.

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

## F0.3 Comandi CLI

Sintassi presa da `target/debug/lintra --help`. Il binario dichiara
`0.1.1-rc.3 (commit 63af84da…)`; fra `63af84d` e questo branch cambiano solo
documenti. Gli help completi sono in `evidence/f0-help-*.out`, uno per
comando, con il comando e l'exit code reale in coda (tutti exit 0). Nella
prima acquisizione del rework i tre help di `schema` erano falliti: la shell
passava `schema list` come un argomento solo, quindi «unrecognized
subcommand», exit 1. Codex l'ha segnalato nel round 2. Li ho riacquisiti
con gli argomenti separati.

```
lintra validate      --flow <flow> --schema-version <v> --summary <path> --encoding utf8
                     --trace <trace> --input <path>
                     (--errors|--output <jsonl> | --xlsx <path> | entrambi)
                     [--schema-dir <dir> --reference-data-dir <dir>] [--bundle-manifest <path>]
                     [--reference-policy continue|strict] [--resource-budget <json>]
                     [--proceed-over-budget] [--allow-shared-export]
lintra validate-flow --flow <flow> --schema-version <v> --summary <path> --encoding utf8
                     --trace-input <ID=PATH> [--trace-input <ID=PATH> ...]
                     [--parameter <ID=VALUE> ...]
                     (--errors|--output <jsonl> | --xlsx <path> | entrambi)
                     [stesse opzioni di bundle, policy e budget di validate]
lintra schema list   --schema-dir <dir>
lintra schema lint   --flow <flow> --schema-version <v> --schema-dir <dir> --encoding utf8
lintra schema import --input <xlsx> --blueprint <json> --profile <json> --output <path> [--type-aliases <json>]
lintra reference-data …
lintra history …     (archivio e storico, fuori da questa milestone)
```

Vincoli:
- **Destinazione obbligatoria.** Serve almeno una fra `--errors` (alias
  `--output`) e `--xlsx`: `--errors` è `required_unless_present("xlsx")`
  (`src/cli/args.rs:97`). Senza nessuna delle due, `validate` e
  `validate-flow` escono con 1 prima di validare
  (`evidence/f0-missing-export-*.out`).
- **`--trace-input` e `--parameter` si ripetono** (`ArgAction::Append`,
  `src/cli/args.rs:132-145`): uno per tracciato e uno per parametro dello
  schema. CAD vuole `sending_ulss`, `year` e `quarter`; SIOC vuole
  `organisation_namespace`, `reporting_year` e `reporting_month`.
  `tests/cli_full.rs:227` prova il rifiuto senza parametri e l'accettazione
  con i parametri espliciti.
- **`validate` (LocalOnly) non ha `--parameter`.** Va verificato in R1 se un
  tracciato CAD o SIOC si valida in LocalOnly senza parametri.

Non c'è un comando `export` separato: la CLI scrive JSONL (`--errors`), XLSX
(`--xlsx`) e il riepilogo (`--summary`) durante la validazione. La GUI esporta
`jsonl | csv | xlsx` (`apps/lintra-desktop/src/ipc.ts:912`). Il CSV esiste
solo nella GUI (L5).

## F0.4 Controlli di T-MIG-P8-04 e T-MIG-P8-07

Nel registro unificato `p8-04` e `p8-07` sono T-MIG-P8-04 («Windows NSIS
offline e installazione WebView2») e T-MIG-P8-07 («Smoke multi-OS estrazione
e casi negativi»). In `docs/MASTER_IMPLEMENTATION_PLAN.md` T-P8-04 è invece
il comando `schema lint`. Uso il registro unificato, perché il titolo di R2
parla di installer. Calamine è entrato in P8-08 (RUSTSEC-2026-0628 su 0.38.0,
oggi `=0.39.0` in `Cargo.toml:60`).

Fonti:
- P8-04: «Test locali», cioè lo script di replica locale; i comandi sono
  trascritti qui sotto. La colonna «Cartella» dice da dove lanciarli: la
radice del repository o `apps/lintra-desktop`, come fa lo script.
Lo script lancia P804-09 e P804-10 da `apps/lintra-desktop`
(`tests/native_smoke.py`, `../../scripts/supply_chain.py`). Qui stanno dalla
radice, con lo stesso risultato: `supply_chain.py` ricava la radice da
`__file__` (riga 47) e `native_smoke.py` riceve l'eseguibile come argomento. Inoltre «Cosa
  cambia», «CI remota» e «Windows 11».
- P8-07: «Cosa è cambiato», «Comandi ed esiti» e «Rework 1».

Tipi di controllo:
- **Locale:** automatico, si esegue su Linux.
- **CI:** automatico, in GitHub Actions; serve push e dispatch autorizzati.
- **VM:** automatico, ma solo in una sessione console Windows 11 di un
  account standard, avviato da un task pianificato. Il login e la
  preparazione della VM sono manuali, le asserzioni sono dello script.

| ID | Controllo | Cartella | Comando (dalla fonte) | Tipo |
| --- | --- | --- | --- | --- |
| P804-01 | Lint frontend | `apps/lintra-desktop` | `npm run lint` | Locale |
| P804-02 | Test frontend, compreso `tests/assets.test.mjs` (hash e misure delle icone) | `apps/lintra-desktop` | `npm test` | Locale |
| P804-03 | Build frontend | `apps/lintra-desktop` | `npm run build` | Locale |
| P804-04 | Formato dell'adapter | `apps/lintra-desktop` | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Locale |
| P804-05 | Test dell'adapter | `apps/lintra-desktop` | `cargo test --manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol` | Locale |
| P804-06 | Clippy dell'adapter | `apps/lintra-desktop` | `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --release --all-targets --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -- -D warnings` | Locale |
| P804-07 | Build dell'adapter | `apps/lintra-desktop` | `cargo build --manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol` | Locale |
| P804-08 | Politica dell'artefatto | radice | `cargo xtask verify-artifact --product desktop --target x86_64-unknown-linux-gnu --artifact <exe>` | Locale |
| P804-09 | Smoke nativo | radice | `python3 apps/lintra-desktop/tests/native_smoke.py <exe>` | Locale |
| P804-10 | Supply chain | radice | `python3 scripts/supply_chain.py check` | Locale |
| P804-11 | Test degli script | radice | `python3 -B -m unittest discover -s scripts/tests` | Locale |
| P804-12 | Spazi e fine riga | radice | `git diff --check` | Locale |
| P804-13 | Dati per account in `%LOCALAPPDATA%\Lintra`: test Rust `windows_account_data_stays_under_local_app_data_lintra` (`main.rs:246`, modulo `#[cfg(test)]`). Compila e gira anche su Linux, dove prova solo la composizione dei percorsi, non il filesystem Windows. Su Windows gira nel job MSVC | radice | `cargo test` dell'adapter (P804-05) e job Windows MSVC di `desktop.yml` | Locale (percorsi) e CI (Windows) |
| P804-14 | Installer NSIS e installer di prova; `tests/windows_installer_receipt.ps1` li apre con 7-Zip senza eseguirli. Fallisce se non trova un solo `lintra-desktop.exe` e un solo redistributable WebView2 firmato `Valid` da Microsoft; poi scrive la ricevuta | — | `desktop.yml` con `installer: true`, che chiama `desktop-installer.yml` | CI |
| P804-15 | Banco Windows 11 (`tests/windows_installer_probe.ps1`): installazione `/S` offline, due account, aggiornamento, disinstallazione, reinstallazione, dati conservati, isolamento | — | task Interactive e Limited per account; installazione dell'amministratore via SSH | VM |
| P807-01 | Self-test dell'harness di estrazione | radice | `python3 apps/lintra-desktop/tests/extracted_smoke.py --self-test` | Locale (e in CI tramite `scripts/tests/test_extracted_smoke.py`) |
| P807-02 | Estrazione Linux dello zip di Actions: digest verificato prima di estrarre, cartella con spazi e lettere accentate, inventario, `SHA256SUMS`, `BUILD.json`, smoke, byte alterato rifiutato, WebKit mancante | radice | `python3 apps/lintra-desktop/tests/extracted_smoke.py <zip linux> sha256:<digest Actions> <out.json>` | Locale, sullo zip della CI |
| P807-03 | Test degli script, compreso il self-test sopra | radice | `python3 -B -m unittest discover -s scripts/tests` | Locale e CI (Linux e Windows) |
| P807-04 | Estrazione Windows dello zip di Actions, con gli stessi controlli. La negativa punta `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` a una cartella vuota: il dialogo d'errore compare entro 30 s, l'app esce con codice diverso da zero, senza `READY` né nuovi processi EdgeUpdate. Prove del rework: digest sbagliato rifiutato prima di estrarre, e `-InjectDialogFailure` senza processi né cartelle lasciati | — | `powershell -File apps/lintra-desktop/tests/extracted_smoke.ps1 -Zip <zip windows> -ExpectedSha256 sha256:<digest> -Output <out.json>` (più `-InjectDialogFailure` e un digest tutto zero) da un task `/IT` | VM |

**Cosa attesta cosa in R2.**
- **R2.1 (ASSUNTO, `843e7f7`):** copre solo la prova dell'autore
  sull'installer 0.2.0 di quel commit. Non copre P804-15 né P807-04 su un
  artefatto nuovo.
- **R2.2 sul commit finale:**
  - P804-01…12, P807-01…03 si eseguono in locale; P807-02 usa lo zip della
    CI del commit finale.
  - P804-13 e P804-14 richiedono la CI remota.
  - P804-15 e P807-04 richiedono la VM.
  - Ogni controllo non eseguito resta **NOT_RUN** o **BLOCKED** nel report,
    con il motivo. Non è coperto da R2.1 né da R2.7.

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
cargo e rustc **1.99.1**, il 15 dicembre 2026. La versione la fissa
`rust-toolchain.toml` (`channel = "1.99.1"`), che vale per ogni comando
`cargo` lanciato nel repository; `rustup show active-toolchain` lo conferma
(`evidence/f0-toolchain.out`). La prima stesura scriveva «cargo 1.97»: era
sbagliato.

| Workspace | Comando | Exit | Test (`: test`) | Evidenza (SHA-256) |
| --- | --- | --- | --- | --- |
| core e CLI | `cargo test --workspace --locked -- --list` | 0 | **1108** | `evidence/f0-tests-core.list` (`f09965ce…`) |
| adapter Tauri | `cd apps/lintra-desktop/src-tauri && cargo test --locked -- --list` | 0 | **176** | `evidence/f0-tests-desktop.list` (`672daf47…`) |

Il frontend ha i suoi test con il runner di Node (`node --import
./tests/a11y-setup.mjs --test --test-isolation=none tests/*.test.mjs`, lo
script `npm test` di `apps/lintra-desktop/package.json`): la base è il conteggio di `npm test`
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

# T-MIG-P8-02 — Audit licenze/SBOM/lock/asset

Data 2 dicembre 2026. Stato: **BLOCKED** (ambiente CI: un job Windows fallisce
anche sul vecchio SHA, vedi «CI remota»); non DONE. Commit funzionale
`42bd0e9`. Prerequisito
T-MIG-P8-01 DONE (integrato in `0e877ce`). Branch `work/T-MIG-P8-02` da
`integration` `0e877ce`, worktree `/home/alberto/Desktop/LINTRA/lintra-p8-02`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-02.md` («Versioni lock e liste
licenze, policy vulnerability/exception, asset local only»); MIGRATION_PLAN
v1.1 riga P8-02 e §15 («frontend dependencies + licensing» fra i contratti
che l'agente chiude e il gate approva); DEC-MIG-08 (`SUPPLY_CHAIN_PENDING`);
dossier T-MIG-P3-02 (pin e SSRI npm, nessuna scansione advisory), T-MIG-P3-03
(icone di prodotto rimandate al packaging) e T-MIG-P5-07 (notice npm e Tauri;
«inventario licenze Rust completo a P8-02»). Il `TASK_PROMPTS/T-MIG-P8-02.md`
originale non è nel kit.

## Decisioni dell'autore (2 dicembre 2026)

Nessuna policy era ratificata; l'autore ha scelto fra le opzioni proposte:

1. **Vulnerabilità:** script Python nel repository, senza dipendenze nuove,
   che interroga osv.dev (RustSec e GitHub advisories) con nomi e versioni
   del lock. Ogni advisory senza un'eccezione motivata con data di revisione
   fa fallire il gate.
2. **Licenze** di ciò che entra nell'eseguibile: allowlist permissiva (MIT,
   Apache-2.0 anche WITH LLVM-exception, BSD-2/3, ISC, Zlib, Unicode-3.0,
   Unlicense, 0BSD, CC0-1.0, MIT-0, BlueOak-1.0.0); MPL-2.0 ammessa solo per
   pacchetti di registry non modificati e con notice. Il tooling di build è
   inventariato ma non vincolato.
3. **Patch compatibili** di `url`, `rustix` e `cookie`: aggiornate nel solo
   lock della desktop.
4. **calamine** aggiornato nel core (quindi anche nel CLI), malgrado G-MIG-8
   chieda «CI CLI/core invariata»: l'autore lo ha autorizzato esplicitamente
   per chiudere gli advisory di `zip` 8.6.0 e di calamine.

## Cosa cambia

- **`scripts/supply_chain.py`** (nuovo, solo libreria standard):
  - `sbom` scrive `apps/lintra-desktop/sbom.cdx.json` (CycloneDX 1.6, senza
    timestamp, deterministico). Per Windows MSVC e Linux GNU percorre il grafo
    risolto di Cargo da `lintra-desktop`: una crate è *linkata* se raggiunta
    per dipendenze normali senza attraversare proc-macro, altrimenti è *solo
    build*. I pacchetti npm sono runtime o dev. Componenti distribuite = scope
    `required`; il resto `excluded`. Lo SBOM registra gli hash delle due lock.
  - `check` (offline): lo SBOM versionato deve coincidere con quello
    rigenerato (una lock cambiata senza SBOM nuovo fallisce) e la policy
    licenze deve valere sulle componenti distribuite.
  - `advisories` (rete): interroga osv.dev per ogni versione inventariata,
    first-party escluso; fallisce su advisory senza eccezione, su eccezioni
    scadute, senza motivo o che non corrispondono più a nessun advisory; un
    errore di rete o di protocollo fallisce chiuso.
- **`apps/lintra-desktop/supply-chain-exceptions.json`** (nuovo): tre eccezioni
  motivate, revisione entro il 2 marzo 2027 (sezione Vulnerabilità).
- **`apps/lintra-desktop/sbom.cdx.json`** (nuovo, generato).
- **`public/THIRD_PARTY_NOTICES`** e **`assets-provenance.json`**: aggiunti i
  testi MPL-2.0 delle quattro crate MPL linkate (`cssparser` 0.37.0 con
  `selectors` 0.38.0, che non ha un proprio file di licenza; `dtoa-short`
  0.3.5; `option-ext` 0.2.0), copiati dal registry Cargo e dichiarati per hash.
  I blocchi precedenti restano identici byte per byte. Nuova sezione
  `app_icons`: le due icone dell'eseguibile sono quelle dello spike P1-01,
  copiate senza modifiche (icone di prodotto con l'installer, P8-04).
- **`.gitattributes`**: `THIRD_PARTY_NOTICES` aggiunge `-whitespace`, perché
  i testi di licenza sono verbatim (spazi finali e riga vuota finale dei file
  MPL originali, vincolati dagli hash); `eol=lf` invariato.
- **`tests/assets.test.mjs`**: i file statici distribuiti (`public/` e
  `src-tauri/icons/`) devono essere esattamente quelli dichiarati, ai byte
  dichiarati (loghi brand compresi, prima mai verificati); le icone sono
  uguali alla sorgente dello spike; `bundle.icon` punta a un file dichiarato;
  `index.html` non carica nulla da remoto.
- **`tests/information.test.mjs`**: per le crate con notice si richiede che la
  versione dichiarata sia nel lock, non che sia l'unica. `cssparser` e
  `selectors` hanno nel lock una seconda versione (0.38.0 e 0.41.0, via
  `dom_query`) che sui due target ufficiali non viene raggiunta; quale
  versione è linkata lo vincola `supply_chain.py check`. Il controllo di
  versione unica sulle sei crate Tauri resta invariato.
- **Lock:**
  - core, `Cargo.toml`: `calamine` `=0.36.1` → `=0.38.0`. In `Cargo.lock` e
    `xtask/Cargo.lock`: calamine 0.38.0, `quick-xml` 0.41.0 → 0.42.0,
    rimosso `zip` 8.6.0 (resta solo `zip` 9.0.5, già usato da
    `rust_xlsxwriter`).
  - desktop, `src-tauri/Cargo.lock`: le stesse modifiche più `url` 2.5.9
    (con `form_urlencoded` 1.2.3), `rustix` 1.1.6 e `cookie` 0.18.3.
- **CI:** nel job Linux di `desktop.yml`, dopo build e smoke, `check` e
  `advisories`. `scripts/tests/test_ci_gates.py` impedisce di toglierli.
- **`scripts/tests/test_supply_chain.py`** (nuovo, gira in `ci.yml` su Linux e
  Windows): 17 test su dati sintetici, senza rete né cargo.

## Inventario (SBOM su questo SHA)

481 componenti: 349 crate e 132 pacchetti npm.

| | Windows MSVC | Linux GNU |
|---|---|---|
| Crate linkate | 217 | 250 |
| Crate solo build | 59 | 72 |

Componenti distribuite: 271 crate (unione dei due target) e 17 pacchetti npm
runtime; 115 pacchetti npm dev. 22 espressioni di licenza distinte fra le
distribuite, tutte nell'allowlist tranne le quattro MPL-2.0 sopra, che
soddisfano la regola (registry + notice). Le crate first-party (`lintra`,
`lintra-desktop`) non hanno campo licenza e sono escluse dalla regola perché
il loro manifest è nel repository.

## Vulnerabilità

Prima scansione (osv.dev, 2 dicembre, lock di `integration`): 22 id, cioè 13
advisory distinte, perché osv.dev restituisce sia l'id GHSA sia il RUSTSEC.

| Crate | Advisory | Esito |
|---|---|---|
| `zip` 8.6.0 (via calamine) | 8, fino a CRITICAL (extract, ZipStreamReader, AES, decoder legacy) | Corretto: calamine 0.38.0 usa `zip` ^9, la 8.6.0 non è più nel grafo. Già prima non era raggiungibile (calamine usa solo `by_name`, feature AES e legacy non compilate) |
| `calamine` 0.36.1 | RUSTSEC-2026-0436, panic/OOM nel parser CFB | Corretto in 0.38.0. Era raggiungibile dall'importer di schemi del CLI (`importer.rs:331`, `vba_project()`) |
| `url` 2.5.8 | RUSTSEC-2026-0592 | Corretto: 2.5.9 nel lock desktop |
| `rustix` 1.1.5 | RUSTSEC-2026-0486 | Corretto: 1.1.6 nel lock desktop |
| `cookie` 0.18.2 | RUSTSEC-2026-0594 | Corretto: 0.18.3 nel lock desktop |
| `glib` 0.18.5 (solo Linux) | RUSTSEC-2024-0429 | Eccezione: nessuna crate linkata né sorgente first-party usa `VariantStrIter` (solo i test interni di glib); la correzione richiede glib 0.20, cioè una Tauri su gtk-rs 0.20 |
| `proc-macro-error` 1.0.4 | RUSTSEC-2024-0370, non mantenuta | Eccezione: solo build (proc-macro di `glib-macros`) |
| `chrono` 0.4.45 | RUSTSEC-2026-0543, non mantenuta | Eccezione: nessuna vulnerabilità nota; sostituirla cambia la gestione delle date del core e richiede una task autorizzata |

Dopo le modifiche: 479 versioni interrogate, 4 id (le 3 eccezioni, glib con
due id), `SUPPLY_CHAIN_ADVISORIES_PASS`.

## Cosa NON cambia

IPC, frontend applicativo, Rust della desktop, codice del core (cambiano solo
pin e lock), golden, schemi, bundle embedded, `release.py`, eventi e gate
delle workflow (si aggiunge un passo). Nessuna dipendenza nuova: lo script
usa solo la libreria standard. Il lock npm è invariato.

## Test

Replica locale del 2 dicembre sull'albero del commit funzionale (base `0e877ce`
più le modifiche; dopo la replica è cambiato solo l'attributo `-whitespace` in
`.gitattributes`, che non altera i byte e non è letto da nessun test; asset e
information rieseguiti: 12/12); log in `~/.cache/lintra-T-MIG-P8-02/logs/`.

| Passo | Esito |
|---|---|
| `python3 -m unittest discover -s scripts/tests` | PASS (43 test: 17 nuovi di `test_supply_chain`, `test_ci_gates` con 9 abbassamenti) |
| desktop: `npm run lint`, `npm test`, `npm run build` | PASS (207/207: +1 test asset) |
| desktop: fmt, test, Clippy `-D warnings`, build (`--release --target x86_64-unknown-linux-gnu`) | PASS (98 passed, 4 ignored) |
| desktop: `native_smoke.py` sul binario `beb9cac1…82b5` | PASS |
| core: fmt, Clippy default e `--all-features` `-D warnings` | PASS |
| core: `cargo test --workspace` default e `--all-features` | PASS (1116 passed, 9 ignored ciascuno; `schema_importer` 17 passed) |
| core: `cargo test -p lintra --no-default-features` | PASS (1071 passed, 8 ignored) |
| `check_workspace.py`, xtask fmt e Clippy | PASS |
| xtask `cargo test -- --include-ignored` con `LINTRA_TEST_BIN` come in `ci.yml` | PASS (18/18). Il primo lancio senza la variabile è fallito sul solo test che la richiede (errore della replica, non del codice) |
| `original_sioc_workbook_is_imported_through_the_production_adapter` (ignorato in CI) con il workbook normativo `schemas/xlsx/…v05.xlsx` | PASS con calamine 0.38.0 |
| `lintra schema import` sul workbook normativo, binario calamine 0.36.1 (P8-01) contro 0.38.0 | draft, stdout e stderr identici byte per byte (`36e34696…d73c`, 222.550 B), exit 0 entrambi |
| `supply_chain.py check` / `advisories` | PASS / PASS |

**Negativi.**
- *Dati reali:* prima delle notice MPL, `check` falliva esattamente sulle 4
  crate MPL; prima delle correzioni, `advisories` falliva con 22 id.
- *Mutazioni dello script:* 8 su 8 fanno fallire i test unitari (proc-macro
  non fermate, dipendenze build ignorate, AND valutato come OR, eccezione
  scaduta o non pertinente accettata, notice MPL non richiesta, componenti
  dev vincolate, paginazione osv ignorata).
- *Test asset:* fallisce con un file non dichiarato in `public/`, con un byte
  cambiato in un logo, con uno script remoto in `index.html`, con un'icona
  del bundle non dichiarata.

Scostamenti locali come nei dossier precedenti: Node 26.13.1 al posto del pin
26.13.0 (`node_modules` copiati da un worktree con `package-lock.json`
identico), smoke sul display reale perché `xvfb-run` non è installato.

### CI remota su `742a188` (2 dicembre, push e dispatch autorizzati dall'autore)

Il round 1 di Codex era BLOCKED perché questa sezione diceva NOT_RUN
(`lintra-review-handoffs/T-MIG-P8-02-CODEX-REVIEW.md`, R1). `742a188` contiene
il commit funzionale `42bd0e9` più il solo dossier.

| Run | Esito |
|---|---|
| Desktop adapter [46852896029](https://github.com/UraganoAngelina/lintra/actions/runs/46852896029) | **success**: Linux e **Windows MSVC**, 207/207 test frontend su entrambi, fmt/test/Clippy/build, `NATIVE_DESKTOP_SMOKE_PASS` su entrambi; sul runner Linux `SUPPLY_CHAIN_CHECK_PASS` e `SUPPLY_CHAIN_ADVISORIES_PASS` (479 versioni, 4 id coperti dalle eccezioni) |
| CI [46852890692](https://github.com/UraganoAngelina/lintra/actions/runs/46852890692) | **failure** per un solo job. Success: Verify Linux e **Verify Windows MSVC** (fmt, Clippy, test default e all-features, core senza bundle, xtask, build di release, README e probe di packaging), riapertura su Linux dello snapshot Windows, confronto byte JSONL, i due confronti pixel. `Qualify UI archives` skipped (richiede l'input opzionale `ui_packaging`). **Failure:** `Reopen counterpart snapshot (x86_64-pc-windows-msvc)`, 2 tentativi su 2 |

**Il job fallito non dipende da questa task.** Il test
`import_opposite_native_snapshot_fixture` si ferma a `qualification.rs:546`
con `UnsupportedStorageFilesystem`. Sotto Windows quell'errore nasce solo da
`check_filesystem` (`file_security/windows.rs`) quando il volume non è fisso
o non è NTFS. Le prove:
- la risoluzione di crate e feature del core per MSVC è identica prima e dopo,
  salvo calamine, quick-xml e zip, che la persistenza non usa (`cargo tree -e
  normal` a confronto); il codice di persistenza non cambia;
- nello stesso run `Verify` Windows supera 130 test SQLite sul workspace `D:`;
- **controllo:** lo stesso job rilanciato con l'autorizzazione dell'autore nel
  run 46692403671 di P8-01, sullo SHA `36514d9` con le lock vecchie, passato
  il 1° dicembre, ora fallisce con lo stesso errore (attempt 2, job
  143396454432). Stessa immagine `windows-2025-vs2026` `20261123.321.1` in
  tutti i casi; regioni diverse.

Il runner Windows di questo job è cambiato fra il 1° e il 2 dicembre, e la
causa esatta (tipo o filesystem del volume) non si vede dai log. Riguarda
anche `integration` e va trattato a parte: un passo diagnostico o la
preparazione del volume nel job sono una modifica alla workflow fuori dallo
scope di P8-02. Log in `~/.cache/lintra-T-MIG-P8-02/`
(`ci-reopen-windows-attempt1.log`, `-attempt2.log`,
`control-36514d9-attempt2.log`).

Benchmark smoke e campagne SMB/export, non replicati in locale, sono passati
nei due job Verify (i soli passi skipped sono quelli riservati all'altro OS).

## Rischi residui

- **G-MIG-8, «CI CLI/core invariata».** calamine cambia anche nel CLI, per
  decisione dell'autore. L'unico uso è l'importer di schemi; l'output sul
  workbook normativo è identico. CLI e release sono riqualificati in CI
  remota su Linux e Windows MSVC (Verify success su `742a188`).
- **Riapertura Windows dello snapshot SQLite** in CI fallisce per una
  regressione del runner, dimostrata sul vecchio SHA: finché non è risolta,
  la CI non è verde su nessun branch.
- **Notice delle licenze permissive.** `THIRD_PARTY_NOTICES` contiene i testi
  npm runtime, Tauri e MPL, non quelli delle altre ~260 crate linkate
  (MIT/Apache/BSD…), che ne chiedono la riproduzione nella distribuzione. Lo
  SBOM le elenca tutte. Il pacchetto di notice completo per l'installer è da
  decidere per P8-04/P9-03 («manifests and notices»).
- **Gate advisory non deterministico.** Un advisory pubblicato domani fa
  fallire la CI su un commit invariato. È voluto dalla policy, ma richiede che
  qualcuno lo tratti (correzione o eccezione).
- **Eccezioni** da rivedere entro il 2 marzo 2027; `chrono` e `glib` restano
  finché non arrivano una task sul core e una Tauri su gtk-rs 0.20.
- **Licenza non dichiarata di `selectors` 0.38.0:** il testo MPL-2.0 è quello
  di `cssparser` (stesso progetto Servo); il manifest dichiara MPL-2.0.
- **Icone dell'eseguibile** ancora segnaposto dello spike (P8-04).

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P8-03 e
T-MIG-P8-04 (dipendono da P8-01 e P8-02).

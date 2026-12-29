# U-REL-02: Windows 11 evidence

Banco e risultati della prova dell'installer `Lintra_0.2.0_x64-setup.exe`
(SHA-256 `1cb9f407…72e1b6`, ricevuta della CI 49523755387) nella VM
`Windows11-Lintra-Test`, 15 dicembre 2026. Il dossier è
[U-REL-02.md](../U-REL-02.md).

Controllo: `python3 check_evidence.py` stampa `U_REL_02_EVIDENCE_PASS` (exit
0); `--self-test` dimostra che fallisce se cambia un byte dei dati, se una
sessione non passa, se una sessione o una fotografia sta al posto di un'altra o
se la disinstallazione lascia residui.

## Contenuto

- `win11/admin/`: script dell'amministratore, eseguiti via SSH con
  `vmrun.py ALIAS NOME SCRIPT` (lo stesso di T-MIG-P9-06). Ogni esecuzione
  produce `evidence/NOME.json`, con lo script, l'exit code e l'output. Le
  `*.template.ps1` si riempiono con `render.py`.
- `win11/bench/`: il banco copiato in `C:\LintraUREL02` (gli `.ps1` con BOM
  UTF-8, perché Windows PowerShell 5.1 legge l'ANSI senza BOM). Gli hash
  finali sono in `evidence/bench-hashes-final.json`.
  - `stage.ps1` gira nella sessione console dell'account, tramite un task
    pianificato Interactive e Limited. Avvia l'app installata e apre la
    porta DevTools di WebView2 solo per quel processo, con
    `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`. Valuta `flows.js` nella pagina e
    risponde ai dialoghi nativi nell'ordine in cui il flusso li apre.
  - `data.ps1` è eseguito da SYSTEM, l'unico oltre al proprietario ammesso
    nelle cartelle dei dati. Calcola lo SHA-256 di archivi, backup, chiave e
    report dei due account.
  - `diag.ps1` è la diagnosi del dialogo dei file usata nei primi tentativi.
- `win11/out/`: i risultati delle sessioni, scritti nel guest con fine riga
  CRLF e salvati qui con LF da git; il contenuto JSON non cambia.
  - `<account>-<stage>/result.json` e `window.png` per le sessioni finali.
  - `-attemptN` per i tentativi falliti del banco.
  - `data-<snapshot>.json` per le fotografie dei dati.
- `fixtures/cad83_fixture.rs`: scrive i cinque file CAD83 T1 dell'unità 501
  con il builder dei test (`tests/support/cad83_records.rs`). Si compila in
  un progetto cargo a parte, fuori dal workspace, con `serde_json` e il
  `Cargo.lock` del repository:
  `LINTRA_REPO=<repo> cargo run --offline -- <cartella>`.

## Fixture nella VM

| File | Origine | SHA-256 |
| --- | --- | --- |
| `fixtures\cad501\A.dat`, `B1.dat`, `B2.dat` (vuoto), `C.dat`, `D.dat` | `cad83_fixture.rs` | `139f9807…`, `94bac0b6…`, `e3b0c442…`, `43abb30a…`, `2abb3db6…` |
| `fixtures\full\fulls.txt`, `fullt.txt` | `apps/lintra-desktop/tests/windows_fixtures.py --no-big` | `24cace0c…` |
| `fixtures\bundle\schemas\SYNTHETIC\v1\flow.json` | stesso script, bundle Full sintetico (S, T, unit, year) | `0311d8c0…` |
| `fixtures\bundle\schemas\CAD\2024-06.runtime-candidate.1\flow.json` e `reference-data\data\*.json` | `schemas/operational/CAD/2024-06.runtime-candidate.1` | `7159edc1…`, `645ebe2d…`, `2c7b12da…` |

Le chiavi sono testo pubblico sintetico di 32 byte, una per account
(`PUBLIC-SYNTHETIC-U-REL-02-KEY-01` e `-02`). `stage.ps1` le scrive con una
ACL limitata all'account e a SYSTEM, come richiede il core.

# Signoff Full dell'app desktop (T-MIG-P9-08)

Report per l'accettazione umana di Full, la «UI Full multi-tracciato
obbligatoria» di DEC-MIG-07, prima del cutover (G-MIG-9). Preparato da Claude
Code il 4 dicembre 2026. Dati e fixture solo sintetici.

## SHA a cui si riferisce

- **Source SHA del report: `2baa48d46870094df21d46fcca5d93ef9079f7f3`**
  (`integration` dopo la chiusura di P9-02). I suoi file di prodotto sono gli
  stessi di `2edfe80`, il commit della CI 47133309429 e della Desktop
  47133317441.
- **Regola per il cutover (T-MIG-P9-03).** Questa firma vale per il cutover
  solo se lo SHA del cutover ha gli stessi file di prodotto di `2baa48d`, cioè
  se questo comando non stampa nulla:

  ```
  git diff --name-only 2baa48d <SHA del cutover> -- . ':(exclude)docs' ':(exclude,glob)*.md' ':(exclude)apps/lintra-desktop/tests'
  ```

  Possono cambiare solo tre percorsi, che non entrano negli eseguibili:
  - `docs/`: nessun codice di prodotto né configurazione di build lo legge;
    lo includono solo alcuni test del core;
  - i file `*.md` nella **radice** del repository (stato, istruzioni,
    README), non quelli nelle sottocartelle;
  - gli script di prova di `apps/lintra-desktop/tests/`.

  Tutto il resto conta come prodotto, compresi i Markdown nelle
  sottocartelle: `apps/lintra-desktop/public/fonts/OFL.md` entra nel bundle
  (Informazioni), e i README di `schemas/` e `bundles/` stanno accanto ai dati
  del prodotto. Qualsiasi altro cambiamento richiede un nuovo report e una
  nuova firma. La regola è provata su alberi sintetici
  ([verifica](T-MIG-P9-08-evidence/cutover-rule-check.json)).

  La prima versione del comando escludeva `*.md` ovunque e avrebbe lasciato
  passare una modifica di `OFL.md` (review Codex round 1, R1). Questa versione
  applica la condizione già firmata, «file di prodotto identici», senza
  allargarla.

## Cosa è Full nell'app

Un'analisi su tutti i tracciati dello schema selezionato, con un file per
tracciato e i parametri dichiarati dallo schema, eseguita dal motore Rust
(ValidationService) in due passate, con i controlli tra tracciati.
L'interfaccia sceglie la modalità, i file e i valori; il resto lo decide Rust:
- preparazione;
- validazione e conversione dei parametri;
- esecuzione, annullamento ed esito;
- risultati, dettaglio ed export.

Restano fuori dalla firma e non sono esposti dall'app:
- validazione storica e snapshot CAD (HistoricalValidationService);
- approvazione;
- persistenza e controlli cross-run;
- report SIOC cross-run.

Sono capability che il core ha o avrà, ma con gate separati (U-CAD, U-NORM,
U-OPS).

## Evidenze sullo SHA del report

| Prova | Dove | Esito |
|---|---|---|
| 18 casi del contratto Full (G-MIG-2) | Linux, `full_scorecard.py` | 18/18 PASS |
| 13 test del bridge desktop Full (piano, preparazione, esecuzione, annullamento in ogni passata, rilascio dello spool, risultati, dettaglio, export, golden SIOC) | Linux, `full_scorecard.py` | 13/13 PASS |
| Full nell'app nativa (WebKitGTK): selezione, parametro bloccato, preparazione rifiutata, monitor della prima passata in due momenti, completato, non valido, annullato, 640×480, risultati, dettaglio tra tracciati, export | Linux, `native_capture.py` | 12/12 PASS |
| XLSX Full salvato dall'app = XLSX della CLI, cella per cella | Linux, `full_xlsx_oracle.py` | PASS |
| Seconda passata (controlli tra tracciati): un campione di avanzamento per tracciato e passata, annullamento via IPC in ciascuna passata | bridge `jobs::full_lifecycle::full_progress_is_one_bounded_sample_per_trace_and_pass`, `full_cancel_through_ipc_in_each_pass_publishes_nothing_and_leaves_nothing` (fra i 13 sopra) | PASS; nessuna cattura nativa della seconda passata |
| Gli stessi 18 casi (con la controparte Windows di `native_path`) e 13 test bridge, compilati MSVC | CI Windows Server su `2edfe80` (job 144348641216 e 144348651554), letti nei log | 31/31 `ok` |
| Full nativo su Windows 11 (WebView2) | **non su questo SHA**: l'ultima prova è P7-09 su `783473c` (12/12 PASS) | vedi limiti |

Scorecard: [scorecard.json](T-MIG-P9-08-evidence/linux/scorecard.json)
(`linux: PASS`, `windows: PENDING`, quindi `overall: PENDING_WINDOWS`, perché
la riga nativa Windows 11 non è stata rieseguita). Catture in
[`linux/native`](T-MIG-P9-08-evidence/linux/native/).

## Visibilità delle capability

| Controllo | Esito |
|---|---|
| L'app espone un solo comando IPC, `lintra_ipc`, con una sola capability locale per la finestra principale (`security_audit.py`, 27 controlli) | PASS |
| Le operazioni del dispatcher sono configurazione, piano, validazione, budget, risultati, report ed export: nessuna operazione storica, di approvazione, di persistenza o SQL | verificato sul sorgente |
| `approve`, `persist`, `read_file`, `execute_sql` inviati a mano tornano `IPC_UNKNOWN_OPERATION` senza cambiare stato (`state::tests::invalid_calls_and_forged_intentions_never_advance_state`) | PASS |
| Le sezioni dell'interfaccia sono solo Analisi, Risultati e Informazioni; nessun pulsante per capability non qualificate | verificato sul sorgente |
| Full non diventa mai LocalOnly e non viene simulato con più analisi LocalOnly: un piano Full copre ogni tracciato (`full_preparation_uses_all_required_inputs_and_never_downgrades_to_local_only`) | PASS |
| Uno schema o input non adatto a Full è rifiutato da Rust, e l'interfaccia lo dice ([cattura](T-MIG-P9-08-evidence/linux/native/full-prepare-refused-1366x768.png)) | PASS |

## Limiti da conoscere prima di firmare

1. **Windows 11 nativo non rieseguito su questo SHA** (decisione dell'autore
   del 4/12). Su `2edfe80` ci sono i test MSVC della CI su Windows Server;
   l'ultima prova Full nativa su Windows 11 è di P7-09 su `783473c`. Da
   allora il desktop è cambiato in:
   - `main.rs`: dati in `%LOCALAPPDATA%\Lintra`;
   - banco prestazionale;
   - icone e installer;
   - dipendenze calamine/zip dell'XLSX.

   La logica Full non è cambiata.
2. L'eseguibile Linux della scorecard (`e4bb9201…`) è una build locale senza
   la rimappatura dei percorsi della CI, quindi i suoi byte non coincidono con
   quelli dell'artefatto CI. Il sorgente è lo stesso.
3. Solo fixture sintetiche. Nessuna certificazione normativa: Full controlla
   ciò che lo schema dichiara (RSK-MIG-06).
4. Gli stress 300k/1M sono di P7-08 e non sono ripetuti qui.
5. Il monitor nativo è catturato solo nella prima passata: anche la cattura
   «later» mostra «Controlli sui singoli tracciati: tracciato S», perché lo
   scenario aspetta un tempo fisso, non la fase comunicata da Rust. La seconda
   passata è coperta dai test bridge, non da una cattura.

## Firma

Stato: **FIRMATO**.

| Campo | Valore |
|---|---|
| Decisione | **Accetto** Full per il cutover, con i limiti di questo report |
| Firmato da | autore del progetto (UraganoAngelina) |
| Data | 4 dicembre 2026 |
| Source SHA | `2baa48d46870094df21d46fcca5d93ef9079f7f3` |
| Note | Accettazione esplicita data nella sessione di Claude Code in risposta alla domanda con il riepilogo delle evidenze, dei limiti Windows e della regola sui file di prodotto; nessuna nota aggiuntiva |

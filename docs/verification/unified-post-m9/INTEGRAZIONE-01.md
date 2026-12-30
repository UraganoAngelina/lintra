# INTEGRAZIONE-01: flussi di novembre 2026 e correzioni della ultrareview

Stato al 30 dicembre 2026: branch `work/INTEGRAZIONE-01`, creato da `work/T-UR-P0` (`67ec84d`) con la fusione di
`work/SIAR-01` (`117c2ab`). `integration` è ancora `450d931`, base comune dei due branch. Prima review di Codex su
`e957b47`: CHANGES_REQUESTED. Le correzioni sono nella sezione «Rework dopo la prima review» e «Decisioni
dell'autore»; la seconda review è da chiedere.

I dossier delle singole task restano la fonte per il loro contenuto: [T-UR-P0](T-UR-P0.md), [ADI-01](ADI-01.md),
[SIOC-01](SIOC-01.md), [HOSPICE-01](HOSPICE-01.md), [COT-01](COT-01.md). Qui c'è solo ciò che nasce dalla fusione.

## Conflitti

38 file in conflitto. In generale la logica è quella delle correzioni T-UR e i testi mostrati sono quelli italiani di
SIAR-01. Sono stati tradotti anche i messaggi che le correzioni avevano aggiunto in inglese.

| Punto | Scelta |
|---|---|
| Profili CAD | Le correzioni T-UR-077 (posizione 60 di 2.22), T-UR-078 (valutazione iniziale richiesta all'evento) e T-UR-079 (codice della prestazione senza accesso) valgono ora in tutti e tre: 2024-06 candidato 1 e 2, 2026-11. In 2026-11 la regola UCPDOM vale per i valori 2 e 3 di 2.3 (ADI-01). |
| `src/schema/raw.rs` | Rigenerato dalla grammatica fusa. `generate_raw_model.py` conosce ora `unique_keys`, il trimestre del confronto fra invii e il parametro di `derived_compare`. |
| Funzionalità dichiarate (T-UR-013) | Il controllo copre anche `calendar_quarter` e la condizione `when` di `unique_keys`. |
| Presenza condizionale | L'errore riporta sia i valori che l'hanno deciso (T-UR-003) sia la condizione in parole. |
| Confronto fra invii | «Nessun invio approvato» resta non determinabile per i flussi mensili fuori da gennaio. Per i trimestrali il primo invio può essere di qualunque trimestre, come deciso per HOSPICE. |
| Rinvio modificato (T-UR-059) | Vale anche per i trimestrali: lo stesso invio con altri contenuti è rifiutato e non più giudicato sui singoli record. |
| Progressivo già usato (T-UR-080) | Vale anche per SIAR: è un errore sul record, senza anteprima. Prima fermava l'esecuzione. |
| Bundle incorporato | `operational-embedded-2026-12-30.1`, 8 schemi di 5 flussi. |

## Difetti emersi dalla fusione

- Git non segnalava un errore in `history/preflight/storico.rs`: l'importazione cercava il recupero nella cartella del
  flusso (`storico-sioc`) e non in quella della versione (`storico-sioc-2026-11`). Un'importazione interrotta e ripetuta
  nella stessa sessione lasciava l'archivio precedente con il nome `-sostituito` senza dirlo. Il test è in
  `analysis_full_of_sioc_november_2026_uses_its_own_archive`: fallisce con la vecchia riga e passa con la nuova.
- `test_windows_manifests.py` falliva su GitHub (run 52710530189): Windows PowerShell 5.1, avviato da PowerShell 7, ne
  eredita `PSModulePath` e il manifest restava vuoto. Correzione in `51a0b75`, confermata su Windows dalla run
  52710974232.
- Desktop Windows (run 52710534613), due test. `every_registered_operation…` cercava `\n` in un sorgente che lì ha
  CRLF; provato qui convertendo i due file. In `a_capture_the_browser_never_answers…` il server finto chiudeva la
  connessione con dati non letti: Windows la azzera e perde la risposta. Ora attende che il client chiuda.
- La prova dell'interfaccia aspettava le versioni di aprile e giugno. Ora attende quelle di novembre, e in SIOC il
  tracciato 1 è parziale perché ha un controllo verso il tracciato 2 (`SIOC-1-EPISODE`).

## Test cambiati

- Testi inglesi attesi sostituiti con quelli italiani, senza togliere asserzioni.
- `adi_accepts_and_rejects…`, `adi_reports_a_blank…` e `every_blank_field…`: i record UCPDOM hanno ora la posizione 60
  di 2.22 compilata. Tre casi nuovi provano il rifiuto in 2026-11.
- Chiavi trimestrali e storico SIAR: attese aggiornate a T-UR-059 e T-UR-080.
- `unique_keys_can_compare_only…` dichiara `expressions.v1`, richiesta da T-UR-013.
- `test_release.py` e i probe nativi tengono conto dei cinque flussi. Il testo della release dice ora «with their
  reference data».
- Transcript, golden e impronte in `parity-fixtures.json` rigenerati con i loro script.

## Verifiche

Tutte su Linux, sull'albero fuso di `e957b47`.

| Comando o ambito | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1320 test |
| `cargo test --workspace --locked` | PASS, 1269 test |
| `cargo test -p lintra --no-default-features --locked` | PASS |
| Desktop: `cargo test --locked`, clippy | PASS, 202 test |
| Node: test, lint, build | PASS, 313 test |
| `scripts/tests` con PowerShell 7, `xtask` con i test ignorati | PASS, 108 test di script |
| Clippy di core (predefinito e tutte le feature) e `xtask`, fmt, workspace, piano unificato | PASS |
| Smoke dei tre benchmark | PASS |
| Generatori: `raw.rs`, ADI, SIOC, HOSPICE, COT, SIAR | PASS, nessuna differenza |
| Interfaccia vera in Chromium headless: LocalOnly CAD e SIOC, Full SIOC, HOSPICE, COT e CAD, importazione XLSX | PASS |

CI remota di `e957b47`, tutta PASS: CI 52716555678 (Linux, Windows, confronto dei JSONL, riapertura dello snapshot nelle
due direzioni), Desktop 52716560206 (Linux e Windows, installer NSIS non richiesto), SQLite 52716564869 (Linux e
Windows). Sono runner GitHub: non sostituiscono la prova sulla VM Windows 11.

CI remota dei due branch di partenza:

| Branch | CI | Desktop | SQLite |
|---|---|---|---|
| `work/SIAR-01`, `117c2ab` | PASS, 52710538912 | PASS, 52710543280 | non avviata |
| `work/T-UR-P0` | PASS su `51a0b75`, 52710974232 | FAIL su `67ec84d`, 52710534613 | PASS su `67ec84d`, 52710547598 |

I due test falliti nel desktop Windows sono corretti qui e passano su Windows nella run 52716560206.

## Rework dopo la prima review

| Rilievo | Esito | Che cosa cambia |
|---|---|---|
| IR-01, forme IPC v1 | corretto | Allineati i punti di `HISTORY.md` sul trimestre. Le forme cambiate passano alla versione 2: vedi «Decisioni dell'autore». |
| IR-02, CRLF | corretto | `.gitattributes` protegge tutto `schemas/operational/`. `test_checkout_bytes.py` confronta le tabelle con il loro digest con `core.autocrlf` false e true. |
| IR-03, regola su A | corretto | Con righe B1 dell'evento nell'invio la regola su A è «non applicabile» (`I_HISTORY_ASKED_ON_TARGET`), non più soddisfatta. Risponde B1. |
| IR-04, dossier | corretto | Run, SHA e distinzione fra runner e VM sono sopra. |
| IR-05, periodi nell'importazione | corretto | La conferma e la risposta mostrano `2027-01` o `2027-T1`, letti dal legame verificato (`SourceSubmission::period_label`). |
| IR-06, recupero fallito | corretto | Finché l'archivio precedente non torna, la risoluzione, la scelta a mano e l'avvio da Analisi o da Storico rispondono `import_interrupted` e nessun archivio resta attivo. |

Difetto vicino, non segnalato dalla review: in Storico un invio HOSPICE senza un tracciato chiedeva il consenso
PROCEED, che il core rifiuta per i confronti fra invii. Ora risponde `traces_required`, come SIOC.

Prove RED sul codice di `e957b47`:

- IR-02: due tabelle, COT e HOSPICE, diverse dal digest con `autocrlf=true`. Con la CLI in `strict`, COT B e HOSPICE 2
  escono con 1 su 200634 byte. Con la correzione escono con 0 su 187892 byte in entrambe le configurazioni.
- IR-05: le etichette erano testi JSON troncati, in SIOC e in COT.
- IR-06: con un archivio ricordato la risoluzione rispondeva senza rifiuto e lo attivava.
- HOSPICE: la risposta era `consent_required`.
- IR-03: la prova è quella della review; i cinque casi sono in
  `the_event_rule_is_not_applicable_where_the_evaluations_answer`.

| Comando o ambito, dopo il rework | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1321 test |
| `cargo test --workspace --locked` e `-p lintra --no-default-features` | PASS, 1270 test predefiniti |
| Desktop: `cargo test --locked`, clippy | PASS, 202 test |
| Node: test, lint, build | PASS, 313 test |
| `scripts/tests` con PowerShell 7 | PASS, 109 test |
| `xtask` con i test ignorati, smoke dei tre benchmark | PASS |
| Clippy di core, fmt, workspace, piano unificato, `raw.rs`, parità IPC | PASS |
| Interfaccia vera in Chromium headless | PASS tre volte su tre da sola; una volta FAIL insieme alle compilazioni («timeout: input COT A») |
| CI remota del rework | non avviata su `0415b20`; vedi `c575ee3` sotto |

Il FAIL della prova nel browser sembra un clic perso: `plan_input_choose` non è mai partito. Con la macchina carica la
prova può cliccare dopo l'invio di un parametro e prima che la pagina mostri il pulsante disattivato, e l'app ignora il
clic. Non è stato riprodotto né corretto.

## Decisioni dell'autore, 30 dicembre 2026

**IR-01.** Le forme IPC cambiate in modo incompatibile passano a `schemaVersion` 2; envelope, errori e tutte le altre
restano a 1. L'inventario, rifatto su tutto il diff del client da `450d931`, ha più voci di quelle segnalate dalla
review: si aggiungono il preflight, che ora può legare un trimestre, e le risposte con un nuovo codice di rifiuto
(`backup_left`, `restore_left`, `import_interrupted`, `import_undone`), perché i lettori precedenti hanno elenchi
chiusi. L'elenco completo è in [CONTRACT.md](../../migration/ipc-v1/CONTRACT.md#versione-dei-dto). La forma nella
versione sbagliata, in un senso o nell'altro, è `IPC_UNSUPPORTED_VERSION`.

**Anteprima dello storico.** `history preview` senza `--review` apre l'archivio in sola lettura. Se una scrittura
interrotta ha lasciato un ripristino in sospeso, esce con 1, lascia identici database e journal e dice come
ripristinare; dopo `lintra history check` funziona. Chiude il punto lasciato aperto da T-UR-180. Vale per tutti i
profili, non solo per CAD, perché senza `--review` il comando non registra mai nulla. Lo Storico dell'app non cambia:
ripristina quando apre l'archivio.

| Prova | Dove |
|---|---|
| Ogni operazione rifiuta l'altra versione della richiesta | `ipc::a_payload_has_exactly_the_version_of_its_operation` e il fuzz di tutte le operazioni |
| Ogni risposta ha la versione della sua operazione | oracolo del fuzz (`reply_version`) e transcript CAD e SIOC, rigenerati e riletti dal client |
| Il client rifiuta la forma precedente di dieci risposte | `the previous version of a changed form is refused as unsupported` |
| L'anteprima con un journal in sospeso non scrive, poi funziona | `history_preview_runs_the_full_of_cad_and_never_writes_the_archive`; con l'apertura precedente fallisce (exit 0) |

| Comando o ambito, con le due decisioni | Esito |
|---|---|
| `cargo test --all-features --locked` | PASS, 1323 test |
| `cargo test --workspace --locked` e `-p lintra --no-default-features` | PASS, 1272 test predefiniti |
| Desktop: `cargo test --locked`, clippy | PASS, 203 test |
| Node: test, lint, build | PASS, 314 test |
| `scripts/tests` con PowerShell 7 | PASS, 109 test |
| Clippy di core con tutte le feature, fmt, workspace, piano unificato | PASS |
| `xtask` con i test ignorati, `raw.rs` | PASS |
| Verifiche del contratto: contract, export, parity, lifecycle, paging, progress, detail | PASS |
| Interfaccia vera in Chromium headless | PASS |
| CI remota di `c575ee3`, Linux e Windows | PASS: CI 52744686634, Desktop 52744692688, SQLite 52744698595 |
| VM Windows 11 | NOT_RUN |

## Rework dopo la seconda review

| Rilievo | Esito | Che cosa cambia |
|---|---|---|
| IR-06a, verifica e letture sull'archivio generico | corretto | `history_namespace_check` e le tre letture controllano il recupero dell'archivio del flusso prima di legare lo schema e rispondono `import_interrupted`. |
| IR-06b, dati precedenti dopo il blocco | corretto | Dopo `import_interrupted` Storico chiede a Rust l'archivio in uso e toglie verifica, revisioni, diff e ricerca. Il motivo resta. Rientrando risolve l'archivio ripristinato. |
| IR-07, avviso su un altro archivio | corretto | L'avviso è legato all'archivio (flusso e versione separata) e un import riuscito dello stesso archivio lo toglie. |
| IR-08, `AGENTS.md` | corretto | File riportato al contenuto di `integration` in un commit separato. La decisione resta in `CONTRACT.md`. La modifica era stata fatta senza mandato. |

Verifica e letture rifiutano senza rilasciare l'archivio: la run di un altro flusso può usarlo in quel momento. L'avvio
continua a rilasciarlo, come in `c575ee3`.

Le quattro risposte hanno un nuovo codice nel loro elenco chiuso e passano alla versione 2, secondo la regola di
[CONTRACT.md](../../migration/ipc-v1/CONTRACT.md#versione-dei-dto). Transcript CAD e SIOC rigenerati.

| Prova | Dove | Con il comportamento precedente |
|---|---|---|
| Due storie diverse, di tre e quattro revisioni: con il ripristino che fallisce le quattro richieste sono rifiutate; lo stesso archivio resta leggibile con lo schema di novembre; quando il ripristino riesce la lettura risponde | `analysis_full_commits_by_itself_on_the_flow_archive_and_localonly_never_does` | FAIL senza il controllo nelle letture |
| Import di novembre riuscito e creazione di aprile senza avviso; poi ripristino durante una lettura, detto a novembre una volta e mai ad aprile | `analysis_full_of_sioc_november_2026_uses_its_own_archive` | FAIL con l'avviso unico di sessione: aprile riceve `import_undone` |
| Avvio, verifica, revisioni, diff e ricerca rifiutati, con archivio rilasciato, ancora in uso o stato illeggibile | `a refusal for an interrupted import leaves none of the data shown` | FAIL con `History.tsx` di `c575ee3` |

| Comando o ambito, dopo la seconda review | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1323 test |
| `cargo test --workspace --locked` e `-p lintra --no-default-features` | PASS, 1272 test predefiniti |
| Desktop: `cargo test --locked`, clippy, fmt | PASS, 203 test |
| Node: test, lint, build | PASS, 317 test |
| Clippy di core con tutte le feature, fmt, workspace, piano unificato, `raw.rs` | PASS |
| `xtask` con i test ignorati | PASS |
| `scripts/tests` con PowerShell 7 | PASS, 109 test, un processo per file |
| Verifiche del contratto: contract, export, parity, lifecycle, paging, progress, detail | PASS |
| Interfaccia vera in Chromium headless | PASS |
| CI remota di `ab008ff`, Linux e Windows | PASS: CI 52770381753, Desktop 52770388686, SQLite 52770394822 |
| VM Windows 11 | NOT_RUN |

La prima esecuzione di `scripts/tests` è fallita per timeout: PowerShell interroga ogni disco montato e su questa
macchina l'automount di `/mnt/hdd` non risponde. I quattro file che lo usano passano in un ambiente `bwrap` che non vede
quel disco.

## Rework dopo la terza review

| Rilievo | Esito | Che cosa cambia |
|---|---|---|
| IR-09, il recupero cancella una copia con una revisione approvata | corretto | Il recupero rimette al suo posto l'archivio precedente e non tocca la copia. |
| IR-10, avviso non dato se si annulla il selettore dell'import | corretto | L'annullamento risponde come le altre operazioni del flusso e porta l'avviso. |
| IR-11, «Nessun archivio storico in uso» durante il blocco | corretto | Lo stato dell'archivio in Storico dice il motivo del blocco e non invita più a crearne uno. |

La copia dell'import si chiama ora `storico-<flusso>-importato-<data>`: prima il nome era nascosto (`.storico-…-import-…`)
e non si poteva scegliere facilmente. Dopo il recupero si usa con «Seleziona archivio storico». Finché il recupero è in
sospeso l'app non apre nessuna delle due cartelle (`archive_busy`). La scelta generica dell'archivio usa ora la stessa
funzione di apertura del flusso, così il controllo è in un punto solo.

Lo stesso rischio c'era in altri punti dell'import, non segnalati dalla review. Mentre la conferma è aperta un altro
programma può approvare una revisione nella copia: con «No», o dopo un'installazione non riuscita, veniva cancellata;
con «Sì» veniva installato un contenuto diverso da quello mostrato. Ora la copia è verificata di nuovo prima di
installarla o di rimuoverla. Se è cambiata resta dov'è, l'archivio del flusso non cambia e la risposta è `import_left`.
Il codice è nuovo negli elenchi delle quattro operazioni, che sono già alla versione 2 e non sono ancora in `integration`.

| Prova | Dove | Con il comportamento precedente |
|---|---|---|
| Recupero con copia invariata e con una revisione in più, dopo un riavvio e alla prima lettura: restano tre e quattro revisioni, e la copia si può scegliere | `analysis_full_commits_by_itself_on_the_flow_archive_and_localonly_never_does` | FAIL se il recupero cancella la copia |
| Revisione scritta nella copia mentre la conferma è aperta, con «Sì» e con «No» | stesso test | FAIL senza la seconda verifica |
| Avviso dopo un import annullato nel selettore, e copia precedente nominata nella conferma | `analysis_full_of_sioc_november_2026_uses_its_own_archive` | non eseguita |
| Testo mostrato dopo il rilascio | `a refusal for an interrupted import leaves none of the data shown` | FAIL |

Nei test la revisione in più arriva sostituendo il database della copia con quello dello stesso archivio dopo un altro
invio approvato. Resta l'intervallo fra la seconda verifica e la rimozione, lo stesso accettato nel core per T-UR-064:
una revisione approvata da un altro programma proprio in quell'istante andrebbe persa. Il recupero non ha questo limite,
perché non rimuove nulla. Una copia può restare anche se Lintra si chiude durante la conferma.

| Comando o ambito, dopo la terza review | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1323 test |
| `cargo test --workspace --locked` e `-p lintra --no-default-features` | PASS, 1272 test predefiniti |
| Desktop: `cargo test --locked`, clippy, fmt | PASS, 203 test |
| Node: test, lint, build | PASS, 317 test |
| Clippy di core con tutte le feature, fmt, workspace, piano unificato, `raw.rs` | PASS |
| `xtask` con i test ignorati | PASS |
| `scripts/tests` con PowerShell 7, senza il disco `/mnt/hdd` | PASS, 109 test |
| Verifiche del contratto: contract, export, parity, lifecycle, paging, progress, detail | PASS |
| Interfaccia vera in Chromium headless | PASS |
| CI remota di questo rework, VM Windows 11 | NOT_RUN |

## Limiti e punti da confermare

- Gli hash dei tre schemi CAD cambiano a versione invariata. Un archivio approvato con un hash precedente non è più
  compatibile. L'autore ha dichiarato il 23 dicembre che nessun archivio CAD contiene invii approvati.
- T-UR-078 in 2026-11: ogni evento deve avere la valutazione iniziale nell'archivio nuovo o nell'invio. È coerente con
  la decisione che chiude tutte le prese in carico il 31/12 e le riapre l'1/1. Un evento non riaperto è un errore.
- `python verify_full_contract.py` fallisce già su `integration`, come scritto nel dossier T-UR-P0.
- VM Windows, probe nativi e build di release riproducibile: NOT_RUN su questo branch.

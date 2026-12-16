# M-FLUSSI: requisiti originali del committente

Testo integrale dei requisiti, consegnato dall'autore nella sessione del
15 dicembre 2026 e riportato qui parola per parola. È la fonte della tabella
di tracciabilità in [M-FLUSSI.md](M-FLUSSI.md). Le decisioni successive
dell'autore sono in fondo, separate dal testo. Dove modificano un criterio, lo
dicono esplicitamente.

---

# Lintra — Requisiti verificabili (milestone "flussi cablati + import GUI")

> Documento da iniettare all'agente insieme a `MASTER_IMPLEMENTATION_PLAN.md`.
> Ogni requisito ha un ID, un criterio di accettazione binario e l'evidenza obbligatoria.
> Se un criterio non si può eseguire, l'esito è **BLOCKED**, mai PASS.

---

## 0. Regole d'ingaggio per l'agente

### 0.1 Definizione di "verificato e disponibile"
L'agente può dichiarare **"VERIFICATO E DISPONIBILE"** solo se **tutte** queste condizioni sono vere:

1. Ogni criterio `R*` e `T*` senza marcatura `[P2]` ha esito **PASS** nel report (§7).
2. Ogni PASS ha un'evidenza **riproducibile**: il comando esatto, l'exit code, il percorso del file di output e il suo SHA-256.
3. Tutte le verifiche sono state eseguite sullo **stesso commit finale**, indicato nel report (`git rev-parse HEAD`), con `git status --porcelain` vuoto.
4. L'agente revisore (diverso da quello che ha implementato, secondo il protocollo a due agenti) ha rieseguito i comandi di §7.3 e ha ottenuto gli stessi esiti.

Qualunque altra situazione va dichiarata come **"NON VERIFICATO"**, con l'elenco dei criteri FAIL/BLOCKED.
Nel report sono vietate formule come "dovrebbe funzionare", "presumibilmente" o "testato indirettamente".

### 0.2 Divieti (anti-falso-positivo)
- **D1** È vietato modificare un risultato atteso (golden file, snapshot, valore in `assert`) per far passare un test. Ogni modifica a un test esistente va elencata nel report, con il diff e la motivazione.
- **D2** È vietato aggiungere `#[ignore]`, `cfg` di esclusione, `skip` o `return` anticipati nei test, e cancellare test esistenti.
- **D3** È vietato riconoscere nel codice di produzione le fixture di test (nomi file, contenuti) per dare loro un trattamento speciale.
- **D4** I risultati attesi delle fixture nuove vanno scritti **prima** di eseguire lo strumento e ricavati a mano dallo schema. È vietato catturare l'output dello strumento e promuoverlo a golden.
- **D5** È vietato dichiarare verificato qualcosa che richiede Windows reale, salvo quanto assunto in R2.1.
- **D6** Il numero di test nel workspace dopo le modifiche deve essere ≥ al numero di prima. Entrambi i numeri vanno riportati.

### 0.3 Lane
Le modifiche alla logica di parsing dello schema o all'importer xlsx (non al solo cablaggio GUI) rientrano in **[LANE-3]** (parser critico) e seguono il gate Lane 3.

### 0.4 Ordine di esecuzione obbligatorio
`F0 Inventario → R1 → R4 → R3 → T* → R2 (regressione installer, per ultima) → Report`

---

## F0. Inventario preliminare (prima di toccare codice)

L'agente produce `.ai_bridge/verification/INVENTORY.md` con:

- **F0.1** L'elenco dei flussi formalizzati presenti (sia negli schemi incorporati sia nella cartella esterna) e, per ciascuno, l'elenco ordinato dei tracciati, con il percorso del file schema. Atteso oggi: **SIOC** e **CAD**.
- **F0.2** Il punto del codice in cui la GUI definisce o carica il **flusso sintetico placeholder** (file:riga).
- **F0.3** I comandi CLI esistenti per validazione (singolo tracciato e full), export e import xlsx, con la sintassi esatta ricavata da `--help`.
- **F0.4** L'elenco **testuale e completo** dei test/controlli previsti dalle task **p8-04** e **p8-07**, copiato da `MASTER_IMPLEMENTATION_PLAN.md` / registro di stato, con un ID per ciascuno (`P804-01…`, `P807-01…`).
- **F0.5** Il profilo CSV, la codifica dei file in ingresso e la gestione dei fine riga stabiliti in `DETAILED_DESIGN.md` (citazione con sezione).
- **F0.6** Il conteggio dei test attuali (`cargo test --workspace -- --list`, numero righe `: test`).

Se un'informazione non esiste nei documenti, va scritta come **LACUNA** e segnalata al committente prima di procedere sul requisito che ne dipende.

---

## R1. Flussi SIOC e CAD cablati nella GUI (localonly e full)

**Contesto:** oggi la GUI valida solo un flusso sintetico placeholder. Devono essere selezionabili e validabili tutti i flussi formalizzati.
**Definizioni:** *localonly* = valida un singolo tracciato del flusso; *full* = valida tutti i tracciati del flusso in sequenza.

| ID | Criterio di accettazione | Evidenza |
|---|---|---|
| R1.1 | L'elenco dei flussi in GUI coincide **esattamente** con l'insieme di F0.1 (oggi: SIOC, CAD). Il flusso placeholder **non** compare nella build di produzione; resta solo nei test. | Test automatico sul livello che alimenta la UI + screenshot |
| R1.2 | Nel codice GUI non ci sono liste di flussi scritte a mano. Si copia lo schema CAD nella cartella esterna come flusso `ZZTEST`: questo compare in GUI **senza ricompilare** ed è validabile. Poi si rimuove e scompare. | Test automatico + `grep` che mostra l'assenza di stringhe `"SIOC"`/`"CAD"` nel codice GUI (fuori dai test) |
| R1.3 | Regola ibrida degli schemi: senza cartella esterna, SIOC e CAD funzionano con gli schemi incorporati; con la cartella esterna presente, vince lo schema esterno (lo si prova con uno schema esterno modificato in un campo, che deve produrre un esito diverso). | 2 test automatici |
| R1.4 | **localonly**: per **ogni** flusso × **ogni** tracciato, si seleziona flusso, modalità localonly, tracciato e file, si avvia la validazione e la schermata Risultati mostra l'esito. | Test per ciascuna combinazione + 1 screenshot per flusso |
| R1.5 | **full**: per ogni flusso, la GUI esegue tutti i tracciati nell'ordine definito dallo schema, ciascuno sul file corrispondente secondo il meccanismo di selezione di `DETAILED_DESIGN.md`. L'ordine di esecuzione è registrato nel log ed è uguale all'ordine dello schema. | Test + estratto del log |
| R1.6 | **full** con un file di tracciato mancante: errore esplicito che nomina il tracciato mancante. Nessun salto silenzioso, nessun esito "0 errori". | Test |
| R1.7 | **Parità GUI ↔ CLI**: per ogni scenario di R1.4/R1.5, l'export JSON prodotto dalla GUI è uguale a quello della CLI sullo stesso input, dopo aver escluso **solo** i campi di metadato (timestamp, durata, percorsi assoluti, versione). I campi esclusi vanno elencati nel report. | Test di confronto |
| R1.8 | **Fixture** (vedi D4), per ogni flusso × tracciato: (a) un file valido → **0** errori; (b) un file per ciascuna classe d'errore supportata dallo schema, almeno: lunghezza record errata, campo obbligatorio vuoto, valore non ammesso in un campo codificato, formato data errato. Ognuno produce **esattamente** l'errore atteso (codice, riga, campo, posizione inizio/fine) e nessun altro. | Fixture versionate in `tests/fixtures/<flusso>/` + file `expected` scritti a mano |
| R1.9 | **full** con un errore in un solo tracciato: l'errore è attribuito al tracciato giusto e gli altri tracciati risultano senza errori. | Test |
| R1.10 | Robustezza: file vuoto, file con fine riga CRLF e LF, file di un altro flusso (CAD validato come SIOC), file con caratteri accentati nella codifica di F0.5. Esito: errori diagnostici o esito corretto, **mai** panic o blocco della GUI. | Test |
| R1.11 | Ogni controllo GUI nuovo è coerente con i mockup esistenti. Se un controllo necessario non è previsto dai mockup, l'agente lo segnala come **LACUNA MOCKUP** invece di inventarlo in silenzio. | Elenco nel report |

---

## R2. Installer — regressione p8-04 / p8-07 (dipendenze calamine)

| ID | Criterio di accettazione | Evidenza |
|---|---|---|
| R2.1 | **ASSUNTO, non da verificare**: l'installer è stato verificato dal committente su Windows 11 dei colleghi al commit `<COMMIT_VERIFICATO_WIN11>` *(da compilare)*. L'agente non dichiara di averlo verificato. | Riga "ASSUNTO" nel report |
| R2.2 | Sul **commit finale**, dopo tutte le altre modifiche, si rieseguono **tutti** i controlli automatici `P804-*` e `P807-*` di F0.4. Ognuno risulta PASS. | Tabella per ID |
| R2.3 | `calamine` è presente in `Cargo.lock` con versione fissata; `cargo build --release --locked` va a buon fine sia per il target Linux sia per il target Windows scelto dal progetto. | Output della build |
| R2.4 | L'eseguibile Windows dipende solo da DLL di sistema: `objdump -p lintra.exe \| grep "DLL Name"` (o equivalente mingw) non mostra DLL esterne non distribuite con l'installer (es. `libgcc_s`, `libwinpthread`). | Output del comando |
| R2.5 | Il binario non contiene riferimenti a percorsi della macchina di sviluppo: `strings` sul .exe, filtrato per `/home/`, `/usr/`, `CachyOS`, non dà risultati riconducibili a risorse a runtime. | Output del comando |
| R2.6 | L'installer contiene il binario del commit finale (la versione/hash incorporata corrisponde) e gli schemi incorporati SIOC e CAD. Il contenuto dell'installer va elencato e confrontato con un manifesto atteso. | Manifesto + diff |
| R2.7 | Se `git diff <COMMIT_VERIFICATO_WIN11>..HEAD` tocca packaging, installer, file dialog o gestione percorsi, il report riporta **"RIVERIFICA MANUALE WIN 11 CONSIGLIATA"** con l'elenco dei file interessati. Il fatto che serva una riverifica non è un FAIL, ma va dichiarato. | Diff stat |

---

## R3. Export dei risultati di validazione (XLSX, CSV, JSON)

"Bontà" degli export significa: completi, coerenti tra loro, conformi al formato e fedeli ai valori originali.

| ID | Criterio di accettazione | Evidenza |
|---|---|---|
| R3.1 | **Equivalenza tra formati**: per lo stesso run, si rileggono i tre export (XLSX con calamine, CSV, JSON) e si normalizzano. Contengono lo stesso insieme di segnalazioni, con gli stessi campi: flusso, tracciato, file, riga, campo, posizione inizio/fine, codice errore, severità, messaggio, valore grezzo. | Test automatico |
| R3.2 | Il numero di segnalazioni in ciascun export è uguale al riepilogo mostrato in GUI e al riepilogo della CLI. | Test |
| R3.3 | **JSON**: è valido (RFC 8259), in UTF-8 ed è conforme a un JSON Schema versionato nel repo. Se il JSON Schema non esiste, l'agente lo crea e da quel momento fa da contratto. | Test di validazione dello schema |
| R3.4 | **CSV**: segue il profilo di F0.5 (non excel-it). In assenza di indicazioni: RFC 4180, header presente, UTF-8. Si testa con valori che contengono separatore, virgolette, a capo e lettere accentate: la rilettura restituisce i valori identici. | Test |
| R3.5 | **XLSX**: (a) calamine lo rilegge senza errori; (b) `soffice --headless --convert-to csv` lo converte senza errori; (c) i codici con aspetto numerico (es. `00123`, `001.1`, nosologici) sono celle **testo**, con gli zeri iniziali intatti; (d) nessuna cella è scritta come formula. | Test + output di soffice |
| R3.6 | **Fedeltà**: il valore grezzo esportato è uguale byte per byte alla sottostringa del record alle posizioni dichiarate (spazi di padding compresi, oppure trim, secondo F0.5). | Test |
| R3.7 | Le segnalazioni della modalità full, in tutti e tre i formati, contengono la colonna tracciato e coprono tutti i tracciati. | Test |
| R3.8 | Con 0 segnalazioni, i tre file sono comunque validi: XLSX con il solo header, CSV con il solo header, JSON con array vuoto. | Test |
| R3.9 | Se la destinazione non è scrivibile, compare un messaggio d'errore chiaro (in GUI e in CLI con exit code ≠ 0), senza panic e senza lasciare un file parziale spacciato per completo. | Test su directory read-only |
| R3.10 | **Parità GUI ↔ CLI**: gli export dalla GUI e dalla CLI sullo stesso input sono equivalenti secondo la regola di R1.7. | Test |
| R3.11 `[P2]` | Il comportamento oltre il limite di righe XLSX (1.048.576) è documentato. | Nota nel report |

---

## R4. Importer xlsx della specifica tracciato, anche da GUI

| ID | Criterio di accettazione | Evidenza |
|---|---|---|
| R4.1 | Dalla GUI l'utente seleziona un .xlsx di specifica, vede l'esito (anteprima/riepilogo dei campi o errori) e conferma. Lo schema viene salvato nella cartella esterna degli schemi. | Test + screenshot |
| R4.2 | **Logica unica**: GUI e CLI chiamano la **stessa** funzione di libreria per l'import, senza parsing duplicato nel codice GUI. | Riferimento file:riga di entrambe le chiamate |
| R4.3 | **Parità**: lo stesso .xlsx importato da GUI e da CLI produce file schema identici byte per byte (o identici dopo una normalizzazione dichiarata). | Test |
| R4.4 | **Round-trip**: se nel repo ci sono gli .xlsx sorgente di SIOC e CAD, importarli produce schemi equivalenti a quelli versionati. Se non ci sono, l'esito è N.A. con motivazione (non PASS). | Test |
| R4.5 | Il flusso importato compare nell'elenco della validazione **senza riavviare l'applicazione** ed è validabile (stessa prova di R1.2). | Test |
| R4.6 | Errori: colonna obbligatoria mancante, posizioni sovrapposte, buchi tra posizioni, lunghezza non numerica, nome campo duplicato, foglio atteso assente, file corrotto, file `.xls` vecchio formato. Per ognuno: messaggio con foglio, riga e colonna del problema, **nessuno schema scritto**, nessun panic, stesso errore della CLI. | 1 fixture + 1 test per caso |
| R4.7 | Importare la specifica di un flusso già esistente richiede una conferma esplicita. Nessuna sovrascrittura silenziosa. Se l'utente annulla, lo schema esistente resta byte per byte invariato. | Test |
| R4.8 | L'import di un file grande non blocca la GUI: l'operazione non gira sul thread UI, oppure è documentato perché non serve. | Riferimento al codice |

---

## R5. Formalizzazione dei flussi rimanenti — FUORI AMBITO

- **R5.1** SIAR, SDO/HOSPICE e COT li formalizza il committente. L'agente **non** crea schemi per questi flussi e non li cita come disponibili.
- **R5.2** La predisposizione è coperta da R1.2 e R4.5: un nuovo schema aggiunto dal committente deve comparire in GUI senza modifiche al codice.

---

## T. Requisiti trasversali

| ID | Criterio di accettazione | Evidenza |
|---|---|---|
| T1 | Passano i quality gate del progetto: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked` senza warning nuovi rispetto a F0, `cargo test --workspace --locked`. | Output completi |
| T2 | Nessun panic in nessuno scenario dei test (eseguiti con `RUST_BACKTRACE=1`; nei log non compare `panicked at`). | grep sui log |
| T3 | La suite di test passa anche su un runner Windows (job CI `windows-latest` o equivalente) sul commit finale. Copre almeno R1.10 e R3.9, più percorsi con spazi e caratteri non ASCII (es. `C:\Users\Niccolò\Documenti\flussi 2027\`). Se il job CI Windows non esiste, l'esito è **BLOCKED**. | Link al run CI |
| T4 | D6 rispettato: numero di test prima e dopo. | Due numeri |
| T5 | La documentazione utente (README o guida) descrive la selezione dei flussi, le modalità localonly/full e l'import xlsx da GUI. | Diff della documentazione |

---

## 7. Report finale obbligatorio

### 7.1 Percorso
`.ai_bridge/verification/RUN-<YYYYMMDD-HHMM>/VERIFICATION_REPORT.md`, con le evidenze nella stessa cartella.

### 7.2 Struttura
1. Commit finale, data, toolchain (`rustc -V`, `cargo -V`), sistema operativo.
2. Tabella: `ID | Esito (PASS/FAIL/BLOCKED/N.A./ASSUNTO) | Comando | Exit code | Evidenza (percorso + SHA-256) | Note`. Contiene **una riga per ogni ID** di questo documento, nessuno omesso.
3. Modifiche ai test esistenti (D1) con diff.
4. Lacune (F0, mockup) e assunzioni.
5. Rischi residui, compreso l'eventuale "RIVERIFICA MANUALE WIN 11 CONSIGLIATA" (R2.7).
6. Verdetto finale: **"VERIFICATO E DISPONIBILE"** oppure **"NON VERIFICATO"**, secondo §0.1.

### 7.3 Riesecuzione del revisore
L'agente revisore riesegue da un worktree pulito sul commit finale almeno: T1, R1.7, R1.8, R3.1, R3.5, R4.3, R2.2. Riporta gli esiti in una sezione separata. Una discrepanza annulla il verdetto.

---

## Assunzioni da confermare (il committente le corregge prima di consegnare il documento)
- **A1** Il flusso placeholder sparisce dalla GUI di produzione e resta solo nei test (R1.1).
- **A2** In full, un tracciato mancante blocca con un errore e non viene saltato (R1.6).
- **A3** Uno schema importato è disponibile senza riavviare l'app (R4.5).
- **A4** Importare un flusso esistente richiede conferma (R4.7).
- **A5** Va compilato `<COMMIT_VERIFICATO_WIN11>` (R2.1, R2.7).

---

# Decisioni dell'autore dopo il testo (15 dicembre 2026)

Le decisioni sono nell'ordine in cui sono state date. Una decisione successiva
prevale su una precedente sullo stesso tema.

## Sul documento e sul F0

| # | Tema | Decisione | Effetto sui criteri |
| --- | --- | --- | --- |
| D-01 | Workflow | Workflow attuale del repository, non `.ai_bridge`. LANE-3 vuol dire: le modifiche al parser o all'importer richiedono l'approvazione dell'autore sul diff | §7.1: report in `docs/verification/m-flussi/`; §0.3 |
| D-02 | A5 | `<COMMIT_VERIFICATO_WIN11>` = `843e7f7` (installer 0.2.0 `1cb9f407`), verificato dall'autore e da un collega sui Windows 11 dei colleghi | R2.1 ASSUNTO; R2.7 |
| D-03 | Schemi incorporati | SIOC e CAD incorporati nel binario, SYNTHETIC solo nei test | R1.1, R1.3, R2.6 |
| D-04 | JSON | JSON = il JSONL canonico, una diagnostica per riga, con un JSON Schema per riga; 0 segnalazioni = JSONL vuoto, non un array; aggiungere `--csv` alla CLI | R3.3, R3.8 («JSON con array vuoto» si legge «JSONL vuoto»), R3.10 |
| D-05 | Import | Import «solo struttura» dall'xlsx, senza regole normative inventate | R4.1–R4.4 |
| D-06 | G-REL 0.2.0 | Rimandato; nessuna distribuzione della 0.2.0 | — |

## Sul blocco M-FLUSSI-02

| # | Tema | Decisione | Effetto sui criteri |
| --- | --- | --- | --- |
| D-07 | CAD e SIOC senza storico | CAD e SIOC si compilano e si validano in LocalOnly e Full anche senza storico approvato, con il motore storico unico. Al primo uso tutti i controlli eseguibili sui dati girano, anche fra record e tracciati. I controlli che richiedono uno storico precedente seguono una semantica di bootstrap esplicita, e il risultato distingue i controlli superati da quelli non applicabili all'inizializzazione. L'operatore approva il periodo come storico iniziale con review, commit e CAS esistenti; validare non approva mai. Dai periodi successivi girano i controlli storici. Il bootstrap non può servire a ignorare uno storico esistente, mancante, incompleto, inaccessibile o non integro. Niente esiti simulati, nessuna regola tolta dagli schemi, decisioni C1, Unknown, Partial e Complete invariate | R1.4, R1.5, R1.8, R1.9: CAD e SIOC passano dal motore storico |
| D-08 | Bootstrap SIOC | Resta la regola di DEC-SIOC-HIST-02-A01: l'inizializzazione è un invio di gennaio vuoto, una volta per organizzazione, indipendentemente dal numero di installazioni. Nessuna eccezione a metà anno. Chi adotta Lintra durante l'anno riceve un archivio storico già validato, lo importa e prosegue dall'ultimo periodo approvato. L'import non fa un nuovo bootstrap e non azzera la continuità | Nuovo requisito: portabilità dell'archivio storico fra installazioni |
| D-09 | Archivio storico | Archivio predefinito per flusso nella cartella dati dell'account (`storico/storico-cad`, `storico/storico-sioc`), risolto in automatico sia in Analisi sia in Storico, con la stessa logica. Niente scelta manuale dell'archivio né inserimento della chiave prima di ogni validazione; i requisiti di sicurezza della chiave restano. Pulsante facoltativo «Seleziona archivio storico», con il dialogo nativo aperto sulla cartella predefinita. L'archivio attivo è visibile. Un archivio mancante, non valido o inaccessibile dà un errore esplicito, mai uno storico vuoto né un bootstrap | Nuovo requisito |
| D-10 | Import dell'archivio | «Importa archivio storico» nella GUI. Verifica integrità, compatibilità, flusso e organizzazione; salva nella cartella predefinita del flusso, per account; chiede conferma prima di sostituire; è disponibile senza riavvio; conserva la continuità senza bootstrap. Archivi e versioni del software si distribuiscono separatamente | Nuovo requisito: portabilità |
| D-11 | Aggiornamento dell'elenco | Elenco caricato all'avvio; nuova lettura delle cartelle quando l'operatore entra in Analisi (non quando apre il selettore); pulsante «Aggiorna elenco»; aggiornamento automatico dopo un import riuscito. Niente watcher, polling, processi in background o dipendenze nuove. Una run in corso tiene lo schema acquisito; l'interfaccia non si blocca | **R1.2** e **R4.5** si leggono così: lo schema aggiunto o tolto compare o scompare dopo l'ingresso in Analisi, «Aggiorna elenco» o l'import, senza ricompilare né riavviare |
| D-12 | Precedenza | Per flusso e versione. Versioni diverse dello stesso flusso convivono fra esterno e incorporato. A parità di flusso e versione vince l'esterno. Di default si propone l'ultima versione, qualunque sia la fonte; le precedenti restano selezionabili. La fonte non prevale mai sulla versione | R1.3 |
| D-13 | Ordine delle versioni | Convenzione `<data normativa>.<etichetta>.<n>`: prima la data (`AAAA-MM` o `AAAA-MM-GG`), poi `n` a parità di etichetta. Se in cima ci sono due versioni con la stessa data ed etichette diverse non c'è un default e sceglie l'operatore. Le versioni fuori convenzione restano elencate ma non sono mai il default. L'import xlsx genera versioni nella convenzione | R1.3, R4 |
| D-14 | Fonti | Solo due fonti logiche, esterna e incorporata. Uno schema importato dalla GUI si salva nella cartella esterna configurata e poi è un esterno come gli altri. Nessuna cartella separata per gli import né un altro livello di precedenza. La cartella esterna deve essere scrivibile dall'operatore; un errore di permessi si segnala esplicitamente, senza ripiegare su un'altra cartella | R4.1, R4.5, R4.7 |

## Sul blocco M-FLUSSI-02 (16 dicembre 2026)

| # | Tema | Decisione | Effetto sui criteri |
| --- | --- | --- | --- |
| D-15 | Full di CAD e SIOC dall'Analisi | Tutto il flusso Full si esegue in Analisi: controlli intra-record, inter-record e storici in un solo percorso sul motore condiviso, con l'archivio del flusso risolto in automatico. Il commit nello storico è automatico, solo quando valgono tutte le condizioni esistenti di idoneità e integrità; restano garanzie transazionali, review e CAS, senza un'approvazione in più dell'operatore. Mai aggiornare lo storico dopo una validazione fallita, incompleta o interrotta. LocalOnly esegue i controlli applicabili e non scrive mai. Nessun rinvio a Storico né nuovi dialoghi di approvazione; Storico serve alla consultazione e alla gestione degli archivi | **Sostituisce** in D-07 «l'operatore approva il periodo… validare non approva mai» per il Full dall'Analisi; R1.4, R1.5, R1.9 |
| D-16 | Verifica dell'organizzazione all'import | Si rifiuta un archivio di un altro flusso o che non supera integrità e compatibilità. Organizzazioni diverse da quelle dell'archivio attuale non sono un rifiuto: si mostrano organizzazioni, periodi e record, si evidenziano le differenze e si chiede conferma. L'archivio sostituito resta come copia recuperabile, mai cancellato; sostituzione atomica; l'archivio importato diventa attivo | D-10 |

## Sul blocco M-FLUSSI-04 (16 dicembre 2026)

| # | Tema | Decisione | Effetto sui criteri |
| --- | --- | --- | --- |
| D-17 | Formato del workbook | Solo il layout regionale dei tracciati SIOC v05 e SDO 20260309: sezioni «n. TRACCIATO …», un tracciato per sezione con ID = numero di sezione (1, 2, 3, 4.1…), riga d'intestazione N, Chiave, Descrizione Campo, LUNGH., POS. INIZ., TIPO, OBB trovata per testo. Ogni altro layout è rifiutato con foglio, riga e colonna | R4.1, R4.6 |
| D-18 | Controlli dello schema importato | Lunghezza del record e posizioni; OBB obbligatorio, FAC e NBB facoltativi (le condizioni NBB non si verificano e lo si dichiara); AN allineato a sinistra con spazi, N allineato a destra con zeri e solo cifre (Indicazioni operative); TIPO D o Data = data valida GGMMAAAA; Chiave X = unicità della chiave nel file del tracciato. Tutto il resto è dichiarato «non verificato» | R4.1, R4.5 |
| D-19 | Nome, versione e collisioni | Codice del flusso e data normativa li scrive l'operatore; versione `<data>.struttura.<n>` con `n` il primo libero. Ammessi anche SIOC e CAD: convivono come altra versione (a parità di data nessun default, D-13). Importare un flusso già presente chiede conferma; il file sostituito resta conservato | R4.7, D-13 |

## Precisazioni dell’autore del 16 dicembre 2026 su D-18

- Nei due layout regionali SIOC e SDO si accettano anche O (obbligatorio) e F (facoltativo). A equivale ad AN in entrambi.
- Se TIPO è vuoto, l’operatore indica il tipo nella schermata di anteprima o nella CLI. Nessuna preselezione, neppure per il campo 4.5 del SIOC v05.
- Limite del file XLSX scelto dall’autore per GUI e CLI il 16 dicembre 2026: 64 MiB. Oltre la soglia l’import si interrompe con un errore esplicito.
- R4.4, decisione dell’autore del 16 dicembre 2026. Il round-trip XLSX CAD è N.A. nel repository attuale. Il documento CAD disponibile è il PDF `schemas/xlsx/2025-05-14_FLUSSO_ADI.pdf`, senza allegati XLSX. Il confronto delle coordinate del PDF con il profilo CAD è una prova separata.

## Sul blocco M-FLUSSI-05 (16 dicembre 2026)

| # | Tema | Decisione | Effetto sui criteri |
| --- | --- | --- | --- |
| D-20 | Campi di R3.1 | Gli export restano quelli di DET A.2 (14 colonne, uguali in CLI e GUI). «File» si legge come tracciato: un file per tracciato, il percorso non entra nei report. La severità non esiste: tutto ciò che finisce nel report è un errore ed è contrassegnato come tale dal report stesso (`errors.jsonl`, foglio «Errori», CSV degli errori) | R3.1 |
| D-21 | Full di CAD dalla CLI | `history preview` della CLI si estende ai profili con snapshot (CAD) usando lo stesso servizio del core della GUI, in sola anteprima, senza commit. Serve alla parità GUI↔CLI anche per il Full di CAD | R1.7, R3.10 |

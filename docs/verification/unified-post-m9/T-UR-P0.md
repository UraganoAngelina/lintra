# T-UR: correzioni della ultrareview

Stato al 29 dicembre 2026: branch `work/T-UR-P0`, creato da `integration` (`450d931`), lo snapshot
revisionato. Non ancora in review, non pubblicato. Il nome del file viene dal primo blocco, le P0.

Fonte: le 232 task di `TASK_INDEX.md` nella cartella `remediation` della ultrareview, da T-UR-001 a
T-UR-232 (13 P0, 60 P1, 65 P2, 94 P3). L'audit di Codex è concluso (44 unità su 44) e l'indice è definitivo.
Il commit `32473e5` cita F-UR-148 e F-UR-149 perché precede le schede T-UR-135 e T-UR-136. L'autore ha
autorizzato lo sviluppo e un solo handoff finale; merge e push restano da autorizzare.

## Task e commit

La colonna centrale è il titolo della scheda. Il comportamento dopo la correzione è nel corpo dei
commit; per le P0 e per quelle dalla 130 in poi è anche nelle tabelle successive.

| Task | Priorità | Che cosa chiede la scheda | Commit |
|---|---|---|---|
| T-UR-001 | P2 | Rendere esplicito il rifiuto BOM nella CLI | `ddfe562` |
| T-UR-002 | P1 | Rifiutare sorgenti FIFO senza bloccare la validazione | `dd1f1a9` |
| T-UR-003 | P1 | Conservare il contesto determinante nelle diagnostiche di presenza condizionale | `fb99a9e` |
| T-UR-004 | P2 | Verificare la coerenza del digest nelle constraint reference dell'API pubblica | `896e60c` |
| T-UR-005 | P0 | Correggere la completezza LocalOnly in assenza del parametro namespace | `5726a81` |
| T-UR-006 | P1 | Consentire un audit Full coerente con binding namespace opzionale assente | `a496efd` |
| T-UR-007 | P1 | Rifiutare summary validi con una violazione reference definitiva incompatibile | `8bb69a9` |
| T-UR-008 | P1 | Rifiutare max_errors=0 prima dell'I/O nel preflight risorse | `ae16ce6` |
| T-UR-009 | P1 | Preservare la categoria Report per i guasti del sink nei duplicati Full | `f1855d0` |
| T-UR-010 | P1 | Limitare la memoria dei diagnostici differiti durante la PASS2 SIOC | `53ea3f3` |
| T-UR-011 | P0 | Impedire Full senza produttore cross-run per profili storici obbligatori | `de19bd8` |
| T-UR-012 | P1 | Rifiutare audit cross-run Full strutturalmente incompleti o contraddittori | `02956e7` |
| T-UR-013 | P1 | Rifiutare espressioni e derivati privi delle capability obbligatorie | `d5ebce4`, `b092b33` |
| T-UR-014 | P2 | Validare gli identificatori delle condizioni nominate | `68eb3c0` |
| T-UR-015 | P1 | Imporre la grammatica a oggetti nel caricamento degli schemi raw JSON | `ebdc2b1` |
| T-UR-016 | P1 | Rifiutare domini stringa vuoti e valori vuoti in compilazione | `99f24b4` |
| T-UR-017 | P1 | Rendere fallibile e limitata l'espansione delle condizioni nominate | `f60c5e0` |
| T-UR-018 | P0 | Impedire la falsa completezza del controllo di inattività senza valutazioni B1 | `e8cbeeb` |
| T-UR-019 | P1 | Verificare i placeholder dei diagnostici join nelle regole temporali | `87228ed`, `10c8173` |
| T-UR-020 | P1 | Rifiutare la policy Unknown per assenza accertata nelle join esplicite obbligatorie | `19716db` |
| T-UR-021 | P2 | Risolvere i membri reali del gruppo compatibile per gli schemi binding-only | `68eb3c0` |
| T-UR-022 | P1 | Garantire coerenza tra scope snapshot, namespace e rilettura della fonte storica | `a07060b` |
| T-UR-023 | P1 | Consentire il fallback dello schema incorporato quando la chiave manca nel bundle esterno valido | `73436e8` |
| T-UR-024 | P2 | Rifiutare le date impossibili nella selezione della versione predefinita | `b0abb54` |
| T-UR-025 | P2 | Imporre la struttura a oggetto per il manifest del bundle | `11b1655` |
| T-UR-026 | P1 | Rifiutare il fallback GUI per lo schema dichiarato ma mancante nel manifest esterno | `db3958b` |
| T-UR-027 | P2 | Rifiutare dichiarazioni di compatibilità duplicate prima delle letture secondarie | `68eb3c0` |
| T-UR-028 | P2 | Rifiutare una review XLSX con digest strutturalmente invalido | `68eb3c0` |
| T-UR-029 | P2 | Rifiutare collegamenti pendenti durante la risoluzione dello schema esterno | `11b1655` |
| T-UR-030 | P0 | Riconoscere il manifest comune con root equivalenti e impedire la sua sovrascrittura | `8c90201` |
| T-UR-031 | P1 | Rifiutare sorgenti schema FIFO prima della lettura bloccante | `73436e8` |
| T-UR-032 | P1 | Impedire la perdita silenziosa delle sezioni XLSX disallineate | `33d3548` |
| T-UR-033 | P2 | Consentire la scelta dei tipi XLSX con anteprime estese entro il limite IPC | `1774868` |
| T-UR-034 | P1 | Allocare la prima versione strutturale con percorso effettivamente libero | `33d3548` |
| T-UR-035 | P2 | Gestire l’ultimo byte u32 rappresentabile nell’import strutturale | `1774868` |
| T-UR-036 | P2 | Rifiutare i workbook FIFO prima dell’apertura bloccante | `9cf4579` |
| T-UR-037 | P2 | Verificare la coppia esterna prima della pubblicazione strutturale CLI | `9cf4579` |
| T-UR-038 | P1 | Consentire la pubblicazione verso cataloghi esterni adiacenti e scrivibili ammessi | `33d3548` |
| T-UR-039 | P1 | Conservare l’evidenza fisica di un campo correlato Missing nei diagnostici cross-record | `f036106` |
| T-UR-040 | P1 | Includere la data sorgente determinante nei diagnostici temporali Full | `92bf93b` |
| T-UR-041 | P0 | Qualificare con gli esiti PASS1 gli operandi di correlazione C/D dell’inattività | `aafad3e` |
| T-UR-042 | P1 | Impedire binding namespace definitivo con membership reference non definitiva sul campo stesso | `6b9407c` |
| T-UR-043 | P1 | Propagare l’annullamento dell’audit storico come cancellazione CLI | `a4a3319` |
| T-UR-044 | P1 | Vincolare l’audit committed all’inventario della revisione archiviata | `a4a3319` |
| T-UR-045 | P2 | Rifiutare SystemTime fuori intervallo nell’attestazione C1 | `f76e773` |
| T-UR-046 | P1 | Ricostruire il replay esatto sulla frontiera originale dell’audit storico | `a4a3319` |
| T-UR-047 | P1 | Riportare il rifiuto dell’invariante storico come violazione normativa | `a4a3319` |
| T-UR-048 | P0 | Impedire replay storico con submission ID associato a un altro periodo | `67f1a95` |
| T-UR-049 | P1 | Verificare base e cancellazione prima di restituire preview snapshot dopo i callback | `a4a3319` |
| T-UR-050 | P1 | Vincolare --review al profilo realmente risolto prima degli input | `a4a3319` |
| T-UR-051 | P0 | Preservare il vincolo di namespace dell’attestazione C1 creata dal core | `06c5955` |
| T-UR-052 | P0 | Impedire che un indice storico incompleto azzeri l’invariante di riassegnazione | `55527f4` |
| T-UR-053 | P1 | Non offrire approvazione Full se la chiave di una traccia presente è inconclusiva | `f1edb17` |
| T-UR-054 | P1 | Trattare componente secondaria Missing dell’identità storica come input normativamente invalido | `9d32fe5` |
| T-UR-055 | P0 | Vincolare la preview alla generazione utilizzata per la verifica normativa cross-run | `3984993` |
| T-UR-056 | P1 | Validare il dominio persistibile dei timestamp UTC | `4d4184f` |
| T-UR-057 | P0 | Richiedere prova storica iniziale anche per modalità cross-run strict | `1ea277d` |
| T-UR-058 | P1 | Allineare il controllo dei conteggi storici al piano compilato di audit | `b1aab95` |
| T-UR-059 | P1 | Rifiutare replay SIOC nello stesso periodo se la sorgente approvata è cambiata | `b1aab95` |
| T-UR-060 | P1 | Rilevare lacune nella sequenza delle revisioni durante la ricerca di un’approvazione | `9d32fe5` |
| T-UR-061 | P1 | Verificare l’inventario di identità nel Draft pubblico audit-only | `9d32fe5` |
| T-UR-062 | P1 | Vincolare l’approvazione pubblica history.existence alla qualificazione storica obbligatoria | `9d32fe5` |
| T-UR-063 | P2 | Applicare la validazione della label submission già nel preflight | `f76e773` |
| T-UR-064 | P0 | Limitare il cleanup di backup e restore agli artefatti effettivamente creati dall’operazione | `fc45b8f` |
| T-UR-065 | P0 | Preservare i lock POSIX SQLite durante apertura e chiusura degli adapter | `fc45b8f` |
| T-UR-066 | P1 | Verificare la coerenza del metadato submission con la provenienza autenticata | `8aff25a` |
| T-UR-067 | P1 | Rifiutare provenienza e record incompatibili prima di pubblicare uno snapshot | `8aff25a` |
| T-UR-068 | P1 | Validare la coerenza tra formato SQLite, struttura obbligatoria e inventario storico | `8aff25a` |
| T-UR-069 | P1 | Far rispettare la coerenza della generazione in lettura, transazione e risoluzione del commit | `8aff25a` |
| T-UR-070 | P2 | Conservare la classificazione StorageBusy nelle letture SQLite | `0b3320a` |
| T-UR-071 | P1 | Verificare i risultati del lookup storico before rispetto all'identità autenticata | `8aff25a` |
| T-UR-072 | P2 | Leggere una vista coerente dello storico durante la verifica di integrità | `0b3320a` |
| T-UR-073 | P2 | Legare la versione della prova di backup alla copia effettivamente verificata | `0b3320a` |
| T-UR-074 | P2 | Classificare fuori intervallo la revisione richiesta nel lookup before | `0b3320a` |
| T-UR-075 | P1 | Rendere esplicito il fallimento di cleanup delle copie non verificate | `8aff25a` |
| T-UR-076 | P3 | Terminare e raccogliere i processi di prova della contesa anche in errore | `87f2276` |
| T-UR-077 | P0 | Conservare le regole normative T70 nel profilo operativo CAD composto | `e820057` |
| T-UR-078 | P1 | Verificare il requisito iniziale CAD per ogni evento con B1 vuoto | `89fb56d` |
| T-UR-079 | P1 | Usare il codice diagnostico CAD prescritto per D senza accesso C | `89fb56d` |
| T-UR-080 | P1 | Classificare come violazione normativa il progressivo CAD duplicato nello stesso evento | `89fb56d` |
| T-UR-081 | P1 | Escludere dai testimoni storici CAD le righe con PK duplicata invalida | `89fb56d` |
| T-UR-082 | P2 | Completare la matrice di prova SIOC per gli errori di tipo supportati | `eb10503` |
| T-UR-083 | P2 | Rendere riproducibili le summary e il manifest dell'oracolo SIOC referenziale | `eb10503` |
| T-UR-084 | P1 | Proteggere gli antenati Unix degli archivi da sostituzioni di altri account | `f11ded1` |
| T-UR-085 | P1 | Impedire che le impostazioni desktop sovrascrivano la chiave | `551e759` |
| T-UR-086 | P2 | Applicare i controlli di percorso originale all’importazione degli archivi | `2f6e557` |
| T-UR-087 | P2 | Verificare la coerenza interna dell’audit delle sorgenti reference prima della pubblicazione | `a4257fe` |
| T-UR-088 | P3 | Rendere riconoscibile nella CLI il rifiuto di una reference tree non attendibile | `875e226` |
| T-UR-089 | P1 | Vincolare il consenso di sovrascrittura a ogni destinazione confermata | `ee6466c` |
| T-UR-090 | P1 | Classificare la destinazione effettiva di staging e pubblicazione CLI | `a8451a8` |
| T-UR-091 | P2 | Riportare nella receipt ogni errore di cleanup dei file in pubblicazione | `c53e065` |
| T-UR-092 | P2 | Rifiutare diagnostiche JSONL con proprietà obbligatorie nullable mancanti | `057cb56` |
| T-UR-093 | P2 | Gestire errori I/O durante la scrittura temporanea XLSX | `057cb56` |
| T-UR-094 | P2 | Preservare i valori UTF-8 originali nei report esportati | `057cb56` |
| T-UR-095 | P3 | Allineare lo schema JSONL al codice tecnico riservato | `b4e8319` |
| T-UR-096 | P3 | Validare rigorosamente i tipi degli stati IPC nel client | `205029d` |
| T-UR-097 | P3 | Validare i DTO di importazione XLSX prima degli effetti sullo stato | `205029d` |
| T-UR-098 | P3 | Riconciliare la copertura dichiarata del test IPC con il registro corrente | `205029d` |
| T-UR-099 | P2 | Riconnettere il frontend al job ordinario dopo reload | `6131cfb` |
| T-UR-100 | P2 | Classificare correttamente la cancellazione storica dopo ingresso nel validatore | `08d0d27` |
| T-UR-101 | P2 | Mostrare gli effetti effettivi della riconciliazione del commit automatico | `6131cfb` |
| T-UR-102 | P2 | Unificare l’indicazione di attualità del report fra Storico e Analisi | `6131cfb` |
| T-UR-103 | P2 | Preservare il collegamento al commit automatico al cambio sezione | `6131cfb` |
| T-UR-104 | P3 | Riconciliare la conferma D09 con lo stato autorevole | `205029d` |
| T-UR-105 | P3 | Chiudere il gate budget dopo cancel prima dell’ingresso worker | `205029d` |
| T-UR-106 | P3 | Aggiornare il banco lifecycle nativo alla root spool applicativa | `40fc099` |
| T-UR-107 | P2 | Recuperare il refresh del catalogo al rientro in Analisi durante una run | `6131cfb` |
| T-UR-108 | P2 | Mantenere reattiva la finestra durante il refresh del catalogo | `2addc83` |
| T-UR-109 | P3 | Associare l’esito di refresh alla selezione valutata | `205029d` |
| T-UR-110 | P3 | Distinguere il primo errore di catalogo da una rilettura fallita | `205029d` |
| T-UR-111 | P1 | Applicare il limite di minimizzazione anche alle anteprime della griglia | `ab16422` |
| T-UR-112 | P2 | Rilasciare il report precedente dopo la pubblicazione del successivo | `08d0d27` |
| T-UR-113 | P2 | Ripristinare il salvataggio dopo un errore di avvio dell’export | `08d0d27` |
| T-UR-114 | P2 | Rappresentare l’esito incerto quando il worker di export si arresta | `08d0d27` |
| T-UR-115 | P1 | Rendere consultabili a pagine i controlli di una validazione Full | `42391a6` |
| T-UR-116 | P2 | Consentire il recupero del dominio reference dopo un errore di polling | `3f95aff` |
| T-UR-117 | P2 | Mantenere una sola finestra di testo per il dettaglio | `3f95aff` |
| T-UR-118 | P2 | Indicare separatamente il formato del report e del riepilogo nell’export | `3f95aff` |
| T-UR-119 | P1 | Associare il backup all’archivio mostrato in Storico | `28e105f` |
| T-UR-120 | P1 | Ripristinare la disponibilità dell’archivio dopo un import interrotto | `28e105f` |
| T-UR-121 | P2 | Mostrare separatamente l’esito dell’import e lo stato dell’archivio | `28e105f` |
| T-UR-122 | P1 | Rendere visibile l’errore nel salvataggio della scelta di archivio | `28e105f` |
| T-UR-123 | P2 | Mostrare l’avviso quando il ricaricamento iniziale della chiave fallisce | `28e105f` |
| T-UR-124 | P1 | Riconciliare la prima run storica dopo una risposta di avvio persa | `28e105f` |
| T-UR-125 | P2 | Pubblicare una decisione storica coerente con la fase terminale | `28e105f` |
| T-UR-126 | P1 | Conservare la consultabilità delle revisioni con identificativi CLI più lunghi | `28e105f` |
| T-UR-127 | P2 | Allineare il riepilogo di import ai limiti verificati prima dell’attivazione | `28e105f` |
| T-UR-128 | P2 | Indicare nel dialogo C1 la durata effettiva dell’attestazione | `28e105f` |
| T-UR-129 | P2 | Etichettare correttamente la data mostrata nella tabella delle revisioni | `28e105f` |
| T-UR-130 | P2 | Correggere la provenienza del CAD83 nel pannello Informazioni | `27ae18b` |
| T-UR-131 | P2 | Rendere visibile in Analisi l’occupazione dello slot da Storico | `bfd3363` |
| T-UR-132 | P3 | Ripetere la lettura del report alla riapertura di Informazioni | `bfd3363` |
| T-UR-133 | P3 | Garantire il contrasto dei pulsanti primari disabilitati | `943a8d8` |
| T-UR-134 | P3 | Verificare la destinazione effettiva dei probe nativi di tastiera | `540ece4` |
| T-UR-135 | P3 | Verificare il basename decodificato nel summary multitraccia | `32473e5`, completato dal commit `test(T-UR-135)` |
| T-UR-136 | P3 | Distinguere bundle_version: null da una chiave assente nel test del writer | `32473e5` |
| T-UR-137 | P3 | Verificare l’esito in Risultati per tutte le combinazioni M-FLUSSI | `9752262` |
| T-UR-138 | P3 | Verificare separatamente il mancato invio delle richieste non valide | `f7a1cf2` |
| T-UR-139 | P3 | Isolare la regola verificata nelle asserzioni negative del decoder TypeScript | `d309da1` |
| T-UR-140 | P3 | Verificare quantità e ordine delle voci nel markup di navigazione | `81e9839` |
| T-UR-141 | P3 | Isolare i file intermedi del benchmark SQLite | `1d66fc2` |
| T-UR-142 | P3 | Attribuire il piano SQLite alla query cronometrata | `1d66fc2` |
| T-UR-143 | P3 | Raccogliere la riapertura SQLite anche al timeout esterno | `39e8aec` |
| T-UR-144 | P3 | Verificare la matrice SQLite della qualifica richiesta | `1d66fc2`, `39e8aec` |
| T-UR-145 | P2 | Coprire la validazione di un file CAD come SIOC richiesta da R1.10 | `0620049` |
| T-UR-146 | P2 | Aggiungere alla matrice CAD la violazione reference supportata | `0620049` |
| T-UR-147 | P3 | Testare la compatibilità del binding fra due membri validi | `fe19530` |
| T-UR-148 | P3 | Isolare la prova del controllo ricorsivo delle chiavi del manifest | `fe19530` |
| T-UR-149 | P2 | Esercitare entrambe le permutazioni delle iniziali in HX05 | `313dfce` |
| T-UR-150 | P3 | Verificare l’assenza del documento sintetico nella prova HX18 | `313dfce` |
| T-UR-151 | P3 | Rendere le fixture storiche indipendenti da target locale | `3539ccb`, `a8a0ee6` |
| T-UR-152 | P3 | Impostare permessi deterministici per le fixture reference Unix | `3539ccb` |
| T-UR-153 | P3 | Confrontare il totale e i conteggi della CLI con gli export | `554baeb` |
| T-UR-154 | P3 | Verificare il valore grezzo per le diagnostiche posizionate dell’export | `554baeb` |
| T-UR-155 | P3 | Confrontare le tracce attese Full in CSV e XLSX | `554baeb` |
| T-UR-156 | P2 | Attribuire la prova R3.9 al rifiuto di scrittura | `554baeb` |
| T-UR-157 | P3 | Distinguere il vecchio XLS dal workbook XLSX corrotto nella prova R4.6 | `7183156` |
| T-UR-158 | P3 | Rendere deterministica la classificazione delle fixture di export Linux | `7183156` |
| T-UR-159 | P3 | Raccogliere il processo figlio anche quando la prova SIGINT fallisce | `554baeb` |
| T-UR-160 | P3 | Verificare presenza e valore dei digest nell’inventario CLI | `7183156` |
| T-UR-161 | P3 | Far osservare al test Full l’arresto al primo errore del sink | `f7fbbe2` |
| T-UR-162 | P3 | Far osservare ai probe lo spool della radice dati dell’account | `c867bb1` |
| T-UR-163 | P3 | Verificare lo schema usato dalla prova nativa di stress | `c867bb1` |
| T-UR-164 | P3 | Isolare temporanei e processi di ogni esecuzione del probe Windows | `c867bb1` |
| T-UR-165 | P3 | Allineare l’inventario della campagna IPC alle operazioni del dispatcher | `4379043` |
| T-UR-166 | P3 | Osservare l’ordine effettivo dei tracciati CAD e SIOC nella prova R1.5 | `4379043` |
| T-UR-167 | P3 | Verificare i quattro file per ogni approvazione automatica | `4379043` |
| T-UR-168 | P3 | Legare alla build dichiarata gli artefatti della scorecard Full | `c867bb1` |
| T-UR-169 | P3 | Verificare la completezza delle ricevute native Windows importate dalla scorecard | `c867bb1` |
| T-UR-170 | P3 | Limitare l’attesa del probe M-FLUSSI durante la cattura | `4379043` |
| T-UR-171 | P1 | Evitare letture bloccanti della configurazione budget CLI | `4deb632` |
| T-UR-172 | P2 | Preservare l’uscita tecnica della CLI quando stderr non è scrivibile | `4deb632` |
| T-UR-173 | P2 | Contare gli output della CLI già pubblicati dopo un errore | `4deb632` |
| T-UR-174 | P2 | Controllare i parametri Full prima delle letture del budget CLI | `4deb632` |
| T-UR-175 | P3 | Mostrare l’annullamento della CLI anche durante il preflight del budget | `4deb632` |
| T-UR-176 | P2 | Classificare come interruzione la fine del flusso durante una risposta incompleta | `4deb632` |
| T-UR-177 | P3 | Confrontare anche il tipo JSON nella sonda di regressione CLI | `1d1b511` |
| T-UR-178 | P3 | Registrare il risultato reale di ogni confronto nella ricevuta CLI | `1d1b511` |
| T-UR-179 | P3 | Applicare le scadenze a tutte le attese del banco di regressione CLI | `1d1b511` |
| T-UR-180 | P2 | Rifiutare la review CAD prima di un’apertura che modifica l’archivio | `85e3c17` |
| T-UR-181 | P2 | Preservare l’esito storico terminale durante la finalizzazione dei report | `85e3c17` |
| T-UR-182 | P2 | Rifiutare la coincidenza tra tracciato storico e file dati del bundle | `85e3c17` |
| T-UR-183 | P2 | Restituire un errore tecnico quando il prompt TIPO non è scrivibile | `4deb632`, prova in `85e3c17` |
| T-UR-184 | P3 | Usare un binario di collaudo compatibile nel dry-run di aggiornamento schemi | `5bce914` |
| T-UR-185 | P3 | Verificare sempre le proprietà dichiarate dal dry-run schemi | `5bce914` |
| T-UR-186 | P3 | Proteggere gli input del probe README dalla destinazione delle evidenze | `5bce914` |
| T-UR-187 | P3 | Attribuire alle build da archivio soltanto la provenienza dei sorgenti Lintra | `8f608d1` |
| T-UR-188 | P3 | Scrivere il profilo CAD operativo con terminatori riproducibili | `5bce914` |
| T-UR-189 | P2 | Descrivere il contenuto effettivo del bundle nelle release CLI | `d8a0819` |
| T-UR-190 | P3 | Predisporre NTFS per la qualifica SQLite Windows | `a7c4ff7` |
| T-UR-191 | P3 | Richiedere una motivazione testuale nel registro eccezioni | `a7c4ff7` |
| T-UR-192 | P3 | Verificare la provenienza del piano con i byte originali anche nei checkout CRLF | `a7c4ff7` |
| T-UR-193 | P2 | Attribuire R2.2 agli ZIP effettivamente verificati | `5a09a68` |
| T-UR-194 | P3 | Rendere obbligatorie le verifiche di esito degli smoke desktop | `f4ec430`, spike in `e8d2201` |
| T-UR-195 | P3 | Preservare i profili runtime già salvati | `f4ec430`, probe Node in `e8d2201` |
| T-UR-196 | P3 | Proteggere lo ZIP di input dalla scrittura della ricevuta | `f4ec430` |
| T-UR-197 | P3 | Registrare la provenienza effettiva delle build desktop locali | `f4ec430` |
| T-UR-198 | P2 | Limitare la cattura Hyprland alla finestra sintetica | `e8d2201` |
| T-UR-199 | P3 | Salvare solo la finestra sintetica nel probe Windows P1-02 | `e8d2201` |
| T-UR-200 | P3 | Includere i file nascosti nei manifest di invarianza Program Files | `e8d2201` |
| T-UR-201 | P2 | Rigenerare il modello schema preservando il formato 3 | `5981112` |
| T-UR-202 | P3 | Rifiutare i trace già avviati nella reference progresso | `43bde15` |
| T-UR-203 | P3 | Applicare il lease della reference progresso al contesto proprietario | `43bde15` |
| T-UR-204 | P3 | Serializzare i percorsi dei manifest con separatori portabili | `43bde15` |
| T-UR-205 | P3 | Preservare i byte approvati nella rigenerazione SIOC .1 | `43bde15` |
| T-UR-206 | P3 | Rendere ripetibile il controllo di provenienza dei generatori IPC | `43bde15` |
| T-UR-207 | P3 | Confinare la pulizia iniziale dei banchi Windows | `16fd56c` |
| T-UR-208 | P3 | Propagare l’esito di MF07 e verificare il ripristino | `16fd56c` |
| T-UR-209 | P3 | Verificare la raccolta delle evidenze dei runner Windows | `16fd56c` |
| T-UR-210 | P3 | Richiedere un riscontro esplicito del diniego tra account | `edbb98c` |
| T-UR-211 | P3 | Rendere obbligatorie le asserzioni dell’oracolo export | `59acd96` |
| T-UR-212 | P3 | Verificare il framing canonico JSONL nell’oracolo export | `59acd96` |
| T-UR-213 | P2 | Attribuire le prove JSON Schema e LibreOffice al candidato finale | nel commit che registra le schede 210…213 |
| T-UR-214 | P3 | Confrontare i link di Hallmark pagina per pagina | `e8d0734` |
| T-UR-215 | P3 | Dare a ogni route il proprio file di cattura | `e8d0734` |
| T-UR-216 | P3 | Confrontare solo le catture del tentativo corrente | `e8d0734` |
| T-UR-217 | P3 | Restituire lo stile inline dopo la misura del contrasto | `e8d0734` |
| T-UR-218 | P3 | Leggere il credito delle foto anche nei componenti | `e8d0734` |
| T-UR-219 | P3 | Accettare i temi con CRLF | `e8d0734` |
| T-UR-220 | P3 | Annunciare i percorsi scritti davvero da ui-ux-pro-max | `9112f7b` |
| T-UR-221 | P3 | Attribuire ogni sessione U-REL-02 ad account, fase e binario | `d78b6be` |
| T-UR-222 | P3 | Attribuire ogni fotografia U-REL-02 alla sua fase | `d78b6be` |
| T-UR-223 | P3 | Controllare la ricevuta di disinstallazione U-REL-02 | `d78b6be` |
| T-UR-224 | P3 | Fermare le campagne U-PERF-02 su un manifest diverso | `d78b6be` |
| T-UR-225 | P3 | Richiedere l'inventario Full completo nell'oracolo U-UI-02 | `d78b6be` |
| T-UR-226 | P3 | Registrare l'esito di ogni comando nei runner Windows | `d78b6be` |
| T-UR-227 | P3 | Attribuire il riepilogo Full Windows ai job verificati | `6af22b5` |
| T-UR-228 | P3 | Controllare entrambi i percorsi nelle rinomine dei gate documentali | `6af22b5` |
| T-UR-229 | P3 | Vincolare le repliche T-MIG al checkout previsto | `6af22b5` |
| T-UR-230 | P3 | Vincolare il confronto prestazionale P7-08 agli stessi input | `6af22b5` |
| T-UR-231 | P3 | Precisare nel dossier P9-06 quali passi furono replicati localmente | `6af22b5` |
| T-UR-232 | P3 | Attribuire correttamente le eccezioni CI nel dossier G-MIG-8 | `80303d1` |

La scheda T-UR-137 ha ricevuto dopo la chiusura l'alias F-UR-233, sui banchi installati MF05: è corretto in
`edbb98c`. La scheda T-UR-111 ha ricevuto dopo la chiusura l'alias F-UR-220, sulla reference Python del paging: è
corretto in `43bde15`.

### Comportamento, P0

| Task | Commit | Comportamento dopo la correzione |
|---|---|---|
| T-UR-005 | `5726a81` | Senza il parametro del namespace, il controllo saltato si conta su ogni record, anche di lunghezza errata o con il campo non valido |
| T-UR-011 | `de19bd8` | Un piano con `cross_run_validation` non parte senza il produttore dell'evidenza (`InvalidPlan`) |
| T-UR-018 | `e8cbeeb` | Il compilatore rifiuta uno schema in cui una valutazione mancante non è Unknown |
| T-UR-041 | `aafad3e` | I campi di correlazione delle prestazioni e degli accessi valgono solo se PASS1 li ha qualificati |
| T-UR-048 | `67f1a95` | Un ID di invio già approvato non si riusa con periodo, schema o hash diversi |
| T-UR-051 | `06c5955` | Un'attestazione di origine vale solo per l'entità elencata |
| T-UR-055 | `3984993` | Evidenza storica e candidato devono poggiare sulla stessa generazione, altrimenti `GenerationConflict` |
| T-UR-057 | `1ea277d` | Fuori da gennaio, senza una base approvata del flusso, le chiavi strette sono Unknown |
| T-UR-077 | `e820057` | Il CAD operativo applica le due regole T70 sulla posizione 60 del campo 2.22 |
| T-UR-030 | `8c90201` | Il manifest accanto alle radici si trova con qualunque grafia dei percorsi: è verificato e non è sovrascrivibile |
| T-UR-052 | `55527f4` | Ogni ricerca confronta `latest` con `records`; se non concordano l'errore è `CorruptStorage` |
| T-UR-064, T-UR-065 | `fc45b8f` | Backup e restore rimuovono solo ciò che hanno creato; su Unix aprire o chiudere un adapter non libera più i lock SQLite del processo |

T-UR-064 e T-UR-065 sono in un solo commit perché riscrivono la stessa funzione di
`file_security.rs`.

### Comportamento, T-UR-130 e successive

| Task | Comportamento dopo la correzione |
|---|---|
| T-UR-130 | Informazioni dice che CAD83 è incorporato e che un bundle esterno con lo stesso flusso e la stessa versione ha la precedenza; un test lo confronta con il catalogo reale |
| T-UR-131 | Con una run dello storico in corso o in attesa di decisione, «Avvia analisi» non è disponibile e il testo dice dove concluderla; un `IPC_BUSY` ha un messaggio suo |
| T-UR-132 | Dopo una lettura fallita, rientrare in Informazioni rilegge la provenienza anche arrivando da Risultati |
| T-UR-133 | I pulsanti non disponibili usano una coppia di colori piena, almeno 4,5:1 nei due temi, senza opacità |
| T-UR-134 | I probe nativi contano i Tab da una sola tabella, controllata contro i componenti veri, e falliscono se il controllo a fuoco non è quello atteso |
| T-UR-135 | Il test decodifica il JSON e controlla i nomi delle due tracce prima di cercare percorsi; un caso Linux usa una cartella non UTF-8 |
| T-UR-136 | `bundle_version` deve essere presente e null: una chiave assente fa fallire il test |
| T-UR-137 | La prova GUI apre Risultati dopo ognuna delle otto run LocalOnly, attende la risposta di Rust per quella run e confronta esito, ambito, record e diagnostiche con una tabella scritta a mano |
| T-UR-138 | Il trasporto finto conta gli invii e l'asserzione è fuori: un invio inatteso non passa più per un rifiuto locale. Corretto anche in `history-read.test.mjs`, che la scheda non cita |
| T-UR-139 | Ogni risposta malformata è completa e ha un solo difetto, accanto alla stessa risposta senza difetto, che è accettata |
| T-UR-140 | Le voci del menu si leggono una a una: quattro, in ordine; mancante, doppia o spostata fa fallire il test |
| T-UR-141 | Il benchmark SQLite tiene le parti intermedie in una directory propria del run: accanto all'output non scrive né cancella altro |
| T-UR-142 | Il report contiene l'istruzione cronometrata e il suo piano, che deve arrivare per indice a `snapshots`, `records` e `latest`. L'istruzione sta in `occurrence.sql`, lo stesso file che usa l'adapter. Il confronto sul solo indice resta a parte |
| T-UR-143 | Il processo principale avvia anche la riapertura e possiede la directory: un timeout fa fallire la misura, termina il processo e rimuove i file |
| T-UR-144 | Solo `--smoke` riduce la matrice. Una qualifica senza ottimizzazione è rifiutata, il report riporta il livello applicato da Cargo e `qualify_sqlite.py` rifiuta volumi mancanti o misure incomplete |
| T-UR-145 | Un file CAD A validato come SIOC 1 dà un solo `E_RECORD_LENGTH` sul record; resta la prova inversa |
| T-UR-146 | La matrice CAD comprende `E_REFERENCE_DATA` per D (5.5) e per B1 (2.29), gli unici tracciati con un lookup. B1 non era nella scheda, ma R1.8 chiede ogni classe per ogni tracciato. I file di prova sono 42 |
| T-UR-147 | Due membri validi da soli, che differiscono solo nel binding, sono rifiutati dal confronto del gruppo, nei due ordini; con lo stesso binding sono accettati |
| T-UR-148 | Una chiave ripetuta è rifiutata dal controllo di unicità al primo livello e dentro `files`, con un inventario pieno e lo stesso manifest senza ripetizione accettato |
| T-UR-149 | HX05: due iniziali dello stesso evento danno True nei due ordini, con chiavi proprie; ciascuna da sola basta, nessuna no |
| T-UR-150 | HX18: la scansione del database cerca anche il documento di origine e controlla che restino digest, riferimento, responsabile e data |
| T-UR-151 | Le fixture non presuppongono la cartella `target` nel checkout: usano quella che Cargo crea per i test di integrazione |
| T-UR-152 | Le due suite reference fissano i permessi dell'albero e poi cambiano un solo componente; il prodotto non cambia |
| T-UR-153 | Il totale e i conteggi per codice stampati dalla CLI si leggono a righe intere e si confrontano con le righe esportate e con il riepilogo, anche a zero errori |
| T-UR-154 | Una diagnostica con campo deve avere il valore grezzo, uguale ai byte del record; quali abbiano un campo lo dice `expected.json`, scritto a mano |
| T-UR-155 | L'insieme dei tracciati attesi è confrontato anche in CSV e XLSX: Full CAD dalla CLI, Full CAD e SIOC nella parità con la GUI |
| T-UR-156 | Il rifiuto di R3.9 è legato alla destinazione: lo stesso comando riesce in una cartella scrivibile, il sistema nega la creazione di file nell'altra e il messaggio è quello atteso. Il caso della cartella senza scrittura c'è anche per Windows |
| T-UR-157 | Il caso `.xls` usa un vero foglio Excel 2; per ogni caso di R4.6 foglio, cella e causa sono scritti a mano |
| T-UR-158 | Le prove della policy scrivono in una cartella che `stat` dice su un filesystem locale: se quella temporanea è su overlay o FUSE usano `/dev/shm` |
| T-UR-159 | Le due prove SIGINT terminano e raccolgono la CLI comunque finiscano, con la guardia di `cli_history` ora condivisa, e la aspettano al massimo due minuti |
| T-UR-160 | Le righe dell'inventario si confrontano intere, con i digest calcolati sui byte della fixture; un file illeggibile ha un digest effettivo null esplicito |
| T-UR-161 | Il primo `on_error` fallito è l'ultima cosa che un Full fa: dopo non ci sono record, callback o `RunCompleted`, e il messaggio lo distingue da `on_summary`. Due violazioni per caso, in PASS1 e in PASS2 |
| T-UR-162 | `windows_capture.ps1` osserva lo spool della cartella dati dell'account e tratta come errore uno spool in TEMP. I probe Linux lo facevano già da T-UR-106 |
| T-UR-163 | I probe danno all'app SYNTHETIC come bundle esterno, lo scelgono fra CAD, SIOC e SYNTHETIC e leggono flusso e versione dal rapporto prima di attestare una misura. Il catalogo incorporato non cambia |
| T-UR-164 | Cartelle temporanee, self-test e processi del probe Windows hanno un nome per invocazione. La pulizia tocca solo gli spool comparsi dopo l'avvio e il tema, se è stato cambiato |
| T-UR-165 | I semi della campagna IPC si confrontano per nome con il registro del client e con i gruppi del dispatcher: un'operazione omessa, doppia o tolta fa fallire il test anche a totale uguale |
| T-UR-166 | L'ordine di R1.5 si legge dagli eventi `TraceStarted` della run, per SIOC e CAD, con i file scelti in ordine inverso. L'elenco del rapporto è un controllo separato |
| T-UR-167 | Per ogni commit automatico la prova apre la cartella del suo ID di invio e vi trova i quattro file, nient'altro, con i due riepiloghi coerenti |
| T-UR-168 | La scorecard Full costruisce da sé frontend, app e CLI dal checkout, che deve restare pulito e allo stesso SHA. Il frontend usato su Windows si confronta file per file. I due binari non si passano più per percorso |
| T-UR-169 | Una ricevuta Windows passa solo con una sessione interattiva maggiore di zero, uguale a quella della console, e con immagini e workbook presenti e uguali ai digest dichiarati |
| T-UR-170 | Una cattura del probe M-FLUSSI ha 30 secondi, dentro il limite complessivo. Allo scadere la prova dice in quale fase si è fermata e chiude il browser |
| T-UR-171 | La configurazione del budget dev'essere un file regolare: una pipe, un dispositivo o una cartella danno subito uscita 1. Prima una pipe senza scrittore bloccava la CLI, che non sentiva nemmeno Ctrl+C |
| T-UR-172 | Se stderr non è scrivibile la CLI esce con 1 e senza panic; il messaggio va perso. Vale anche per la domanda sul tipo in `schema import` |
| T-UR-173 | Se la pubblicazione si interrompe, stderr dice quanti report sono già al loro posto, compreso quello la cui durabilità non è confermata. CLI ordinaria e storica usano la stessa funzione |
| T-UR-174 | Con un budget, una richiesta Full con tracciati o parametri mancanti o non validi riceve lo stesso errore che avrebbe senza, prima che gli input vengano letti. Il controllo è quello della run, non una copia |
| T-UR-175 | Se si annulla durante la misura del budget o il ricontrollo, stdout dice CANCELLED e che i risultati sono incompleti. L'uscita resta 130, senza riepilogo né report |
| T-UR-176 | Una risposta di revisione vale solo se chiusa da un a capo. Se il flusso finisce prima, l'esito è 130 senza commit, anche quando il testo era una conferma completa |
| T-UR-177 | Il banco confronta il JSON con i suoi tipi: `false` e 0, o 1 e 1.0, sono differenze anche nei valori annidati |
| T-UR-178 | La ricevuta riporta per ogni output l'esito del suo confronto. Le etichette dei risultati uguali non cambiano |
| T-UR-179 | L'attesa della prima riga e quella di `--version` hanno una scadenza; il processo viene chiuso e raccolto, e l'errore ne riporta lo stderr |
| T-UR-180 | `history preview --review` di un profilo snapshot (CAD) è rifiutato prima di aprire l'archivio. Se c'è una scrittura interrotta da recuperare, database e journal restano identici; `history check` li recupera come prima |
| T-UR-181 | Dopo `RunCompleted` un segnale non scarta più i report della CLI storica se non c'è un'approvazione da dare: l'uscita resta 0 o 2. Con un'approvazione in sospeso, o prima della fine, resta 130 |
| T-UR-182 | Un `--trace-input` che è lo schema, un dato di riferimento dichiarato o il manifest del bundle esterno dà uscita 1 senza report, comunque sia scritto il percorso. Un altro file nella stessa cartella si valida come prima |
| T-UR-183 | La domanda sul tipo mancante che non si può scrivere dà uscita 1, senza panic e senza pubblicare |
| T-UR-184 | Il runbook chiede una build con `--features synthetic-bundle`. Con una release pubblicata lo script si ferma alla prima validazione e dice quale build serve. La release resta con i soli CAD e SIOC |
| T-UR-185 | I confronti del dry-run sono controlli espliciti: anche con `python -O` una differenza ferma lo script e `evidence.json` non viene scritto |
| T-UR-186 | `readme_smoke.py` rifiuta un `--output` che è il binario, il README o il log di build, anche tramite link o un altro nome, prima di eseguire qualunque cosa |
| T-UR-187 | Il commit viene da Git solo se i sorgenti stanno alla radice del repository e `build.rs` vi è tracciato. Un archivio dentro un altro progetto dichiara `unavailable`. Worktree e `LINTRA_BUILD_COMMIT` come prima |
| T-UR-188 | Il generatore CAD scrive e legge byte: su Windows la modalità testo avrebbe scritto CRLF e letto i sorgenti UTF-8 come cp1252. Il profilo rigenerato dal kit è identico a quello nel repository |
| T-UR-189 | La descrizione della release CLI prende versione e profili dal manifest di `bundles/embedded`: bundle operativo, CAD e SIOC, dati di riferimento CAD. Runbook e README dicono lo stesso |
| T-UR-190 | Su Windows `sqlite.yml` esegue test e misure su una copia del checkout in un volume NTFS, con lo stesso script di `ci.yml`. Se il volume non è NTFS fisso il job si ferma prima, senza qualifica |
| T-UR-191 | Un'eccezione del registro vale solo con una motivazione testuale non vuota: null, numeri ed elenchi sono rifiutati come «no reason». Le tre eccezioni approvate non cambiano |
| T-UR-192 | Git non converte più i terminatori in `docs/unified-post-m9/`, quindi il controllo del piano riesce anche con `core.autocrlf=true`; digest e confronto restano gli stessi. Lo script legge i testi in UTF-8 su ogni sistema |
| T-UR-193 | R2.2 di M-FLUSSI è «NON VERIFICATO» su `a0c7705`: le ricevute di estrazione riguardano gli ZIP di `ab9ab70`. Lo stato DONE della milestone non è stato toccato |
| T-UR-194 | Gli smoke desktop, compreso quello dello spike, terminano con un errore esplicito quando l'esito non è quello atteso, anche con `python -O` |
| T-UR-195 | Inventario, profilo e sicurezza scrivono la ricevuta in creazione esclusiva: se nel frattempo ne è comparsa una, quella resta e la run fallisce |
| T-UR-196 | `extracted_smoke` rifiuta un `--output` che è lo ZIP di input, anche per un altro nome o un link, prima di aprirlo in scrittura |
| T-UR-197 | `desktop_reproducible.py` pretende un checkout pulito e lo stesso commit prima e dopo la build, uguale a `GITHUB_SHA` se presente |
| T-UR-198 | La cattura chiede al compositor la superficie della finestra del processo figlio (`grim -T`): una finestra sovrapposta o un cambio di focus non entrano nel PNG. Senza grim 1.5 non salva nulla |
| T-UR-199 | Il probe P1-02 salva il rettangolo della sua finestra, su qualunque monitor, e solo se è in primo piano prima e dopo la copia. Il file ora si chiama `interactive-window.png` |
| T-UR-200 | I manifest di Program Files dei due probe comprendono i file nascosti (`-Force`) |
| T-UR-201 | `generate_raw_model.py` parte dalla grammatica del formato 3 e riproduce `src/schema/raw.rs`. Tipi, campi e nomi JSON sono gli stessi; `RawCrossRunMode` non è più `Copy` |
| T-UR-202 | La reference del progresso rifiuta un secondo avvio dello stesso trace |
| T-UR-203 | Il lease dei dati appartiene al contesto della finestra: una nuova run non apre una seconda risposta |
| T-UR-204 | I manifest di authoring e dei golden SIOC scrivono i percorsi con `/` su ogni sistema |
| T-UR-205 | Il profilo SIOC .1 è scritto e verificato in byte, con LF: il digest che .2 dichiara resta valido |
| T-UR-206 | I generatori dei golden restano LF in ogni checkout, perché il manifest di parità ne lega i byte. La voce del generatore SIOC era rimasta indietro da T-UR-083 (`eb10503`) e `verify_parity.py` falliva: ora passa |
| T-UR-207 | I tre runner M-FLUSSI della VM si fermano prima di pulizia e azioni sulla VM se la cartella del banco non è accessibile |
| T-UR-208 | `run-07.sh` ripristina la VM anche quando la prova fallisce o non arriva, controlla le risposte di `restore-check.ps1` e lo spegnimento, ed esce con zero solo se tutto è riuscito. I quattro esiti sono in `evidence-r07/outcome.out`. `virsh` gira con `LC_ALL=C`, perché in italiano «shut off» non compare mai |
| T-UR-209 | I runner escono con zero solo se le copie dalla VM sono riuscite, l'eseguibile ha il digest registrato all'installazione e c'è il risultato di ogni stage atteso. Se restano raccolte di un tentativo precedente si fermano prima di partire, senza toccarle |
| T-UR-210 | Lo stage della VM accetta come isolamento solo un diniego esplicito. Una cartella assente vale «non applicabile» nel primo stage, che precede il secondo profilo, e fa fallire gli altri; ogni altro errore fa fallire lo stage |
| T-UR-211 | `check_exports.py` si ferma al primo controllo fallito anche con `python -O`. I negativi rifiutati sono contati: erano 8 da T-UR-095, ma il riepilogo diceva 7 |
| T-UR-212 | Il JSONL è controllato sui byte: un LF per riga, flusso vuoto ammesso, CR rifiutato. U+2028 e simili dentro un valore non spezzano la riga |
| T-UR-213 | R3.3 e R3.5 (b) di M-FLUSSI restano PASS su `a0c7705` con una prova propria: l'oracolo di allora, rieseguito da un checkout pulito di quel commit, dà la stessa uscita byte per byte. L'oracolo ora stampa digest del binario e commit del checkout |
| T-UR-137, alias F-UR-233 | Il banco sull'app installata confronta l'esito di ognuna delle otto LocalOnly, prima in Esecuzione e poi in Risultati, con record, diagnostiche e ambito |
| T-UR-214 | Un link tolto da una pagina dà `FAIL kept` su quella pagina, anche se un'altra lo conserva; il riepilogo conta le occorrenze per pagina. Per una route, il sorgente del progetto vale solo per i link che nessun'altra route mostra, come un menu chiuso |
| T-UR-215 | Il nome delle catture per URL porta un digest dell'indirizzo. In `capture.mjs` lo porta solo una route che non si scrive come `/nome`; le sezioni di `compare.html` hanno per titolo l'URL |
| T-UR-216 | All'avvio il render toglie `compare.html` e le proprie immagini precedenti delle pagine richieste. Una cattura mancata è un `WARN render` con il motivo; se la navigazione fallisce il confronto non esiste |
| T-UR-217 | Dopo la misura tornano valori, priorità e assenza dell'attributo `style`, anche se la cattura fallisce. Sparisce anche il marcatore della sonda, che alla larghezza seguente poteva indicare un altro elemento |
| T-UR-218 | Il gate 76 accetta il credito in Vue, JSX, Svelte e Astro se il markup ha `data-credits`. Un credito commentato non vale; HTML ed esenzioni non cambiano |
| T-UR-219 | `theme.mjs` e `refcheck.mjs` leggono LF e CRLF allo stesso modo; un campo mancante resta un errore |
| T-UR-220 | La conferma elenca i file restituiti dalla scrittura, con `--output-dir` e con il nome ricavato dalla query. Master e pagina si indicano con percorsi relativi; `SKILL.md` riporta la cartella del progetto |
| T-UR-221, 222, 223 | `check_evidence.py` confronta account, fase e digest dell'eseguibile dichiarati da ogni sessione, etichetta e installazione di ogni fotografia, exit e residui della disinstallazione. Le evidenze del 15 dicembre passano |
| T-UR-224 | Un controllo del manifest fallito chiude la campagna con errore; nel round 3 quello iniziale impedisce le misure. Il marcatore è uno per controllo. U-PERF-02 ne contava cinque: i controlli sono quattro, tutti riusciti |
| T-UR-225 | L'oracolo richiede le 18, 13 e 13 righe per identità e i 31 casi MSVC, dall'inventario di `39c1ffa` |
| T-UR-226 | In un passo ogni comando risponde per sé: vale il primo fallimento, nativo o di PowerShell, e i comandi successivi girano comunque |
| T-UR-227 | Il riepilogo registra job, run, revisione e digest letti da ogni log, e passa solo con i due job attesi su `39c1ffa`. L'oracolo U-UI-02 li confronta con la scorecard, con `final-ci-runs.json` e con i log archiviati |
| T-UR-228 | Il gate P9-05, `final_diff.py` e l'oracolo U-UI-02 vedono anche il percorso rimosso da una rinomina; una rinomina fra documenti resta valida |
| T-UR-229 | Le cinque repliche senza guardia si fermano prima di ogni comando se il checkout manca o non è alla revisione registrata nel dossier |
| T-UR-230 | Un corpus diverso dal round 1 chiude la campagna con errore prima delle misure |
| T-UR-231 | Il dossier P9-06 chiama parziali le repliche locali, elenca i passi Linux provati solo dalla CI e descrive la differenza di versione del `package-lock.json` |
| T-UR-232 | G-MIG-8 attribuisce l'avvio sul branch di default a P8-01, la copia NTFS a P8-02 e la barriera del test di durabilità a P8-03, ciascuno con il suo commit. Run, esiti e criteri del gate non cambiano |
| T-UR-111, alias F-UR-220 | Anche la griglia della reference Python tace il valore che copre l'intero record; la regola è una sola funzione, usata da griglia e dettaglio |

## Verifiche locali, Linux, dal 26 al 30 dicembre 2026

| Verifica | SHA | Esito |
|---|---|---|
| `cargo fmt --all -- --check` e clippy del core, feature predefinite e tutte | `43bde15` | PASS |
| `cargo test --workspace --locked` | `43bde15` | PASS, 1227 superati, 8 ignorati |
| `cargo test --workspace --all-features --locked` | `43bde15` | PASS, 1252 superati, 8 ignorati |
| `cargo test -p lintra --no-default-features --locked` | `43bde15` | PASS, 1227 superati, 8 ignorati |
| `xtask`, test con `--include-ignored` e `LINTRA_TEST_BIN` | `43bde15` | PASS, 22 superati |
| Desktop: `cargo test --locked` e clippy, profilo debug | `43bde15` | PASS, 198 superati, 8 ignorati |
| Desktop: `npm run lint`, `npm test`, `npm run build` | `43bde15` | PASS, 304 test Node |
| Clippy del core per `x86_64-pc-windows-gnu` con compilatore C fittizio | `43bde15` | PASS, solo controllo dei tipi |
| Test degli script; anche da un clone con `core.autocrlf=true` | `43bde15` | PASS, 78 eseguiti, 2 saltati perché richiedono `powershell` |
| `check_workspace.py`, `check_unified_plan.py` | `43bde15` | PASS |
| Test degli script, `check_workspace.py`, `check_unified_plan.py` | `edbb98c` | PASS, 90 eseguiti, 3 saltati senza `powershell`; quello di T-UR-210 eseguito a parte con PowerShell 7.7.1 su Linux |
| Desktop: `npm run lint`, `npm test` | `edbb98c` | PASS, 306 test Node |
| `check_exports.py` corretto, con `jsonschema` 4.26.0 e LibreOffice 26.8.3, sulla CLI di debug | `edbb98c` | PASS, 46 run, 85 righe, 8 negativi rifiutati, 92 fogli |
| Test degli script, `check_workspace.py`, `check_unified_plan.py`, `cargo fmt --check` | `e8d0734` | PASS, 92 eseguiti, 3 saltati senza `powershell` |
| Desktop: `npm run lint`, `npm test` | `e8d0734` | PASS, 313 test Node |
| `refcheck.mjs --errors` di Hallmark, copia LF e copia CRLF | `e8d0734` | PASS |
| Hallmark con Chromium e `puppeteer-core` veri, due route con lo stesso nome leggibile | `e8d0734` | PASS, 10 catture distinte per lato (5 col codice precedente); testo inline grigio nella cattura a 1440: 133 e 146 pixel, contro 10 |
| Test degli script, `check_workspace.py`, `check_unified_plan.py`, `cargo fmt --check` | `d78b6be` | PASS, 97 eseguiti, 4 saltati senza `powershell`; quello di T-UR-226 eseguito a parte con PowerShell 7.7.1 su Linux |
| `check_evidence.py` di U-REL-02, anche `--self-test`; `SHA256SUMS` di U-CAD-08 | `d78b6be` | PASS |
| `scorecard_oracle.py` di U-UI-02 | `d78b6be` | `full_scorecard_final_sha` vero. Exit 1 per quattro controlli sullo stato del 4 dicembre, superati dallo sviluppo successivo; falsi anche prima della modifica |
| Test degli script (con PowerShell 7.7.1 su Linux), Node, `check_workspace.py`, `check_unified_plan.py`, `cargo fmt --check` | `6af22b5` | PASS: 108 script, 313 Node |
| `final_diff.py` su `7e06a67`; gate P9-05 sul commit `b324025`, base `73905f9` | `6af22b5` | PASS, exit 0; JSON identici a quelli registrati |
| `SHA256SUMS` di P8-05 e P9-06, `MANIFEST.sha256` di P8-06 | `6af22b5` | PASS |
| `scorecard_oracle.py` di U-UI-02 | `6af22b5` | `full_scorecard_final_sha` vero con l'attribuzione; exit 1 per gli stessi quattro controlli |
| `check_exports.py` di allora, checkout pulito e CLI di debug propria | `a0c7705` | PASS, uscita uguale a `check-exports.out` |
| Test degli script, `check_workspace.py`, `cargo fmt`, i tre `SHA256SUMS` dei banchi | `16fd56c` | PASS, 84 eseguiti, 2 saltati. Codice Rust e desktop invariati da `43bde15`, suite non rieseguite |
| `verify_progress` (59 casi), `verify_lifecycle` (53), `verify_paging` (72), `verify_detail` (59), `verify_parity` | `43bde15` | PASS |
| Cattura Hyprland (T-UR-198) in un compositor annidato, con e senza finestra sovrapposta | `43bde15` | PASS |
| Manifest di Program Files (T-UR-200) con PowerShell 7 su Linux | `43bde15` | PASS |
| `cargo fmt --all -- --check`, core | `a7c4ff7` | PASS |
| `cargo fmt --all -- --check`, desktop | `a7c4ff7` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | `a7c4ff7` | PASS |
| Clippy del core con le feature predefinite | `a7c4ff7` | PASS |
| Clippy di `xtask` | `205029d` | PASS |
| `cargo test --workspace --locked` | `a7c4ff7` | PASS, 1227 superati, 8 ignorati |
| `cargo test --workspace --all-features --locked` | `a7c4ff7` | PASS, 1252 superati, 8 ignorati |
| `cargo test -p lintra --no-default-features --locked` | `a7c4ff7` | PASS, 1227 superati, 8 ignorati |
| `xtask`, test con `--include-ignored` e `LINTRA_TEST_BIN` | `a7c4ff7` | PASS, 22 superati |
| Desktop: `cargo test --locked`, profilo debug | `a7c4ff7` | PASS, 198 superati, 8 ignorati |
| Desktop: clippy, profilo debug | `a7c4ff7` | PASS |
| Desktop: clippy per `x86_64-pc-windows-gnu`, compilatore C e `windres` fittizi | `c867bb1` | PASS, solo controllo dei tipi |
| Desktop: `npm run lint`, `npm test` | `a7c4ff7` | PASS, 304 test Node |
| Desktop: `npm run build` | `c867bb1` | PASS |
| Desktop e CLI in release, costruiti da `build()` di `full_scorecard.py` | `c867bb1` | PASS |
| Prova GUI `flussi_gui` con Chromium headless (`--include-ignored`) | albero poi salvato in `4379043` | PASS |
| I 13 file di test che usano la cartella condivisa | `a8a0ee6` | PASS, 179 superati |
| Core da un checkout pulito con `target` esterno, un binario alla volta, senza doctest | `313dfce` | PASS, 1220 superati, 8 ignorati |
| `reference_filesystem` e `reference_service` con umask 0000, 0002, 0077 | `3539ccb` | PASS |
| Smoke dei tre benchmark | `39e8aec` | PASS |
| `qualify_sqlite.py` completo per Linux, con le asserzioni di debug attive | albero poi salvato in `1d66fc2` | PASS, 10.000, 100.000 e 300.000 identità |
| `check_workspace.py` | `a7c4ff7` | PASS |
| Autotest dei quattro harness nativi, di `perf_direct` e `full_scorecard` | `c867bb1` | PASS |
| Script PowerShell con PowerShell 7 su Linux: sintassi, tre casi nuovi del self-test, digest del frontend | albero poi salvato in `c867bb1` | PASS |
| Test degli script | `a7c4ff7` | PASS, 63 superati |
| Clippy per `x86_64-pc-windows-gnu` con compilatore C fittizio | `a7c4ff7` | PASS, solo controllo dei tipi |
| `cli_version_regression.py`: self-test, e confronto della CLI di debug con sé stessa, senza corpus | `1d1b511` | PASS |
| `schema_update_dryrun.py` con la CLI release `synthetic-bundle`, Python ordinario e `-O` | `5bce914` | PASS, 9 comandi; ZIP identico a quello di T-P18-02 |
| `schema_update_dryrun.py` con la CLI release `embedded-bundle` | `5bce914` | PASS: rifiuto atteso, nessuna evidenza |
| `readme_smoke.py` con la CLI release `embedded-bundle`; poi con `--output` uguale al log | `5bce914` | PASS; rifiuto atteso e log invariato |
| `--version` di una build da archivio dentro un altro repository, senza e con `LINTRA_BUILD_COMMIT` | `8f608d1` | PASS |
| Probe di tastiera sull'app reale, schermo virtuale | `32473e5` | PASS, 8 su 8; vedi sotto |
| CI remota, test eseguiti su Windows, VM | | NOT_RUN |
| App release fuori schermo: selezione LocalOnly e Full, una run di 300.000 record | `c867bb1` | PASS; vedi sotto |
| Test e clippy del desktop in release, smoke Xvfb, riproducibilità, SBOM | | NOT_RUN |
| Sessioni complete degli harness nativi (`native_run`, `perf_native`, `lifecycle_native`, `privacy_capture`, `windows_capture.ps1`, `full_scorecard.py`) | | NOT_RUN |

Le verifiche su `a7c4ff7`, `5bce914` e `1d1b511` sono state eseguite sugli alberi poi salvati in quei commit. In `1d1b511`
l'unica modifica successiva alle prove è il messaggio d'errore di `cli_version_regression.py`, con self-test e confronto rieseguiti dopo. Da `39e8aec` in poi i file
di `xtask`, frontend e benchmark non sono cambiati.

I test Rust girano con `profile.dev.package.lintra.debug=0`, che toglie solo i simboli di debug. La
prova GUI è stata eseguita sull'albero poi salvato nei commit fino a `81e9839`.

### Probe di tastiera (T-UR-134)

L'app in debug, con il frontend incorporato, è stata aperta su uno schermo `broadwayd` con bus,
configurazione e dati privati. I tasti erano quelli di `SCENARIOS` e il giudizio quello di
`native_capture.py` (`accessible` e `problem`). Gli otto scenari raggiungono il controllo atteso:
collegamento iniziale, Risultati, Informazioni, licenza, tema chiaro, tema scuro, selezione LocalOnly
e Full. Con un Tab in meno i quattro provati (Informazioni, tema scuro, le due selezioni) falliscono.
Non è la sessione dell'harness su Hyprland: dimensioni delle finestre e schermate non sono provate.
Il banco di prova non è nel repository. `NO_AT_BRIDGE=1` nell'ambiente nasconde l'albero di
accessibilità, quindi ora l'harness lo toglie all'app.

### App release fuori schermo (T-UR-162, T-UR-163)

Stesso tipo di banco, con il binario release costruito dalla scorecard e i dati su disco. Il menu Flusso
elenca CAD, SIOC e SYNTHETIC. I tasti di `SELECT` e `FULL` arrivano a SYNTHETIC, versione «v1 · esterno». Con
il solo «Giù» di prima la selezione cade su CAD e il giudizio di `native_capture.py` è comunque positivo:
è il difetto della scheda. Nella run, `active_run_spools` vede il rapporto in scrittura sotto
`data/Lintra/spool`, `require_synthetic` legge SYNTHETIC/v1, in TMPDIR non c'è nessuno spool e, dopo la
chiusura della finestra, l'uscita è 0 senza residui. Broadway dichiara una risoluzione di -1 e WebKit ne
ricava una scala negativa, quindi queste schermate non provano l'impaginazione.

### Prova GUI (T-UR-137)

Otto combinazioni su otto: un record, nessuna diagnostica, SIOC 1 completo nell'ambito richiesto e le
altre con controlli incompleti (D-07). Le catture nuove sono in `T-UR-P0-evidence/`; quelle di
M-FLUSSI-02 restano com'erano, con la loro attribuzione. La build di prova non includeva le classi
Tailwind: ora sì, con `@source "."` in `src/style.css`, e il CSS del prodotto è identico byte per byte.
Con un esito diverso o mai mostrato la prova fallisce, verificato modificando `Results.tsx`.

### Regressioni viste fallire senza la correzione

T-UR-005, 030, 052, 065, 077, 096, 104, 109, 110, 131 (messaggio di avvio), 132, 133, 136 e 137; T-UR-064
rimettendo la pulizia precedente. Per T-UR-138, 139 e 140 i test nuovi falliscono togliendo o
alterando la regola in `ipc.ts` e in `AppShell.tsx`, una alla volta. Per T-UR-141 e 143
lo smoke fallisce rimettendo le parti accanto all'output o lasciando la directory del run. Per T-UR-142 ogni smoke rifiuta la stessa
istruzione tenuta lontana dall'identità di `records` o di `latest`; per T-UR-144 una qualifica senza
ottimizzazione si ferma prima di misurare. T-UR-147, 148 e 150: i test falliscono togliendo dal prodotto
la guardia o scrivendo il documento nel riferimento. T-UR-151 e 152: le suite fallivano senza `target` e
con umask 0002. Da T-UR-153 a T-UR-161 i difetti sono stati introdotti apposta in una copia di lavoro, con i
test vecchi accanto ai nuovi: totale stampato più uno, valore del campo perso, tracciato D scritto C nelle
tabelle, guardia su `.xls` tolta, digest effettivo null, sink che fallisce in ritardo. Il test
citato dalla scheda passava nella versione vecchia e fallisce in quella nuova. Con mezza coppia di cartelle nell'ambiente la vecchia prova di R3.9
passava senza arrivare alla destinazione; la nuova ignora quell'ambiente e, se i permessi non valgono (root),
fallisce dicendolo. Con la cartella temporanea su overlay le due prove vecchie della policy falliscono e le
nuove passano. Senza il comando `kill` le vecchie prove SIGINT lasciavano la CLI in esecuzione, le nuove no.
T-UR-165, 166 e 167: con un'operazione in più nel dispatcher, gli ultimi due tracciati scambiati nel motore o
i file scritti in un'altra cartella, i test falliscono; per la 166 l'ordine letto è 1, 3, 2 e A, B1, B2, D, C.
T-UR-168 e 169: sessioni assenti o zero, immagini mancanti, workbook diverso e frontend di altri sorgenti
passavano nell'importatore vecchio e sono rifiutati dal nuovo. T-UR-170: con un server che tace, o che manda
un byte ogni 20 ms, il test finisce entro il limite in ciascuna delle tre fasi.
T-UR-171…176: con i sorgenti di prima i sei test nuovi o estesi falliscono. La pipe tiene la CLI ferma oltre i 20
secondi concessi, e una risposta parziale è un errore tecnico. Che una conferma completa senza a capo venisse
approvata risulta dal codice: il test si ferma prima, sul caso parziale. T-UR-177…179:
togliendo una alla volta le cinque correzioni, il self-test fallisce o non finisce entro 15 secondi.
T-UR-180, 181 e 182: con i sorgenti di prima le tre prove falliscono. Il rifiuto riscriveva l'archivio, un segnale dopo
la fine dava 130 invece di 0, e lo schema usato come tracciato dava 2. T-UR-183: rimettendo `eprintln!` l'uscita è 101.
T-UR-184, 185, 186 e 188: con gli script di prima i test nuovi falliscono, e per la 188 anche rimettendo la sola
scrittura in modalità testo. T-UR-187: con il `build.rs` di prima, una build da archivio dentro un altro repository
dichiarava il commit di quello. T-UR-189, 190, 191 e 192: rimettendo il file di prima, uno alla volta, il test
corrispondente fallisce. Per la 191 erano già rifiutate le motivazioni mancanti o di soli spazi.
T-UR-194…197: con gli script di prima i test nuovi falliscono; con `-O` i vecchi smoke accettavano esiti sbagliati.
T-UR-198: in un Hyprland annidato, con una finestra rossa sopra a tutto, l'immagine vecchia è rossa al 100% e quella
nuova è identica, byte per byte, alla cattura senza finestra sovrapposta. T-UR-200: tolto `-Force`, un file nascosto
aggiunto o modificato non cambia nessuno dei due manifest. T-UR-201, 203, 204 e F-UR-220: rimettendo il codice di prima
il verificatore o il test fallisce. Per T-UR-202 manca una prova separata: il verificatore si ferma prima, sul caso della 203.
T-UR-207, 208 e 209: con i runner di prima falliscono 31 casi dei test nuovi; passano solo il giro nominale e i manifest.
T-UR-211 e 212: con l'oracolo di prima falliscono tutti i test nuovi, due perché mancano le funzioni o il framing non è
controllato, gli altri perché l'errore non è esplicito o, con `-O`, non arriva. T-UR-137 (alias): togliendo uno alla volta
il confronto in Esecuzione e quello in Risultati, il test fallisce. T-UR-210: manca una prova separata sul codice di prima.
Per T-UR-195 i due probe Node conservano una ricevuta comparsa durante la run; il codice di prima non è stato eseguito.
Non eseguita per T-UR-199 e T-UR-164, che riguardano solo Windows, per T-UR-205 e 206, e per T-UR-011, 018, 041, 048, 051, 055 e 057. Per le altre
task questo dossier non ha una prova registrata: la review non la dia per acquisita.

- T-UR-214…220: con gli script di `b802400` falliscono tutti i sette test di `design-tools.test.mjs` e i due di
  `test_design_system_persist.py`. Per eseguire quello di T-UR-217 sul codice vecchio la funzione è stata esportata.
- T-UR-221…226: il vecchio `check_evidence.py` non segnala undici delle tredici alterazioni del nuovo `--self-test`; la
  vecchia regola Full accetta liste Linux vuote; le vecchie campagne finiscono con 0 su un manifest diverso e i vecchi
  runner registrano 0 per un cmdlet fallito dopo un processo riuscito.
- T-UR-227…230: il vecchio riepilogo dà 31/31 ed exit 0 anche con i log di `2edfe80`; i vecchi gate non elencano
  l'origine di una rinomina; senza checkout le vecchie repliche lavorano nella cartella del chiamante, e due ne cancellano
  gli output; la vecchia campagna completa le misure su un corpus diverso.

## Limiti e punti da confermare

- **Fusione con `work/SIAR-01`**: la prova dà conflitti in 33 file (erano 7 con le sole P0), fra cui
  `src/cli/mod.rs`, `src/schema/compiler.rs`, `src/schema/raw.rs`, `src/persistence/mod.rs` e i due
  profili CAD 2024-06. Va decisa a parte.
- I tre profili CAD di `work/SIAR-01` hanno ancora in B1 il difetto di T-UR-077 (mancano le due regole T70).
- T-UR-077 e il commit di T-UR-078…081 cambiano l'hash di `CAD/2024-06.runtime-candidate.1` senza cambiarne la
  versione. Un archivio approvato con l'hash precedente non è più compatibile.
- T-UR-017 introduce un limite tecnico nuovo, 65 536 nodi espansi per schema (`MAX_INLINED_NODES`).
- T-UR-115 aggiunge l'operazione IPC `report_controls`, a pagine di 64.
- T-UR-097: la richiesta del test end-to-end in `state/cad_e2e/flussi.rs` era malformata e ora manda
  `missing_offset`; l'asserzione non è cambiata.
- T-UR-134, 162, 163, 164, 168 e 169: gli script Windows sono stati analizzati da PowerShell 7 su Linux, con le
  sole parti che non richiedono Windows. Nessuno è stato eseguito su Windows.
- T-UR-168 e 169: della scorecard sono provati la costruzione dei binari e l'importatore, su ricevute sintetiche
  e su quella storica. L'intera scorecard non è stata eseguita. Una campagna Windows precedente non ha
  l'elenco dei file del frontend e, se reimportata, non passa: resta valida per il proprio SHA.
- T-UR-176: chi invia la conferma da uno script senza a capo finale ora riceve 130 al posto dell'approvazione.
  È la lettura di «EOF» in `HISTORICAL_CLI.md`, che ora lo dice. Il ramo Windows ha il suo test, compilato ma non eseguito.
- T-UR-180: riguarda il solo rifiuto di `--review`. La preview CAD senza `--review` apre l'archivio in modo ordinario
  e può ancora completare il recupero di una scrittura interrotta, contro la lettera di «l'archivio non cambia».
  Aprirla in sola lettura la farebbe fallire finché qualcuno non recupera l'archivio: è una scelta da ratificare.
- T-UR-180: `text_runs_as_snapshot` passa da `HistoricalValidationService` a `ValidationService`, perché non serve un
  archivio per rispondere. La usa solo la CLI.
- T-UR-181: il segnale è simulato annullando il token all'evento `RunCompleted`, su ogni sistema; nessun SIGINT reale.
- T-UR-182: il confronto è sul percorso risolto, come negli altri controlli della CLI. Un hard link allo schema non è
  riconosciuto. `validate` e `validate-flow` non hanno questo controllo: la scheda riguarda la CLI storica.
- T-UR-184 e 185: nei test degli script la CLI e il bundler sono finti; il dry-run reale è stato eseguito a mano, su
  Linux. La CI non lo esegue.
- T-UR-187: un archivio estratto sopra la radice di un altro progetto che traccia un proprio `build.rs` ne eredita
  ancora il commit.
- T-UR-188: la modalità testo di Windows è simulata, con CRLF e cp1252. Il generatore non è stato eseguito su Windows.
- T-UR-189: provata la descrizione preparata dal publisher con un'API finta; nessuna release è stata creata. Le note
  di `0.1.1-rc.2` restano com'erano: descrivono una release precedente a D-03.
- T-UR-190: il workflow non è stato eseguito, né analizzato da un parser YAML; il test ne controlla il testo. Su Windows
  le misure passano ora da un disco virtuale VHDX, quindi non sono confrontabili con quelle fatte sul disco del runner.
- T-UR-192: chi ha già un checkout Windows convertito deve riestrarre `docs/unified-post-m9/`. La conversione è provata
  su Linux con un clone `core.autocrlf=true`.
- Con `python -O` fallisce anche `test_extracted_smoke`, perché l'autotest di `extracted_smoke.py` usa `assert`. È fuori
  dalle schede e la CI non usa `-O`.
- T-UR-173: il guasto dopo il rename è provocato con una cartella scrivibile ma non leggibile, quindi il test richiede
  un account senza privilegi di root.
- T-UR-041: gli stati di PASS1 arrivano dall'osservatore storico. `FlowValidator::validate` senza
  osservatore non li ha, come per gli altri operandi.
- T-UR-052: ogni ricerca percorre le revisioni del namespace. Misurato solo con tre trimestri da 1000
  eventi, con corse fino al 35% più lente.
- T-UR-142: i report SQLite già archiviati hanno in `lookup_plan` il piano della sola tabella `latest`.
  Non sono stati riscritti: `T-PERSIST-05-sqlite.md` ora lo dice.
- T-UR-143: il timeout in riapertura è provato su Linux; su Windows è controllata solo la compilazione.
- T-UR-152: con umask 0002 falliscono ancora altre 14 suite di integrazione, fra cui `bundle_cli`, `cad_lookups`,
  `cli_history` e `cross_run_validation`: le loro fixture ereditano i permessi e la scheda non le cita. Il
  prodotto crea archivi privati con ogni umask provata (0022 e 0002).
- T-UR-145, 146 e 149: le prove nuove non sono state eseguite su Windows; i dossier di M-FLUSSI e T-CAD-12
  ora lo dicono.
- T-UR-156: il diniego di scrittura su Windows (`icacls`) è controllato solo nei tipi. Se su Windows il
  messaggio per una cartella che è un file fosse diverso da quello previsto, la CI remota lo mostrerà.
- T-UR-158: riguarda le due prove della policy. Le altre suite che esportano in una cartella temporanea la
  presuppongono ancora locale.
- T-UR-057: un tracciato stretto sempre assente in una storia approvata è giudicato dall'archivio,
  non reso Unknown.
- T-UR-064: chi scrive in una cartella di backup prima che la copia sia verificata perde quanto
  scritto, perché la copia non corrisponde più ed è rimossa. Un restore fallito lascia la copia se
  non riesce a rileggerla.
- T-UR-196, 199 e 200: gli script sono stati letti da PowerShell 7 su Linux, con le parti eseguibili lì. Nulla è stato
  provato su Windows PowerShell 5.1; la cattura di T-UR-199 non è mai stata eseguita. Il test del manifest gira solo
  dove c'è `powershell`, cioè in CI su Windows, che è `NOT_RUN`.
- T-UR-198: il binario dello spike era una build di debug già presente nel checkout principale, non ricostruita.
- T-UR-201: dentro `src/schema/raw.rs` cambiano l'ordine dei campi e alcuni commenti. La forma canonica ordina le chiavi,
  quindi gli hash degli schemi non cambiano.
- T-UR-210 e alias della 137: `stage.ps1` e `flows.js` non sono stati rieseguiti sulla VM. I test provano la funzione del
  diniego con errori simulati e la verifica degli esiti con una pagina finta; anche qui cambiano i `SHA256SUMS`.
- T-UR-213: la CLI provata è una build di debug locale di `a0c7705`, non un binario della CI.
- T-UR-214…219: Hallmark è codice di terzi (`nutlope/hallmark`) e ora la copia ha modifiche locali. `computedHash` in
  `skills-lock.json` segue i byte locali; reinstallare o aggiornare la skill le cancella.
- T-UR-214: per un componente (`.tsx`, `.vue`) senza route renderizzata il confronto dei link resta sull'intero progetto,
  perché un link può passare legittimamente da un file all'altro.
- T-UR-215: le catture `before` prese prima della correzione hanno il vecchio nome e non si abbinano; va rifatto `--before`.
- T-UR-214…217: i test usano un Puppeteer finto e, per la sonda, un DOM minimo. La prova con Chromium è solo locale.
- T-UR-224: le campagne sono provate intere con un banco finto; le misure non sono state ripetute.
- T-UR-226: i runner corretti non sono stati eseguiti nella VM né con Windows PowerShell 5.1. I dossier di U-CAD-08 e
  U-PERF-02 riportano i digest delle versioni eseguite e quali passi non coprivano tutti i comandi.
- T-UR-227: job, run e revisione vengono dal testo dei log archiviati; GitHub non è stato interrogato di nuovo.
- T-UR-229, 230: repliche e campagna sono provate con comandi finti. I worktree storici non esistono più, quindi non sono
  state rieseguite.
- T-UR-207, 208 e 209: i runner sono provati con `virsh`, `ssh` e `scp` finti, non sulla VM. Stanno nelle cartelle delle
  evidenze, quindi cambia la loro riga nei `SHA256SUMS`; `M-FLUSSI.md` riporta i digest delle versioni eseguite. Le copie
  nel banco esterno `m-flussi-evidence/` sono ancora quelle vecchie. `run-r1.sh` e `run-r2.sh` non prevedevano un
  ripristino finale e continuano a non farlo.
- `docs/migration/ipc-v1/verify_full_contract.py` fallisce («qualified Rust test source unchanged tests/cli_full.rs»). Falliva
  già su `integration` (`450d931`): il manifest `full-cases.json` lega byte di `cli_full.rs` precedenti. Nessuna scheda lo
  cita, quindi non è stato corretto; aggiornare quel digest vuol dire riqualificare i casi Full.

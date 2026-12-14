# DEC-SIOC-SCOPE-01 — Tracciati 4.1 e 4.2 fuori dal flusso operativo

Data: **2026-12-14, Europe/Rome**. Stato: **USER_APPROVED**, decisione
dell'autore in chat durante U-NORM-04. Integra DEC-SIOC-HIST-02-A01 senza
modificarla.

## Contesto

Nel profilo `2026-04-20.cross-run.1` ogni atto 4.2 deve trovare nello stesso
invio la sua UDO 4.1 (join `trace42_to_trace41`, chiave 4.20/4.21 → 4.1/4.2)
e ogni revoca deve trovare l'atto revocato (join `revoking_act`, 4.30 → 4.22).
DEC-SIOC-HIST-02-A01 vieta di rimandare una UDO 4.1 o un atto 4.2 già inviati.
Di conseguenza un atto nuovo su una UDO già comunicata non è mai approvabile:
la UDO non si può rimandare e il join non la trova.

Il workbook ricevuto (Indicazioni operative C18 e C19) prescrive per 4.1 e 4.2
l'invio «Ad ogni aggiornamento - a cura di Azienda Zero», non l'invio mensile
dei tracciati 1–3 (C15–C17).

Inoltre il profilo `cross-run.1` rifiuta un invio senza i file 4.1 e 4.2
prima di validarlo (`MissingRequiredTrace`, come ogni flusso Full a cui manca
un tracciato): con i soli tracciati 1–3 non si valida e non si approva, quindi
lo storico dei tracciati 1–3 non si costruisce.

## Decisione

L'autore riferisce che in tutti gli invii SIOC che ha visto i tracciati 4.1 e
4.2 non sono mai stati mandati in validazione. Li prepara e li invia
esclusivamente Azienda Zero, con le sue tempistiche; l'operatore non ha
accesso a quei dati.

1. Il flusso operativo SIOC validato con Lintra comprende soltanto i tracciati
   1, 2 e 3. Profilo `schemas/operational/SIOC/2026-04-20.cross-run-monthly.1`,
   derivato da `cross-run.1` togliendo 4.1 e 4.2 e tutto ciò che li riguarda;
   i tracciati 1–3 restano identici, salvo il punto 4.
2. La logica di 4.1 e 4.2 resta nell'applicativo: il profilo `cross-run.1`, i
   tracciati formalizzati, la regola di non riuso, i join e i loro test non
   cambiano, pronti per un'eventuale attivazione.
3. Il problema del join 4.2 → 4.1 tra invii diversi non viene risolto: con 4.1
   e 4.2 fuori dal flusso non si presenta. Se un giorno 4.1 e 4.2 entrassero
   nel flusso dell'operatore, andrà deciso come collegare un atto a una UDO
   già approvata (per esempio un join sullo storico).
4. Chiavi primarie ripetute (stesso giorno, seconda indicazione dell'autore):
   per il SIOC il controllo sulle chiavi primarie è quello della seconda
   passata, come il controllo storico. Nel flusso di una stessa struttura una
   PK dei tracciati 1–3 non può comparire in due record dello stesso invio,
   identici o diversi: `E_DUPLICATE_RECORD_KEY` emesso in seconda passata e
   record escluso dall'insieme valido, come già per 4.1 (A01). Nel profilo
   operativo `duplicate_in_second_pass: true` per 1, 2 e 3. In `cross-run.1`
   i tracciati 1–3 emettono lo stesso errore in prima passata: il padre resta
   invariato con il suo golden. La ricopertura identica fra invii diversi
   (C20, A01) resta ammessa.
5. Meccanismo storico (stesso giorno, risposte dell'autore): il SIOC ha lo
   stesso meccanismo storico del CAD, con la storia degli invii approvati
   dell'anno consultabile (revisioni, diff, ricerca di un record per
   chiave) e il controllo sullo storico in seconda passata. In seconda
   passata il SIOC fa solo i controlli sulle chiavi primarie (ripetute
   nell'invio, contenuto diverso da quello approvato, approvate mancanti)
   più i tre riferimenti del workbook fra tracciati 1–3 dello stesso invio
   (REL-trace2_to_trace1, REL-trace3_to_trace2, REL-trace3_to_trace1), che
   l'autore conferma. Nessun altro controllo CAD: niente regole temporali,
   invarianti d'identità, origini C1 o consenso PROCEED.

## Conseguenze

- Un invio SIOC operativo con i tracciati 1–3 completi e validi è Complete e
  approvabile; un file 4.1 o 4.2 fornito a quel profilo è rifiutato in modo
  esplicito, non ignorato.
- La regola rigida di D11 su 4.1 e 4.2 resta implementata e qualificata nei
  test del profilo `cross-run.1`, ma non è esercitata nel flusso operativo.
  G-SIOC1 dichiara questo limite.
- Nessuna nuova regola normativa: i tracciati 1–3 conservano campi, controlli,
  chiavi, ricopertura C20 e regole cross-run di `cross-run.1`. Il punto 4
  cambia solo la passata in cui un duplicato già vietato viene emesso, e
  quindi l'ordine delle diagnostiche e l'esclusione del record ripetuto dal
  confronto storico.

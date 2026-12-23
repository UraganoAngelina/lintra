# COT novembre 2026: decisioni, punti da confermare ed estensione della DSL

"Deciso dall'autore" indica una risposta del 23 dicembre 2026. Le altre voci sono scelte di
formalizzazione ricavate dalle fonti; "da confermare" segnala quelle che richiedono una
valutazione di dominio. "Il decreto" è il Decreto 58/2025, allegato B.

## Decise dall'autore

### D-01, invio e storico

Il record nasce quando si chiude la scheda di segnalazione. Il decreto (p. 5) scrive: "si
inviano le transizioni chiuse nel periodo. Il flusso è trimestrale e incrementale". L'autore
ha precisato che ogni invio contiene anche i trimestri precedenti dell'anno, come SIAR e ADI.
Lo schema usa lo stesso meccanismo storico, senza modifiche al motore:

- un archivio per azienda, con periodo `anno` e `trimestre`; gli invii approvati sono
  immutabili;
- il confronto con l'invio precedente usa le chiavi primarie dei tre tracciati e distingue
  record nuovi, modificati, invariati e non più inviati;
- un record modificato o non più inviato non è un errore: serve per le correzioni.

Due conseguenze:

- l'archivio non ha un confine d'anno. Nel primo invio di un nuovo anno tutte le transizioni
  dell'anno precedente risultano non più inviate. Il conteggio cambia, l'esito no. CAD e
  SIAR usano lo stesso confronto. L'autore lo accetta: il flusso parte nel 2027 con questo
  tracciato, quindi il caso si presenta la prima volta con l'invio del primo trimestre 2028;
- un identificativo già inviato può passare a un altro assistito in un invio successivo,
  come deciso per SIAR: bloccarlo impedirebbe di correggere un identificativo provvisorio.
  Dentro un invio la chiave di A lo impedisce già.

### D-02, data che determina il trimestre

Conta 3.23, "data in cui si chiude la segnalazione", del record definitivo. Deve cadere fra il
1° gennaio e la fine del trimestre indicato: `E_COT_REPORTING_PERIOD`. Una proposta può
essere stata valutata in qualsiasi momento precedente. Le scadenze di trasmissione del
decreto (30 aprile, 31 luglio, 31 ottobre, 31 gennaio) non riguardano il contenuto dei file.

### D-03, presenza dei record nei tre tracciati

Il decreto (p. 1) definisce 1:1 la relazione fra A e B e scrive che "una transizione può avere
una o più proposte". Una transizione deve quindi comparire in A, in B e almeno una volta in C:
`E_RELATED_RECORD_MISSING`. L'autore ha attivato altri due controlli:

- ogni transizione ha un setting definitivo, perché si inviano solo quelle chiuse:
  `E_COT_DEFINITIVE_MISSING`;
- il setting definitivo segue una proposta idonea (decreto, p. 4): nella stessa transizione
  serve un record P con esito 1, `E_COT_PROPOSAL_MISSING`.

### D-04, un solo setting definitivo

Due record D nella stessa transizione sono un errore, `E_COT_DUPLICATE_DEFINITIVE`. Le
proposte P possono essere quante servono. Realizzato con l'estensione G-01.

### D-05, decorrenza e ICD-10-IM

Il PDF non indica la decorrenza. Questa versione vale per le transizioni chiuse dal 2027,
anche se la segnalazione è del 2026: `anno` parte da 2027. In 2.12 e 2.13 un codice deve
comparire nella tabella ICD-10-IM comune a SIAR, ADI, SIOC e HOSPICE, scritto con il punto. Un
codice ICD-9-CM è un errore (`E_REFERENCE_DATA`).

### D-08, campi con una condizione

Riguarda 2.6, 2.7, 2.10-2.13 e 3.23-3.27, che il PDF introduce con "SE …". Se la condizione è
vera si segue il PDF: 2.6, 2.7, 2.10, 2.11, 3.23, 3.24 e 3.25 sono obbligatori; 2.12, 2.13, 3.26
e 3.27 sono facoltativi. Se è falsa il campo è facoltativo: è accettato sia vuoto sia compilato.

Per 3.24-3.27 su un record P l'autore sa che clinicamente non dovrebbero esserci, ma non è
noto se gli applicativi li valorizzino comunque. Per lo stesso motivo l'ordine delle date
(D-12) non li confronta quando la condizione è falsa.

Un campo compilato deve comunque contenere un valore valido: una data esistente, un'ora, un
codice ICD-10-IM.

### D-10, riattivazione ADI

3.19 è marcato SI, con l'istruzione "SE SETTING PROPOSTO = 11-12". È obbligatorio con 3.5
uguale a 11 o 12, nei record P e D. Con gli altri setting può restare vuoto. Se è compilato
vale 1, 2 o 9.

### D-11, chiusura e ingresso del setting definitivo

3.23, 3.24 e 3.25 sono obbligatori con tipologia D. La regola vale alla lettera anche con
setting 31 (decesso), per il quale serve quindi una data di ingresso.

### D-12, date e anno della transizione

Ordine ammesso, date uguali comprese: segnalazione (2.8), chiusura della valutazione (3.21),
chiusura del servizio (3.23), ingresso nel setting (3.25), primo accesso ADI/CP (3.27). Errore
`E_TEMPORAL_ORDER`. Le ore non entrano nel confronto. 3.23 e 3.25 si confrontano solo nel
record D, 3.27 solo nel record D con setting 11 o 12 (D-08).

Le prime 4 cifre dell'identificativo sono "l'anno di apertura della transizione": devono
essere l'anno di 2.8, `E_COT_TRANSITION_YEAR`.

### D-13, aziende erogatrici

Il PDF scrive "es. 501,…,509". Sono ammessi i dodici codici degli altri flussi: 501-509, 901,
912 e 952. L'operatore indica l'azienda dell'invio e i campi 1.1, 2.1 e 3.1 devono riportarla:
`E_NAMESPACE_VALUE_MISMATCH`.

## Scelte di formalizzazione

### D-06, identificativo e nome dell'assistito

- 1.3 è sempre obbligatorio. Con tipo 6 è la lettera A ripetuta 20 volte: `E_COT_ANONYMOUS`.
- 1.6 e 1.7 sono obbligatori "quando non disponibile il codice fiscale", cioè con tipo
  diverso da 1. ADI ha lo stesso testo e la stessa regola. Vale anche per il tipo 6, come
  confermato dall'autore.
- La forma dei codici non è descritta e non è controllata. Non sono eseguiti nemmeno i
  legami fra cittadinanza italiana e codice fiscale e fra codice sanitario e residenza in
  Veneto, come in ADI.

### D-07, residenza all'estero

"Se residente all'estero indicare 999999" (1.13). Il comune estero inizia con 999 (1.12). I
due campi devono essere coerenti in entrambi i versi: `E_COT_ABROAD_RESIDENCE`.

### D-09, tabelle non fornite

Si controlla solo la forma di comuni, Stati, cittadinanza, aziende di residenza, distretti
(1.15), STS11 (2.3), HSP11 (2.6) e specialità (2.7). Il PDF cita per i distretti
un'"appendice A" che non è nel documento: l'autore conferma che per 1.15 basta la forma.

### D-14, osservazioni sulla fonte

- Il decreto (p. 4) dice di compilare le proposte P "fino al campo 3.23"; il PDF di novembre
  chiede 3.23 solo con tipologia D. Vale il PDF: su un record P il campo può mancare.
- Nessuna fonte dice quale esito (3.20) deve avere un setting definitivo, né se le proposte
  idonee possono essere più di una. Non sono controllati.
- Le priorità fra setting multipli (3.5) non si possono verificare: il tracciato riporta solo
  il setting principale.
- In 2.14 il formato è scritto "GGMMAAA", ma il campo ha 8 caratteri: vale GGMMAAAA.

## Estensione della DSL

### G-01, chiave univoca con una condizione

Approvata dall'autore il 23 dicembre 2026 e realizzata. `unique_keys` confrontava tutti i
record di un tracciato. Ora ogni voce ammette `when`, una condizione sui campi dello stesso
record: sono confrontati solo i record che la soddisfano. Descrizione in
[SCHEMA_AUTHORING.md](../../SCHEMA_AUTHORING.md). Solo COT la usa; gli altri schemi non
cambiano.

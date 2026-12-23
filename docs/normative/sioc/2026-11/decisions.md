# SIOC novembre 2026: decisioni, ambiguità e gap della DSL

"Decisa dall'autore" indica una risposta del 23 dicembre 2026 o una decisione
precedente citata. Le altre voci sono scelte di formalizzazione: "da confermare"
segnala quelle che richiedono una valutazione di dominio.

## Decise dall'autore

### D-01, tracciati 4.1 e 4.2 (DEC-SIOC-SCOPE-01)

Il PDF li dichiara ancora "a cura di Azienda Zero" (p. 9). Il profilo operativo
contiene quindi solo 1, 2 e 3; lo schema completo formalizza tutti e cinque.

### D-02, chiavi, riferimenti e storico (DEC-SIOC-SCOPE-01, DEC-SIOC-HIST-02-A01)

- Chiavi: i campi marcati X. Sono le stesse di aprile.
- Invio mensile a ricopertura dall'inizio dell'anno, con la stessa policy storica di
  aprile: un record approvato non cambia e non sparisce.
- Il tracciato 2 richiede l'1; il 3 richiede l'1 e il 2. Se manca il padre c'è un solo
  `E_MISSING_PARENT_RECORD` per riferimento e gli altri confronti non si applicano.
- Un'anagrafica senza ricovero è ammessa e segnalata come confronto non applicabile.
- DEC-SIOC-SCOPE-01, punto 5, limitava la seconda passata di aprile a chiavi e
  riferimenti. Il PDF chiede ora controlli fra 3 e 2 (decesso) ed età: la seconda
  passata del nuovo profilo li esegue. La decisione resta valida per aprile.
- Il nuovo formato ha un archivio separato, `storico-sioc-2026-11`, ed è predefinito.

### D-03, 3.19 assistenza infermieristica

La fonte dice "Codificare alla dimissione solo se l'esito è diverso dal decesso" (p. 6).
L'autore ha deciso: chi non ha ricevuto prestazioni e non è deceduto ha 20 zeri, che
non sono mai un errore; vale anche la nuova regola degli spazi. Quindi:

| Valutazione | Spazi | 20 zeri | Almeno un 1 |
|---|---|---|---|
| Ricovero | errore | ammessi | ammesso |
| Dimissione, paziente vivo | errore | ammessi | ammesso |
| Dimissione per decesso | ammessi | ammessi | errore |

Le posizioni da 17 a 20 sono sempre 0. L'esempio stampato nel PDF ha 19 caratteri: vale
la lunghezza del campo, 20.

### D-05, 3.34 scala di Barthel

"Se (valore data di ricovero – anno di nascita) >= 19" (p. 7) è letto come differenza
fra anni. Da 19 in su il campo è obbligatorio; sotto è libero e, se c'è, si controlla
solo il valore. Senza data di nascita, cioè per gli anonimi, non è richiesto. Con il
decesso vale 999, e 999 è ammesso solo nel decesso.

### D-06, controlli non scritti in modo esplicito nella fonte

L'autore li ha attivati tutti e quattro (stato DERIVATA):

- 2.4 non successiva a 2.5.
- Con 2.12 = 1, 2.10 è obbligatorio e uguale a 1.13 più 1.14.
- Con 2.2 = 07 o 08, nella valutazione al ricovero 3.5 vale R83. I pazienti COVID con
  un'altra provenienza non si riconoscono dal file.
- 3.2 non si ripete nella stessa azienda, nemmeno fra ricoveri diversi: `unique_keys`
  su 3.2 e 3.35. Il controllo vale nell'invio, che contiene tutto l'anno.

### D-14, obblighi condizionati

- 1.2 è sempre obbligatorio, anche con tipo 09, come in SIAR D-12.
- 1.4 è obbligatorio con tipo 04 e vietato negli altri casi (come ad aprile).
- 1.6: la fonte lo prevede "per i soli residenti in Veneto" senza vietarlo agli altri.
  È vietato solo con anonimato. Le 9 cifre richieste ad aprile non sono nella fonte.
- 2.11 è obbligatorio con 2.12 = 2 e vietato con 2.12 = 1, "totalmente a carico del
  SSR" (condizione di aprile, confermata allora).
- 2.26 è facoltativo, quindi non è richiesto con 2.25 = 1; è vietato con 2.25 = 2. Ad
  aprile era obbligatorio con 2.25 = 1. Se c'è, ha regione, ASL e codice STS11: 3 cifre,
  3 cifre e 6 caratteri (confermato dall'autore il 23 dicembre 2026).
- 2.29, 2.30 e 2.31 seguono le condizioni scritte a p. 4. La "regione inviante" è 050,
  la prima metà di 2.49. Dove la condizione non vale, un valore presente non è un errore.

## Scelte di formalizzazione

### D-04, numero della scheda di ricovero

Per i ricoveri dal 2026: 8 cifre, le ultime 6 diverse da zero, le prime 2 uguali
all'anno di ricovero. Per i ricoveri del 2025 l'ID resta quello già assegnato: si
controlla solo che non sia tutto zeri. La regola è scritta su 2.1; 1.1 e 3.1 vi sono
legati dalla chiave, quindi un errore è segnalato una volta sola.

### D-07, numerici non valorizzati

Regola generale 2, in rosso nella fonte: spazi, non zeri. 3.25 alla dimissione e
3.26-3.32 al ricovero devono essere vuoti; gli zeri, prima corretti, sono ora errore.
Il significato di zero resta distinto: 00 infezioni alla dimissione è un valore.

### D-08, codici azienda

Fonte: 1.17, 2.49 e 3.35, "(050501,…)", senza elenco. Lo schema accetta 050 più i
dodici codici di CAD e SIAR (501-509, 901, 912, 952). Confermato dall'autore il 23
dicembre 2026. Un'azienda fuori elenco è rifiutata.

### D-09, tabelle non fornite

Regioni, aziende di residenza e di provenienza, comuni, stati esteri, cittadinanze,
STS11, HSP11, RIA11, UDO ed enti gestori: si controlla solo la forma. Dal testo è
ricavata la coerenza della residenza (DERIVATA): regione, azienda e comune valgono 999
insieme, per l'estero e per i senza fissa dimora.

### D-10, ICD-10-IM e ICPC

ICD-10-IM: tabella di transcodifica 2025 Delta 1.0, Testo Revisionato (TR), indicata
dall'autore il 23 dicembre 2026, 12.735 codici. I codici hanno il punto, decisione
dell'autore per SIAR; senza punto risultano assenti dalla tabella. La fonte prescrive le
sotto-classificazioni, e la tabella contiene solo codici al massimo dettaglio. Per
3.5-3.7 la fonte rimanda alla scheda SVaMA: vale l'elenco ICPC di ADI-05, 233 codici
(DERIVATA). Codice assente: `E_REFERENCE_DATA`.

Il TR corregge tre codici dell'edizione precedente: Z58.30, Z58.31 e Z58.39 (tumore della
mammella in anamnesi) diventano Z85.30, Z85.31 e Z85.39. L'autore ha approvato il 23
dicembre 2026 lo stesso passaggio per SIAR e ADI: i tre flussi usano una sola tabella.

La data di entrata in vigore non è verificata sul singolo record: la sceglie chi usa la
versione. Un file di dimissioni 2026 inviato per il 2027 è rifiutato da G-02.

### D-11, CIPI

Fonte: 2.38-2.48, p. 4. Si usa l'elenco sistematico CIPI 2025 Delta 1.0, fornito
dall'autore il 23 dicembre 2026. Valgono le 12.962 voci "Codificante", tutte nella forma
`39.9A.10`; le 5.194 rubriche, più corte, non sono codici da inviare. I punti fanno parte
del codice, che riempie gli 8 caratteri del campo. Codice assente: `E_REFERENCE_DATA`.

La tabella di transcodifica ICD-9-CM/CIPI contiene gli stessi 12.962 codici.

### D-12, diagnosi

2.33-2.37 sono NBB senza una condizione scritta, quindi facoltativi; la fonte non chiede
di compilarli in ordine. "Non è possibile indicare la stessa diagnosi più volte" diventa
un confronto per ognuna delle 15 coppie, che indica il campo ripetuto.

### D-13, cognome e nome

"In lettere maiuscole": sono rifiutate le minuscole da a a z. Una minuscola accentata
non è rilevata.

### D-15, note sui domini

- 3.17 non prevede un valore per il decesso: 0 o 1 anche in quel caso.
- 3.21: sono ammessi 00, 10, 15 e 25, più 99 se 2.7 = 8 (deciso dall'autore il 23 dicembre
  2026). Il vincolo dell'autore guarda solo 2.7, quindi 99 è ammesso anche nella
  valutazione al ricovero di chi poi è deceduto. Nella dimissione per decesso 99 resta
  dovuto, come scrive la fonte (p. 6).
- 3.22: la fonte non elenca i valori. È accettato ogni numero di due cifre.
- 2.27: i casi delle assenze sotto le 24 ore non si ricavano dal file.
- Non sono scritte, e non sono controllate, relazioni fra 3.4 e le date del ricovero, né
  l'obbligo di una valutazione di ricovero e una di dimissione per scheda.

### D-16, dimissione per decesso

"Deceduto" significa 2.7 = 8 e 3.3 = 2: la valutazione al ricovero dello stesso paziente
conserva i suoi valori. Solo 3.21 ammette 99 anche lì (D-15). Il controllo vale nei due sensi: con il decesso il codice (99, 9 o
999) è dovuto, senza decesso è vietato.

- 3.8 dice sia "Sono omessi in caso di dimissione per decesso" sia "compilare con 99": vale
  la seconda, perché il campo è obbligatorio ed è scritta per tutti i campi Barthel.
- 3.24 = 00 è "consentito solo in caso di dimissione per decesso". Il contrario, 00 dovuto
  nel decesso, è derivato da "00 (= morte)", come ad aprile.
- 3.26 = 4 è legato a 2.7 = 8 in entrambi i sensi (DERIVATA).

### D-17, tracciati 4.1 e 4.2

Nello schema completo: 4.18 non successiva a 4.19, un atto revocato ha la data di fine
validità, l'atto revocante è nell'invio, ogni atto trova la sua UDO. Sono le regole di
aprile. 4.28 parla di un atto precedente che nessun campo identifica.

### D-18, stato della fonte

Il titolo interno del PDF è `SIOC_tracciato_regionale_20261001_v06_bozza_ICD10`. L'autore
ha confermato il 23 dicembre 2026 che il documento è quello definitivo.

## Gap della DSL

G-02 è chiuso. G-01 resta aperto: può far passare un errore, mai rifiutare un dato corretto.

### G-01, coerenza della diagnosi con sesso ed età

- Requisito: 2.32, p. 4. Il sesso (1.10) e l'età devono essere ammessi dal codice.
- Perché manca: il formato prevede `metadata_bindings` in `reference_data`, ma il compiler
  lo rifiuta con `UnsupportedConstruct`. La tabella ICD-10-IM, inoltre, non ha sesso né età.
- Alternativa scartata: elenchi di codici per sesso dentro le regole. Copierebbero una
  tabella normativa nello schema, e la fonte dei valori manca comunque.
- Proposta: completare `metadata_bindings`. Input: codice, attributo del dataset, campo o
  valore derivato da confrontare. Esito: vero, falso o indeterminato, con le regole già in
  uso per i dati mancanti. In compilazione: attributo dichiarato e tipo compatibile.
- Compatibilità: gli schemi attuali hanno la lista vuota e non cambiano.
- Test: codice ammesso e non ammesso per sesso, estremi dell'età, attributo assente, età
  non calcolabile.
- Prima di decidere serve una tabella con questi attributi.

### G-02, data di dimissione e periodo dell'invio (chiuso)

- Requisito: p. 9, "deve essere inviata l'attività dall'inizio dell'anno fino alla fine
  della fase". 2.6 sta quindi fra il 1° gennaio e l'ultimo giorno del mese inviato.
- Estensione approvata dall'autore il 23 dicembre 2026: l'asserzione `derived_compare`
  accetta `{"parameter": "…"}`, con la capability `parameters.compare.v1`. La descrive
  [SCHEMA_AUTHORING](../../../SCHEMA_AUTHORING.md).
- Regola `SIOC-2-PERIOD`, errore `E_SIOC_REPORTING_PERIOD`: anno di 2.6 uguale a quello
  dell'invio, mese non successivo. Un solo errore per record.
- LocalOnly non conosce il periodo e conta la regola fra quelle non eseguite.
- Gli altri schemi non usano l'operando e non cambiano.

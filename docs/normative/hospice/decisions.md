# HOSPICE novembre 2026: decisioni, punti aperti ed estensioni della DSL

"Deciso dall'autore" indica una risposta del 23 dicembre 2026. Le altre voci sono
scelte di formalizzazione ricavate dal PDF; "da confermare" segnala quelle che
richiedono una valutazione di dominio.

## Decise dall'autore

### D-01, invio e storico

Il PDF non parla di invio. L'autore ha precisato:

- il record nasce alla dimissione del paziente;
- l'invio è trimestrale e non cumulativo: ogni trimestre contiene solo i propri dati, a
  differenza di SIAR e ADI;
- un invio contiene una sola azienda erogatrice;
- dello storico, per ora, si controlla solo che le chiavi primarie dei due tracciati non si
  ripetano fra trimestri.

L'operatore indica `azienda` (sei cifre, per esempio 050503), `anno` e `trimestre` (da 1 a
4). Senza uno dei tre valori il controllo completo non parte. Ne seguono questi controlli,
tutti DERIVATA:

- la dimissione (43) cade nel trimestre inviato: `E_HOSPICE_REPORTING_PERIOD`, con
  l'estensione G-01;
- il campo 17 di ogni record è l'azienda dell'invio: `E_NAMESPACE_VALUE_MISMATCH`;
- una chiave già approvata in un altro trimestre, anche di un altro anno, è un errore anche
  se il record è identico: `E_HOSPICE_KEY_ALREADY_SENT`, con l'estensione G-02. Il messaggio
  dice in quale trimestre si trova. L'unicità vale dentro l'azienda e dentro l'archivio
  scelto.

Regole per gli invii:

- il primo invio è accettato con i suoi dati, senza l'invio vuoto iniziale di SIOC;
- lo stesso trimestre si può inviare di nuovo e sostituisce il precedente, anche se un
  trimestre successivo è già approvato. Una chiave tolta con il nuovo invio torna libera;
- un record omesso rispetto a un invio precedente non è segnalato, perché l'invio non è
  cumulativo.

`trimestre` esiste in HOSPICE e in COT. CAD e SIAR hanno già un loro parametro `quarter`, che
resta com'era. I nomi dei parametri sono in italiano perché il desktop li mostra come
etichette dei campi.

### D-02, `XXXXXXX`

Vale alla lettera. È ammesso in 32, 33, 34, 40 e 41, dove il PDF lo prevede. In 31, 38 e
39 è un errore, anche se il ricovero è per motivo non clinico.

### D-03, controlli non scritti nel PDF

Attivati (stato DERIVATA):

- 27 non successiva a 28, 28 non successiva a 20, 20 non successiva a 43. Date uguali
  sono ammesse. Errore `E_TEMPORAL_ORDER`.
- Ogni anagrafica ha la sua presa in carico. Il contrario è ricavato dalla chiave che il
  PDF chiama "per l'unione" dei due tracciati. Errore `E_RELATED_RECORD_MISSING`.

Non attivato: la coerenza fra il motivo prevalente (30) e i motivi non clinici (33, 34).
Un ricovero con motivo 2 e 33 = `XXXXXXX` è accettato.

### D-04, residenza all'estero

L'autore chiede di seguire il PDF, senza adeguarsi agli altri flussi. Il PDF dice che per
i residenti all'estero la regione vale 999 (13), l'azienda vale 999 (14) e il comune è 999
più il codice dello Stato (15). Se uno dei tre campi indica l'estero, lo devono indicare
anche gli altri. I senza fissa dimora, previsti in SIOC, qui non sono citati.

## Scelte di formalizzazione

### D-05, codici ICD-10-IM

Si usa la tabella comune agli altri flussi: 2025 Delta 1.0, Testo Revisionato, 12.735
codici con il punto. Codice assente: `E_REFERENCE_DATA`.

- Le tabelle 1 e 2 elencano i codici "più frequenti", quindi non limitano la scelta: nei
  campi vale ogni codice ICD-10-IM.
- Sei dei 96 codici della tabella 1 mancano dalla tabella ministeriale, che li vuole con un
  carattere in più: R40.20, L89.0, L89.1, L89.2, L89.3 e L89.9. Sono accettati nei campi
  dei segni e sintomi clinici (31, 32, 38-41), come in ADI-04. In 29, 33 e 34 no.
- La fonte non vieta di ripetere lo stesso codice in due campi: non è controllato.

### D-06, dimissioni prima del 2027

La regola 4 (p. 3) impone ICD-10-IM per le dimissioni dal 1° gennaio 2027. Il tracciato
precedente, con ICD-9-CM, non è stato fornito. I campi chiedono ICD-10-IM senza eccezioni,
quindi un codice ICD-9-CM è sempre un errore. L'autore ha confermato la decorrenza del PDF,
"indipendentemente dalla data di ricovero": un ricovero del 2026 è ammesso, una dimissione
precedente al 2027 no. Il parametro `anno` parte da 2027.

### D-07, identificativo dell'assistito

- 2 è sempre obbligatorio, come scrive il PDF, anche con tipo 9 "non disponibile". Per SIAR
  e SIOC l'autore ha deciso lo stesso.
- 4 è obbligatorio con tipo 4. Con gli altri tipi il PDF non lo vieta, quindi è accettato.
- 5 e 6 sono previsti per i residenti in Veneto. La fonte non li vieta agli altri.
- La forma del codice fiscale e degli altri codici non è descritta: non è controllata.

### D-08, cognome e nome

"In lettere maiuscole, senza caratteri speciali, fatto salvo l'apostrofo". Sono ammessi
lettere maiuscole, apostrofo e spazio. L'errore scatta con minuscole, cifre, trattini e
altri segni. Le maiuscole accentate sono accettate, perché la fonte non dice se siano
caratteri speciali. Confermato dall'autore il 23 dicembre 2026.

### D-09, tabelle non fornite

Per cittadinanza, regioni, azienda di residenza, comuni, Stati esteri, STS11 e MRA si
controlla solo la forma. In 17 il PDF porta solo un esempio (050501): l'autore ha scelto le
dodici aziende di SIAR e SIOC, cioè 050 più 501-509, 901, 912 o 952. Un'altra azienda è un
errore.

### D-10, tariffa giornaliera

Cinque cifre, punto e due decimali (`00250.00`), da 0.01 a 99999.99. Zero è un errore. La
corrispondenza con la tariffa vigente alla dimissione non si può controllare: manca il
tariffario.

### D-11, macroprestazioni

Le prime 10 posizioni contengono 1 o 2, le altre 10 restano a spazi. Una posizione vuota fra
le prime 10 è un errore, perché la fonte dà un valore anche alla prestazione non erogata.

### D-12, chiave

Identificativo, struttura STS11 e anno di ricovero, i campi marcati X. Lo stesso
identificativo vale quindi in un'altra struttura o in un altro anno. L'anno (23) deve
essere quello della data di ricovero (20), errore `E_HOSPICE_ADMISSION_YEAR`.

## Estensioni della DSL

### G-01, trimestre della data di dimissione

Approvata dall'autore il 23 dicembre 2026 e realizzata. Una regola sapeva confrontare anno e
mese di una data con un parametro, ma non ricavarne il trimestre. Il nuovo valore derivato
`calendar_quarter` restituisce un intero da 1 a 4 da un campo data dello stesso tracciato;
serve la capability `derived.calendar_quarter.v1`. La descrive
[SCHEMA_AUTHORING.md](../../SCHEMA_AUTHORING.md). La usa anche COT.

### G-02, unicità delle chiavi fra trimestri

Approvata dall'autore il 23 dicembre 2026 e realizzata. Il confronto fra invii
(`persistence.cross_run.v1`) conosceva solo il mese; gli archivi trimestrali di CAD e SIAR
ammettono la stessa chiave in più trimestri. `cross_run_validation` accetta ora
`quarter_parameter` al posto di `month_parameter`, solo con la modalità
`reject_previously_seen`. SIOC conserva schema, archivio e risultati.

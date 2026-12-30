# SIAR: decisioni, ambiguità e gap della DSL

Posizioni riferite al PDF. "Oggi" indica il comportamento dello schema candidato.

## Decise dall'autore

### D-04, soggetto richiedente su due caratteri (22 dicembre 2026)

A, pos. 157, p. 6: il campo è lungo 1 ma ammette il valore 10. L'autore ha
deciso di portarlo a 2 caratteri e di spostare di 1 tutti i campi successivi.
Vale l'allineamento dei numerici: da `00` a `09`, poi `10`. Il record A passa da
256 a 257 byte, quindi un file prodotto con il layout del PDF viene rifiutato
con `E_RECORD_LENGTH`. L'autore ha confermato che il tracciato è stato adattato a
257 byte.

Con il valore 10 rappresentabile lo schema controlla anche che la PIC sia aperta
dal 01/01/2027 e che la modalità di conclusione 96 abbia data 31/12/2026.

### D-02, chiavi dei tracciati A e B (22 dicembre 2026)

I campi marcati CAMPO CHIAVE non identificano l'assistito né l'evento: due
persone prese in carico lo stesso giorno nella stessa struttura risultavano
duplicate. L'autore ha deciso:

- A: i 4 campi marcati più l'identificativo dell'evento (pos. 210).
- B: i campi marcati, senza la data di fine trattamento (pos. 29) perché è
  facoltativa, più l'identificativo dell'evento (pos. 143), che la fonte indica
  come collegamento fra i tracciati. Sono 9 campi.
- C: i 4 campi marcati, invariati.

Tutti i componenti sono obbligatori, quindi il gap G-02 non riguarda più SIAR.
Due record B dello stesso evento che differiscono solo per la data di fine
trattamento o per il progressivo sono duplicati. L'unicità del progressivo è in D-18.

### D-03, campi obbligatori di sospensione e conclusione in B (22 dicembre 2026)

Sospensione (pos. 108, 116, 124), conclusione (133, 141) ed esiti al congedo
(175) sono OBB nella fonte. L'autore ha deciso di applicarli sempre, alla
lettera. Di conseguenza un record B senza sospensione o senza conclusione è
rifiutato con `E_REQUIRED_FIELD`, anche se la presa in carico è ancora in corso:
in quel caso le date normalmente mancano e l'autore ha confermato il rifiuto. Vale
anche per un assistito dimesso che non ha mai avuto sospensioni.
Per gli esiti la descrizione dice "da compilare solo al congedo" (p. 14).

### D-05, evento di B assente da A (22 dicembre 2026)

L'invio è cumulativo (D-15), quindi ogni evento di B deve avere il suo record A
nello stesso invio. Se manca, l'errore è `E_RELATED_RECORD_MISSING`, segnalato una
volta sola; gli altri confronti con A diventano non applicabili. Se manca l'intero
tracciato A il controllo è non valutabile, come in CAD.

### D-15, invio trimestrale e storico (22 dicembre 2026)

Il PDF non indica la modalità di invio. L'autore ha precisato che il record SIAR
nasce all'ammissione, non alla dimissione come in SIOC, e che l'invio è
trimestrale e cumulativo come in CAD. Ha poi chiesto di attivare lo stesso
meccanismo storico e di approvazione. Lo schema lo dichiara con le primitive di
CAD, senza modifiche al motore:

- Un archivio per azienda, con periodo anno e trimestre. L'azienda di erogazione
  di A (pos. 16) e C (pos. 8) deve coincidere con quella dell'invio.
- Gli invii approvati sono immutabili e richiedono approvazione esplicita.
- Un file presente è completo: un progressivo di B non più inviato risulta
  annullato nel confronto con l'invio precedente.
- Il file C può mancare solo con consenso esplicito. Il file A è sempre
  necessario, perché le regole di B lo leggono.
- Un progressivo di B già usato per un evento non può passare a un altro
  (`E_SIAR_HISTORICAL_PROGRESSIVE_REUSE`), nemmeno dopo un annullamento.

Non è dichiarato il legame fra evento e assistito (A, pos. 210 e 120): bloccherebbe
la correzione di un identificativo provvisorio (D-18).

### D-17, aziende di erogazione (22 dicembre 2026)

La fonte chiede il codice dell'Azienda Sanitaria o Ospedaliera senza elencare i
valori. L'autore li ha indicati: le nove ULSS già usate in CAD (501-509), 901
Azienda Ospedaliera di Padova (AOPD), 912 Azienda Ospedaliera di Verona (AOUIVR)
e 952 Istituto Oncologico Veneto (IOV). Valgono per l'azienda di erogazione in A
(pos. 16), B (pos. 4) e C (pos. 8) e per il parametro dello storico. Azienda di
residenza e azienda pagante restano verificate solo nella forma, perché possono
essere fuori regione.

### D-01, stato della fonte (22 dicembre 2026)

Il titolo interno del PDF contiene "bozza_icd10". L'autore ha confermato che il
documento è il tracciato definitivo.

### D-09 e D-10, controlli sui codici (22 dicembre 2026)

Per i codici di tutte le tabelle l'autore chiede il solo controllo sintattico.
Fanno eccezione i campi ICD-10 (A, pos. 243 e 250; B, pos. 176 e 183): il codice
deve comparire nella tabella di transcodifica. Non si verifica la coerenza clinica
con gli altri dati.

L'autore ha fornito tre tabelle, lette da `docs/verification/build_icd10_membership.py`:

| Tabella | Codici ICD-10-IM | Uso in SIAR |
|---|---|---|
| ICD-9-CM → ICD-10-IM, versione 2025 Delta 1.0, Testo Revisionato | 12.735 | tutti e quattro i campi, che sono patologie |
| ICPC → ICD-10-IM | 229, tutti già nella prima | nessun campo SIAR ammette codici ICPC |
| Segni e sintomi clinici | 103, tutti già nella prima | nessun campo SIAR è un segno o sintomo |

- I simboli `†` e `*` (481 codici) indicano il ruolo del codice e non ne fanno
  parte: sono tolti.
- I codici si scrivono con il punto (`I69.351`), per decisione dell'autore: il PDF
  non lo dice. Il codice più lungo occupa così proprio 7 caratteri. Senza il punto
  il codice risulta assente dalla tabella.
- La tabella contiene i codici al massimo dettaglio, quindi il lookup lo impone. Il
  PDF consente codici meno dettagliati nelle PIC riaperte con soggetto richiedente
  10: solo lì sono ammesse anche le categorie, ricavate troncando i codici della
  tabella (stato DERIVATA).
- In B la nota del PDF non prevede questa eccezione, quindi vale sempre la tabella.

Codice assente: `E_REFERENCE_DATA`. Un aggiornamento della tabella cambia l'hash
dello schema e richiede una nuova versione. La tabella dichiara validità dal
01/01/2027 al 31/12/2028 e licenza CC BY-NC-ND 4.0: nel progetto entrano solo i
codici, senza titoli.

Il 23 dicembre 2026 l'autore ha approvato il passaggio al Testo Revisionato, che corregge
Z58.30, Z58.31 e Z58.39 in Z85.30, Z85.31 e Z85.39. La versione dello schema resta la
stessa perché non è stata distribuita. Il passaggio non è stato provato su un archivio
con invii già approvati.

### D-18, evento e progressivo record (22 dicembre 2026)

Fonte: A, pos. 210; B, pos. 143 e 155. L'evento identifica l'episodio di presa in
carico, il progressivo il singolo record B ("univoco assoluto per il tipo record").
L'autore ha approvato l'estensione `unique_keys` e il suo uso qui:

| Regola | Primitiva | Esito |
|---|---|---|
| Un evento compare una sola volta in A, quindi non può appartenere a due assistiti | `unique_keys` | `E_SIAR_DUPLICATE_EVENT` |
| Un progressivo compare una sola volta in B | `unique_keys` | `E_SIAR_DUPLICATE_PROGRESSIVE` |
| Un progressivo già approvato non passa a un altro evento | storico | `E_SIAR_HISTORICAL_PROGRESSIVE_REUSE` |
| Variazione: stesso progressivo, dati diversi | storico | aggiornamento, anche se cambia la chiave |
| Cancellazione: la fonte non ha un campo per il tipo di operazione | storico | record non più inviato, annullato |

L'autore ha confermato che dopo la chiusura e la riapertura di una PIC l'evento
cambia, quindi A non contiene due volte lo stesso evento.

Limiti accettati:

- Lo stesso record rinviato con un altro progressivo risulta un annullamento più
  un inserimento.
- Un evento già approvato può passare a un altro assistito in un invio successivo:
  bloccarlo impedirebbe di correggere un identificativo provvisorio.
- L'unicità vale nell'archivio di una azienda, non fra aziende.

### D-06, passaggio da ICD-9 a ICD-10 (confermata il 22 dicembre 2026)

"Dal 2027" è riferito alla data di apertura della PIC. La fonte chiude al
31/12/2026 le PIC in corso e le riapre nel 2027, quindi una PIC aperta nel 2026
non prosegue nel 2027. In A, ICD-9 è obbligatorio fino al 2026 e vietato dal
2027; ICD-10 principale è obbligatorio dal 2027. La presenza di ICD-10 in PIC
precedenti non è segnalata, perché la fonte non la regola.

### D-07, conferma della valutazione precedente (confermata il 22 dicembre 2026)

Con conferma 1 "i campi successivi relativi all'evento Rivalutazione non devono
essere inviati" (B, pos. 54). Lo schema include le pos. 55-77, 176 e 183, che
descrivono la rivalutazione, anche se alcune sono OBB. Restano fuori gli esiti in
uscita (78-103) e i punteggi SVAMA (167-173), che si possono inviare. L'autore ha
confermato entrambe le parti.

### D-11, punteggi SVAMA (22 dicembre 2026)

A, pos. 232-238; B, pos. 167-173: "NBB in presenza di SVAMA". Se valorizzati, sono
i punteggi presi da una scheda SVAMA. La valutazione riguarda le persone anziane e
può non essere fatta, quindi i campi sono facoltativi.

## Interpretazioni e limiti accettati

L'autore ha chiuso i punti aperti il 22 dicembre 2026. Ogni modifica successiva a
un invio approvato richiede una nuova versione dello schema.

### D-08, data della riunione finale

Il dato mancante è scritto con dieci 9, ma il campo ha 8 caratteri (B, pos. 125).
Per decisione dell'autore si accetta `99999999` e si rifiutano gli spazi.

### D-09, forma dei codici ICD

La fonte dice "ICD9-CM (5 digit)" su 6 caratteri e "ICD10-CM (7 digit)", mentre
le note citano ICD-10-IM. Per ICD-10 vale il lookup descritto sopra. Per ICD-9 la
fonte non dice se il punto va scritto: lo schema accetta lettere maiuscole, cifre e
punto, senza spazi interni.

### D-10, tabelle di codifica e coerenze ricavate

Mancano le tabelle di regioni, aziende, comuni, strutture, cittadinanze e ICF:
lo schema controlla solo la forma. Per ICF accetta b, s, d, e seguite da una
cifra da 1 a 9. Dal testo sono ricavate anche queste coerenze: residenza estera
con 999 in regione e azienda e comune che inizia per 999; scala n presente se è
presente l'esito n, in ingresso e in uscita.

### D-11, NBB senza condizione verificabile

Data richiesta accoglimento (A, 224) e azienda pagante (A, 240) sono condizionate,
ma nessun campo dice se la condizione vale. Restano facoltative.

### D-12, identificativo dell'assistito

È sempre obbligatorio, anche con tipologia 9, "non disponibile" (A, pos. 120 e
140), per decisione dell'autore. La fonte non dice che cosa scrivere. Si verifica solo il formato esplicito, 11 cifre
con tipologia 4.

### D-13, durata media giornaliera

Per decisione dell'autore, da `00,5` a `24,0` a passi di mezz'ora, con la virgola. Lo
zero iniziale segue l'allineamento dei numerici. È un elenco di 48 valori: il
tipo decimale del motore richiede il punto e due decimali.

### D-14, collegamento fra PIC chiusa con 96 e PIC riaperta con 10

La fonte lo richiede (B, pos. 141), ma nessun campo della nuova PIC indica la
precedente. L'autore ha confermato che l'identificativo dell'evento cambia, quindi
nemmeno quello le collega. La regola non è eseguita: limite accettato.

### D-16, osservazioni sulla fonte

- Il divieto fra autonomia 3 e mobilità 1 o 2 è scritto solo per A. In B non è
  applicato.
- C conta le ore dei tecnici della riabilitazione psichiatrica, che non
  compaiono fra i professionisti di A.
- Nessuna relazione d'ordine fra le date è scritta nella fonte, quindi non è
  controllata. L'autore accetta il limite.

## Gap della DSL

Nessuna estensione è stata implementata.

### G-01, unicità fuori dalla chiave: risolto

`record_key` è unica per tracciato. Con l'approvazione dell'autore il formato 3
accetta ora `unique_keys`, facoltativo e descritto in
[SCHEMA_AUTHORING.md](../../SCHEMA_AUTHORING.md). CAD lo usa solo nel
candidato 2, per il progressivo di C e D; il candidato 1 e SIOC restano identici.

### G-02, chiave con un componente vuoto (non riguarda più SIAR)

Se un componente della chiave è vuoto, il motore non verifica l'unicità di quel
record e l'esecuzione risulta incompleta. Con la decisione D-02 nessun componente
facoltativo resta nelle chiavi SIAR, quindi non serve alcuna estensione.

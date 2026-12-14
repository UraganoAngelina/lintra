# Checklist per l'uso di dati reali

U-OPS-09, gate G-REAL. Data 14 dicembre 2026.

Lintra non attesta autorizzazioni aziendali e non le controlla. Questa pagina
elenca cosa va chiarito con l'azienda **prima** di caricare in Lintra dati
personali o lavorativi reali, e collega ogni domanda a quello che il software
fa davvero con quei dati. Le risposte le danno l'operatore e l'azienda; il
progetto non le presume ([ADR-MIG-004](adr/ADR-MIG-004.md), D02).

## Quando si applica

| Uso | Checklist |
|---|---|
| Sviluppo, test, CI, benchmark, demo, screenshot, prove della GUI con dati sintetici | Non si applica. Nessun blocco |
| Installazione e prova del pacchetto con dati sintetici | Non si applica |
| Validazione, storico CAD, SIOC cross-run o export su file forniti dall'organizzazione che contengono dati personali o lavorativi | Si applica, prima del primo uso, per ogni insieme di dati e finalità |
| Cambia un elemento già chiarito (nuovo collega, nuova postazione, nuova destinazione degli export, nuovo tipo di dati) | Si applica di nuovo alla voce cambiata |

I dati reali non vanno mai in Git, CI, fixture, chat, screenshot o issue,
anche quando il trattamento operativo è autorizzato (ADR-MIG-004).

## Cosa fa Lintra con i dati

Fatti del software su cui si appoggiano le domande, con la fonte:

- Lintra elabora sul PC e non ha rete propria: nessun server, cloud,
  telemetria o aggiornamento automatico ([uso interno](INTERNAL_USE.md));
- questo non vuol dire che ogni copia resti sul PC. L'operatore può salvare
  report su cartelle condivise (dopo avviso e conferma) e spostare backup o
  archivi dove vuole; Lintra non rileva se una cartella locale è
  sincronizzata da altro software, per esempio un client cloud
  ([destinazioni](EXPORT_DESTINATIONS.md), «Servizio comune»);
- le cartelle `archives`, `spool` e `backups` sotto `%LOCALAPPDATA%\Lintra`
  sono private dell'account (DACL utente/System; 0700 su Linux), U-OPS-03;
- Lintra non cifra archivi, report o copie: l'HMAC protegge le chiavi
  primarie nello storico, non i valori dei campi; nessuna password propria
  (D03);
- la chiave comune è un file di 32 byte scelto dall'operatore; chi ha la
  chiave e l'archivio può leggere lo storico
  ([custodia](KEY_CUSTODY_RECOVERY.md));
- nessuna cancellazione automatica: archivi, report, backup e spool rimasti
  dopo un crash restano finché l'operatore non li gestisce; nessuna
  cancellazione sicura promessa ([gestione manuale](MANUAL_DATA_MANAGEMENT.md),
  D05);
- gli export vanno dove li salva l'operatore; per una cartella condivisa c'è
  avviso e conferma, non un divieto ([destinazioni](EXPORT_DESTINATIONS.md),
  D04);
- Lintra non registra chi ha aperto un archivio o un report e non distingue
  gli utenti oltre l'account OS.

## Le domande

Una voce è chiusa quando ci sono entrambe le cose:

1. **la risposta dell'azienda** per questo uso, con un riferimento
   (documento, nota, persona e data);
2. **la verifica che le condizioni poste siano attuate** dove i dati verranno
   trattati: chi ha controllato, cosa e quando. Esempio: se l'azienda chiede
   il disco cifrato, la voce si chiude quando la cifratura risulta attiva su
   quella postazione, non quando la richiesta è scritta.

Un diniego, o una condizione non ancora attuata, lascia la voce aperta. Una
voce «non applicabile» va motivata dall'azienda. Tutto questo si conserva
**fuori dal repository**: contiene informazioni dell'organizzazione. Nel
repository resta solo questo modello.

| ID | Da chiarire con l'azienda | Perché conta in Lintra | Evidenza da conservare |
|---|---|---|---|
| R-01 | Chi autorizza il trattamento di questo insieme di dati con Lintra, per quale finalità | Il progetto non attesta autorizzazioni (D02, ADR-MIG-004) | Riferimento dell'autorizzazione: chi, cosa, finalità, data |
| R-02 | Quali persone possono usarlo, e con quale account OS ciascuna | Lintra separa i dati solo per account OS; non ha login propri | Elenco delle persone autorizzate e dei relativi account |
| R-03 | Su quali postazioni: PC aziendale, sistema operativo, disco | Lintra elabora e salva le sue cartelle sul disco locale; la build Linux è personale e non ufficiale (D14) | Postazioni ammesse; protezioni richieste dall'azienda (per esempio la cifratura del disco), che Lintra non fornisce, e verifica che siano attive |
| R-04 | Se i dati possono stare in chiaro nella cartella dell'account (`archives`, `spool`, `backups`, `config`) | Lintra non cifra (D03); le cartelle sono private dell'account | Conferma della posizione ammessa; se è richiesta una protezione aggiuntiva, verifica che sia attiva |
| R-05 | Chi custodisce la chiave comune e chi ne riceve una copia | Chi ha chiave e archivio legge lo storico; nessuna rotazione | Custode della copia di riferimento, Key ID, elenco delle copie per account |
| R-06 | Dove si possono salvare i report esportati e a chi possono andare, comprese cartelle condivise e cartelle sincronizzate | Gli export contengono i valori diagnostici senza redazione; Lintra salva anche su cartelle condivise dopo conferma e non rileva la sincronizzazione di una cartella locale (D04, D08) | Destinazioni ammesse, locali, condivise o sincronizzate; destinatari |
| R-07 | Dove possono stare i backup degli archivi e chi li gestisce | I backup sono copie complete e non cifrate dell'archivio (U-OPS-06); l'operatore può spostarli fuori dal PC | Posizione ammessa dei backup e responsabile |
| R-08 | Per quanto tempo si conservano archivi, report e backup, e come si cancellano | Lintra non cancella nulla da sé e non promette cancellazione sicura (D05) | Regola di conservazione e cancellazione applicabile |
| R-09 | Se sono accettabili i residui tecnici: spool rimasto dopo un crash, crash dump di Windows (WER) con la memoria del processo, file recenti del dialogo, swap | Sono limiti dichiarati nell'inventario e nelle prove P7-03/P7-08 | Accettazione; oppure la misura richiesta (per esempio disattivare i crash dump) e la verifica che sia applicata |
| R-10 | Chi avvisare e cosa fare se si perde il PC, se la chiave è compromessa o se un export finisce nel posto sbagliato | Lintra non ha una procedura di incidente propria; per la chiave c'è [custodia](KEY_CUSTODY_RECOVERY.md) | Contatto e procedura aziendale |
| R-11 | Che nomi di file, submission ID e nomi degli archivi non contengano identità dei pazienti | Finiscono nei report, nei nomi delle cartelle e nei metadati; l'HMAC non li bonifica (inventario) | Regola di denominazione adottata |

## Esito

- **Tutte le voci chiuse**, cioè autorizzate per questo uso e con le
  condizioni verificate come attuate: per quell'insieme di dati, quella
  finalità e quelle postazioni G-REAL è soddisfatto. Vale finché non cambia
  una voce.
- **Anche una sola voce aperta** (diniego, risposta mancante, condizione non
  ancora attuata): niente dati reali per quell'uso. Lintra resta usabile con
  dati sintetici; sviluppo, test, GUI e gate tecnici non si fermano.

Lintra non controlla questa checklist e non chiede di compilarla: nessuna
schermata, opzione o blocco nell'app dipende da essa. La responsabilità resta
dell'operatore e dell'azienda.

## Superfici dei dati

Ogni superficie dell'[inventario](LOCAL_DATA_INVENTORY.md), tranne lo spool
di Slint ritirato, con le voci che la riguardano. L'oracolo di U-OPS-09
verifica che la tabella copra tutto l'inventario.

| Superficie | Con dati reali contiene | Voci |
|---|---|---|
| Input selezionati | I file forniti dall'organizzazione, letti dove sono | R-01, R-03, R-11 |
| Schema/reference | Cataloghi e schema, nessun dato personale | — |
| SQLite | Lo storico: snapshot, provenienza, chiavi primarie protette, fatti | R-04, R-05, R-08 |
| Rollback journal | Pagine dell'archivio durante una transazione | R-04 |
| SQLite temporanei | Lavorazione interna di SQLite | R-04, R-09 |
| Chiave comune | La chiave che dà accesso allo storico | R-05, R-10 |
| Spool CLI | Il JSONL completo dei diagnostici | R-04, R-09 |
| Spool desktop Tauri | Il JSONL completo dei diagnostici della run; resta dopo un crash | R-04, R-09 |
| Indici/cache risultati | Righe di diagnostica in memoria | R-09 |
| XLSX temporanei | Fogli in costruzione | R-04, R-09 |
| Report esportati | Diagnostici con i valori dei campi | R-06, R-08, R-11 |
| Report `.part` | Export in corso, nella destinazione | R-06 |
| Export receipt | Elenco dei file pubblicati | R-06 |
| Preflight budget | Contatori e scelta dell'operatore | — |
| Log tecnici | Eventi fissi, senza diagnostici | R-09 |
| Configurazione | Preferenze e budget, nessun dato personale previsto | R-04, R-11 |
| WebView/cache/browser storage | Profilo WebView; il percorso dell'ultimo file scelto nei file recenti del dialogo | R-09 |
| Backup/copie | Copie complete dell'archivio | R-07, R-08 |

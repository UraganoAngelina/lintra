# Storico locale: conservazione, copie e ripristino

Aggiornamento post-M9, 10 novembre 2026: [uso interno](INTERNAL_USE.md) e
[ratifica D01–D15](unified-post-m9/RATIFICATION_2026-11-10.md) definiscono
filesystem per-account, nessuna nuova cifratura/retention automatica, chiave
comune e BACKUP-B. Le prove operative U-OPS restano distinte dalle decisioni;
nessun wizard, backup live o readiness Tauri è dichiarato già implementato.

Questo documento descrive le capacità qualificate con dati sintetici. Non
autorizza l'uso con dati sanitari reali e non stabilisce una durata legale di
conservazione. Fonti: ADR-PERSIST-001, ADR-PERSIST-002, DET §166–174 e
[ratifica della chiave comune](verification/PERSIST-KEY-PROVISIONING-01-ratification.md).
CLI disponibile in [HISTORICAL_CLI.md](HISTORICAL_CLI.md); collocazione e accessi
del bundle in [PORTABLE_KEY_BUNDLE.md](PORTABLE_KEY_BUNDLE.md).

## Cosa viene conservato

SQLite conserva snapshot approvati, provenienza, generazioni e indice delle
occorrenze. Omettere un'identità in un nuovo snapshot non cancella le occorrenze
precedenti e non equivale a revoca. Gli snapshot già pubblicati restano leggibili.
Non esistono scadenza automatica, purge, compattazione con cancellazione logica,
rotazione o comando per riscrivere retroattivamente le sessioni. La continuità
dei namespace attraversa aggiornamenti e cambi di directory.

D05 approva **assenza di retention/purge automatici** e gestione manuale di
conservazione/copie, sotto l'operatore e le prescrizioni aziendali applicabili.
Non si introduce una durata o un obbligo generale inventato. Eliminare un file
o una riga SQLite non dimostra la cancellazione sicura da supporti o backup.
Procedura operativa: [gestione manuale](MANUAL_DATA_MANAGEMENT.md), con
archivi chiusi, continuità delle PK e distinzione fra copie e temporanei.

## Review dei dati protetti e visibili

| Contenuto | Protezione effettiva |
|---|---|
| PK e valori della proiezione usata per il confronto | HMAC con scope e canonizzazione ratificati |
| Fingerprint dell'invio persistito e attestazioni | Protezione keyed e verifica di provenienza |
| Key ID, policy, namespace, flusso, trace, versioni e hash | Metadati tecnici leggibili |
| ID invio, periodo, UTC, conteggi, presenza dei file | Metadati leggibili, da mantenere privi di dati paziente |
| Database, journal, copie, report | Nessuna cifratura automatica fornita da HMAC |

La minimizzazione impedisce di archiviare i record originali tramite il port
minimo. Non bonifica testo arbitrario inserito dall'operatore nei metadati o nei
nomi dei file. I report di validazione possono avere contesti selezionati dalla
policy del report: questa qualifica dello storage non certifica l'assenza di
dati sensibili in qualsiasi report possibile. Audit storico e diagnostica tecnica
sono distinti dai report normativi. Namespace isolati non sono un sistema di
autorizzazioni multiutente.

Le sentinelle sintetiche dei test verificano PK, payload, fingerprint originale
e materiale chiave (byte e rappresentazioni esadecimali) nei file prodotti e nell'audit/Debug; non costituiscono una
prova universale di anonimizzazione. HMAC produce pseudonimi, non dati anonimi.
Chi possiede la chiave comune può correlare input ipotizzati nello stesso scope.
Tutti i colleghi condividono il rischio di compromissione della chiave; ciascuno
mantiene il proprio SQLite indipendente. Nessuna sincronizzazione è presente.

## Backup verificato dall'app (BACKUP-B, U-OPS-06)

Nell'app desktop, con chiave e archivio verificati, «Crea un backup» chiede a
Rust `SQLitePersistenceAdapter::backup`: una copia transazionale (`VACUUM
INTO` sulla connessione dell'archivio, mai una copia del file aperto) in una
cartella nuova e privata di `<radice>/backups`, riaperta con la chiave e
confrontata con il contenuto logico dell'archivio letto subito dopo la copia
sotto lo stesso lock (SHA-256 su versione, schema e righe di ogni tabella; una
scrittura di un altro processo in mezzo fa fallire la verifica). Una copia
che non si riapre o non coincide viene rimossa. Il core non scrive mai sopra
una cartella esistente: la crea lui in modo atomico, e se un'altra richiesta
la prende prima risponde con un conflitto senza toccarla. Rifiuta una
destinazione dentro la cartella dell'archivio, che poi non si riaprirebbe. Il valore restituito (`VerifiedBackup`) è la prova che
`upgrade_storage_v1_to_v2` richiede: senza un backup del contenuto attuale
l'upgrade si ferma con `BackupRequired` prima di scrivere. Nessuna copia
automatica, rotazione o pulizia dei backup. La CLI non espone il backup: per
la CLI vale la procedura seguente.

## Copia manuale a database chiuso

Non è disponibile un servizio di copie automatiche o un backup live. La
seguente procedura è controllata e offline;
la sua qualifica sintetica non sostituisce la futura policy di backup operativo.
È una procedura per il proprietario/manutentore della distribuzione. La verifica
completa tramite API richiede il suo tooling controllato: il bundle attuale non
fornisce un wizard o una CLI di ripristino completo per l’utente finale. Questo
non aggiunge prerequisiti all’avvio ordinario di Lintra.

1. Arrestare tutte le istanze CLI/UI che possono aprire l'archivio e impedirne
   l'avvio per l'intera operazione. Non copiare un database mentre è in uso.
2. Verificare l'archivio originale con `history check` e la chiave originale,
   quindi chiudere anche questa istanza. Il normale recovery SQLite resta quello
   del backend. Se resta un journal o la chiusura non è verificabile, preservare
   l'insieme dei file e fermare la copia: non cancellare journal manualmente.
3. Preparare una destinazione privata su filesystem supportato, senza link,
   con ownership/permessi/ACL conformi. Su Linux root archivio 0700 e database 0600;
   su Windows NTFS locale e DACL privata user/System secondo il contratto backend.
   La directory del bundle o un nome come `Backup` non garantiscono protezione.
4. Copiare il solo `lintra.db` dopo chiusura pulita. Conservare un inventario
   privato con versione/formato, Key ID, SHA256 del database e generazioni/invii
   attesi. Non includere chiavi, righe o identificativi paziente nell'inventario.
   Un digest verifica il trasporto, non garantisce da solo autenticità o freschezza.
5. Conservare separatamente la copia di riferimento protetta dei 32 byte originali,
   associata al Key ID stabile. Nessuna chiave in Git, artifact pubblici, cache CI,
   log o prompt. Non rigenerarla, neppure al successivo aggiornamento.

## Ripristino dall'app (U-OPS-08)

Nell'app desktop, con la chiave caricata, «Ripristina un backup» chiede a Rust
`SQLitePersistenceAdapter::restore`. Il backup scelto nel dialogo viene aperto
in sola lettura con la chiave (un journal da recuperare lo fa rifiutare, senza
toccarlo), poi copiato come in BACKUP-B in una cartella nuova
di `<radice>/archives`. Della copia si verifica tutta la storia
(`verify_history`): tutti i namespace, tutte le revisioni consecutive da 1,
ciascuna con sorgente firmata, record, manifest e fatti, più la colonna delle
identità e l'indice `latest` usati dalle ricerche. L'operatore vede i
conteggi (namespace, revisioni, record, fatti) da confrontare con quelli
attesi; una copia che non si verifica viene rimossa. Nessun archivio esistente
viene scritto. Il ripristino non prova la freschezza: un backup vecchio ma
integro si ripristina, e l'operatore lo riconosce dai conteggi e dal nome con la
data. La procedura seguente resta per la CLI e per il manutentore.

## Ripristino controllato in una destinazione isolata

1. Preservare l'archivio attuale e la copia originale. Chiudere ogni utilizzatore;
   usare una nuova directory privata, senza sovrascrivere l'archivio attivo.
2. Verificare inventario, provenienza e digest della copia prima di installarla.
   Un backup autentico ma vecchio può essere coerente: il backend non possiede
   un registro esterno che ne dimostri automaticamente la freschezza.
3. Copiare `lintra.db` nella destinazione isolata e verificare nuovamente accessi,
   ownership, filesystem e digest del file effettivo. La copia può ereditare ACL
   diverse: non disabilitare i controlli se il backend la rifiuta.
4. Usare la chiave di riferimento originale e il medesimo Key ID. Eseguire
   `history check` sulla destinazione ripristinata. Non usare `history init`,
   una chiave nuova o un archivio alternativo come recupero implicito.
5. Verificare gli invii e le generazioni attesi con le API di lettura qualificate,
   incluse sessioni precedenti e namespace pertinenti; non basta un messaggio di
   apertura riuscita. La CLI `check` non è un inventario completo dello storico.
6. In caso di chiave errata, corruzione, versione incompatibile o risultato
   incompleto, fermarsi e conservare gli originali. Non migrare o riparare
   implicitamente. Scegliere esplicitamente una copia valida con provenienza nota.
7. Solo dopo verifica completa scegliere esplicitamente l'archivio ripristinato
   nella configurazione. Conservare la possibilità di tornare all'originale;
   evitare che due copie divergenti siano usate come se fossero sincronizzate.

La key-confirmation è obbligatoria anche senza namespace popolati. Un Key ID
uguale con byte differenti deve fallire. Una chiave comune compromessa interessa
tutte le copie: sostituire semplicemente `hmac.key` interromperebbe la continuità;
serve una futura procedura di migrazione/rotazione approvata.

## Evidenze e decisioni ancora aperte

T-PERSIST-11 qualifica crash/recovery e trasferimento di SQLite chiuso fra Linux
e Windows. T-PERSIST-12 aggiunge copia chiusa con due revisioni, rifiuto di chiave
errata e danno, invariabilità dell'originale e test delle sentinelle. Le fixture
creano una destinazione privata usa e getta tramite il backend e sostituiscono
solo il relativo database sintetico chiuso: non espongono un'API di restore.

D02/D03/D05/D06/D07 sono ratificate: uso interno autorizzato, filesystem locale
per-account senza nuova cifratura/password custom/retention automatica, chiave
comune invariata e BACKUP-B verificato. Restano da implementare/qualificare i
delta operativi U-OPS e le prove installer/account. L'autorizzazione aziendale
per specifici dati personali non viene presunta; G-REAL è circoscritto a quella
necessità. Slint, portabile e senza wizard, è stato ritirato dopo il cutover
Tauri (T-MIG-P9-03/04).

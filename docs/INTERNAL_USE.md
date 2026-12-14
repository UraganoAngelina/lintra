# Uso interno di Lintra

Decisioni D01–D07/D14 ratificate il 10 novembre 2026. Destinatari: autore e
colleghi autorizzati dall'autore e dall'azienda. L'obiettivo è software pronto
all'uso interno effettivo con LocalOnly, Full e CAD storico, dopo i gate tecnici
e il signoff di distribuzione. Dal cutover del 4 dicembre 2026 (T-MIG-P9-03)
la GUI di riferimento è l'app React/Tauri; Slint è stato rimosso (T-MIG-P9-04).
I gate sono tracciati nello stato unificato; la consegna ai colleghi richiede G-REL.

Test, CI, esempi e screenshot usano dati sintetici. Per specifici dati personali
forniti dall'organizzazione valgono le autorizzazioni aziendali effettive: questa
ratifica tecnica non le attesta. G-REAL riguarda soltanto tali autorizzazioni,
quando applicabili; non blocca sviluppo, test sintetici o package tecnico.
Cosa chiarire con l'azienda prima di usare dati reali: [checklist](REAL_DATA_CHECKLIST.md)
(U-OPS-09).
Non sono richiesti server, autenticazione remota o un programma enterprise.
Recepimento MIG: [ADR-MIG-003](adr/ADR-MIG-003.md) per confini/threat model
e [ADR-MIG-004](adr/ADR-MIG-004.md) per test sintetici e G-REAL circoscritto.
Le policy sono approvate; prove WebView/IPC/account restano nei gate tecnici.

## Account e cartelle

Ogni account OS ha dati indipendenti. Namespace ULSS e chiave comune non sono
login, né autorizzano la lettura degli archivi di altri account. Nessuna
sincronizzazione automatica o selezione implicita di database condivisi.

| Superficie | Percorso/modello da consegnare | Stato verificabile attuale |
|---|---|---|
| App Windows11 x86_64 | Program Files, NSIS offline/perMachine; installazione elevata, uso ordinario non-admin | Installer NSIS qualificato in G-MIG-8 (Windows 11 VM, due account); cutover `0.1.1-rc.3` in T-MIG-P9-03; nessuna distribuzione prima di G-REL |
| Dati Windows per account | `%LOCALAPPDATA%/Lintra`, con sottocartelle per archivi, report, spool, configurazione e cache runtime | L'app usa `%LOCALAPPDATA%\Lintra` per configurazione e profilo WebView (T-MIG-P8-04); archivi e report per account e U-OPS-03 non ancora collegati |
| Linux personale CachyOS | Root locale per account in `$XDG_DATA_HOME/Lintra`, oppure `$HOME/.local/share/Lintra` se XDG_DATA_HOME non impostata | Build personale qualificata su CachyOS (T-MIG-P8-05); nessuna release GUI Linux ufficiale |
| CLI/library correnti | Percorsi espliciti scelti dall'operatore, verificati dagli adapter pertinenti | Esistenti; nessuna nuova scoperta implicita dell'archivio |
| Slint (ritirato) | Release legacy `lintra-ui 0.1.1-rc.1`, solo per rollback; archivi fuori dal repository | Rimosso in T-MIG-P9-04; sorgente nei tag `ui-v0.1.1-rc.1`/`slint-legacy-final`, procedura nel [runbook](RUNBOOK_RELEASE.md) |
| Chiave comune | File esterno 32 byte, Key ID stabile, copia di riferimento custodita separatamente | Provider esistente; nessuna chiave operativa in installer pubblico/Git/CI/log |

La root selezionabile deve essere locale, per-account e verificata quanto a
ownership/ACL, senza overwrite accidentali. Dati mutabili non vanno in Program
Files o nella directory dell'eseguibile. Un path denominato «privato» non basta:
servono le verifiche OS effettive di U-OPS-03, ancora aperte. Le prove su due
account di T-MIG-P8-04 riguardano configurazione e profilo WebView dell'app.

## Protezioni e operazioni

Preservare ACL/ownership, temporanei privati, HMAC e custodia della chiave.
Nessuna nuova cifratura applicativa, password custom o retention automatica.
Protezione/password della cartella tramite strumenti OS è facoltativa; le
protezioni ordinarie dei file e dei temporanei restano obbligatorie. HMAC non
cifra database o report. Nessuna rotazione automatica della chiave comune.

Export locale sempre disponibile se scrivibile; destinazione shared/UNC/remota
riconosciuta con avviso e conferma, poi salvataggio. Overwrite e receipt restano
espliciti. La policy Rust riconosce la destinazione condivisa (U-OPS-04) e
l'app desktop mostra avviso e conferma prima di scrivere (T-MIG-P6-08).
Limite: l'export desktop su una cartella condivisa reale non è provato, solo
con dialoghi simulati e policy Rust (T-MIG-P9-01). Formati canonici invariati.

Conservazione e cancellazione sono manuali, sotto responsabilità operatore e
prescrizioni aziendali applicabili; niente TTL/purge o secure erase promesso.
BACKUP-B consistente e verificato è obbligatorio prima di upgrade storage
potenzialmente irreversibili; restore isolato e chiave originale recuperabile.
U-OPS-06/08 qualificano le operazioni effettive: la procedura di copia chiusa
già esistente non viene chiamata backup live o wizard completo.

Nessuna rete applicativa, cloud, CDN, telemetria o auto-updater. Aggiornamento
manuale/offline; uninstall conserva database, chiave, configurazione e report.
La distribuzione ai colleghi richiede G-MIG-9, G-CADUI3, G-SIOC1, G-OPS2 e G-DUR
verificati, installer Windows11 provato su due account e autorizzazione di
pubblicazione prevista. Questo documento non crea tag o release.

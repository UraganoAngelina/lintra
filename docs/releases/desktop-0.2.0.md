# Lintra desktop 0.2.0: release interna per i colleghi autorizzati

Versione dell'app desktop per la distribuzione interna (U-REL-01, decisione
dell'autore del 15 dicembre 2026). Core e CLI restano `0.1.1-rc.3`: i report
e i golden non cambiano byte.

**Non è** una 1.0 pubblica e **non è** un profilo FROZEN: nessuna
certificazione normativa o clinica (D14). Si distribuisce solo dopo G-REL,
cioè dopo la prova dell'installer su Windows 11 pulito con due account
(U-REL-02) e la firma dell'autore. Nessun tag e nessuna pubblicazione su
GitHub: l'installer arriva ai colleghi direttamente dall'autore.

## Per chi e dove

- Colleghi autorizzati dall'autore, su Windows 11 x86_64.
- Installer NSIS offline per macchina, con WebView2 incluso: l'installazione
  chiede un amministratore, l'uso no. Ogni account ha i propri dati in
  `%LOCALAPPDATA%\Lintra`.
- Aggiornamento manuale con un installer più recente; disinstallare non
  cancella i dati. Nessun aggiornamento automatico, telemetria o server.
- Linux: solo la build personale dell'autore su CachyOS, nessun pacchetto.

## Cosa fa

L'elenco con i limiti di ogni funzione è nell'app, in Informazioni →
«Funzioni e limiti». Si genera da `src-tauri/src/disclosure.rs`, quindi è
sempre quello della build installata:

- validazione di un singolo tracciato (LocalOnly) e di un invio con più
  tracciati (Full);
- esportazione dei report in JSONL, CSV o XLSX, con il consenso per le
  cartelle di rete;
- storico CAD: archivio e chiave, origini, anteprima, revisione, approvazione,
  consultazione, diff e ricerca;
- run mensile SIOC con i soli tracciati 1–3 e controllo delle chiavi primarie
  fra invii diversi;
- backup verificato di un archivio e ripristino in un archivio nuovo.

## Limiti da sapere prima di usarla

- Provata solo con dati sintetici. Con dati reali di lavoro si può usare solo
  dopo aver chiuso la [checklist per i dati reali](../REAL_DATA_CHECKLIST.md)
  con l'azienda (G-REAL): l'app non la controlla.
- Il profilo CAD83 è un candidato di runtime e arriva da un bundle esterno.
- SIOC: 4.1 e 4.2 li invia Azienda Zero e restano fuori dal flusso.
- Windows 11: backup e ripristino sono provati solo dalla CI su Windows
  Server; il dialogo in cui si scrive la chiave di un record non è stato
  provato a mano. La Full è stata provata in una macchina virtuale Windows 11
  con una versione precedente.

Stato delle verifiche: `docs/verification/unified-post-m9/U-REL-01.md`.

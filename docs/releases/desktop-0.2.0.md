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
- La prima installazione non richiede backup: non ci sono dati. **Prima di
  ogni aggiornamento successivo** si fa un backup verificato di ogni archivio
  in uso, da Storico → «Chiave e archivio» → «Crea un backup» (decisione
  dell'autore del 15 dicembre 2026).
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
- Il profilo CAD83 è un candidato di runtime. È incorporato; un bundle esterno
  con lo stesso flusso e la stessa versione ha la precedenza.
- SIOC: 4.1 e 4.2 li invia Azienda Zero e restano fuori dal flusso.
- Windows 11 (U-REL-02): questo installer è stato provato in una macchina
  virtuale Windows 11 offline, con due account standard.
  - Provati: installazione, Full, chiave, archivio, run CAD approvata,
    ricerca di un record, backup, ripristino, aggiornamento, disinstallazione
    e reinstallazione, con i dati conservati byte per byte.
  - Prova automatizzata con dati sintetici, non su un PC fisico.
  - Informazioni → «Funzioni e limiti» è scritto nell'eseguibile e lo dice
    in modo più prudente («solo dalla CI», «non provato a mano»).
  - Non esercitati su Windows 11: LocalOnly, SIOC, export CSV e XLSX, diff,
    origini, cartelle di rete.

Stato delle verifiche: `docs/verification/unified-post-m9/U-REL-01.md` e
`U-REL-02.md`.

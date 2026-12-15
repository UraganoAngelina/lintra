# M-FLUSSI: dossier della milestone e tracciabilità

Requisiti: [REQUISITI.md](REQUISITI.md), il testo originale con le decisioni
dell'autore da D-01 a D-14. Il piano è quello dell'autore in
`/home/alberto/Desktop/LINTRA/PIANO_FINALE` (fuori dal repository), con tre
blocchi:
- M-FLUSSI-02, che assorbe l'ex 03;
- M-FLUSSI-04;
- M-FLUSSI-05, che assorbe l'ex 06.

L'inventario F0 è [INVENTORY.md](INVENTORY.md), M-FLUSSI-01, review Codex
APPROVED su `d9dc355`.

Stato della milestone: **in corso**. Blocco attivo: M-FLUSSI-02, branch
`work/M-FLUSSI-02` da `work/M-FLUSSI` (`d9dc355`), in attesa dell'integrazione
di M-FLUSSI-01.

## Scelte tecniche dello sviluppatore (reversibili, dentro le decisioni)

| # | Scelta | Motivo |
| --- | --- | --- |
| S-01 | **Cartella esterna predefinita.** Se nessuno dei livelli 1–3 di DET A.1 (opzioni, variabili, accanto all'eseguibile) è configurato, la cartella esterna è quella dei dati dell'account: `%LOCALAPPDATA%\Lintra\schemas` e `reference-data`; su Linux la cartella dati XDG. Se è configurata, vince quella configurata, come oggi. | D-14 vuole gli import nella cartella esterna configurata e scrivibile. Un'installazione per macchina non ne ha una scrivibile (Program Files). È la cartella dei dati per account già usata dal prodotto. |
| S-02 | **Chiave dello storico.** Rust ricorda per account il Key ID e il percorso del file della chiave scelto una volta, nella configurazione dell'account. Lo ricarica all'avvio con le stesse verifiche di oggi (`FilePersistenceKeyProvider::load`, ACL). Se qualcosa fallisce, l'errore è esplicito e l'app chiede di scegliere di nuovo. Il renderer non riceve mai il percorso. | D-09: niente chiave prima di ogni validazione, sicurezza della chiave invariata. Si salva il percorso, non la chiave. |
| S-03 | **Import di un archivio** (D-10). Usa il formato del backup verificato già esistente (BACKUP-B, U-OPS-06) e la verifica integrale del ripristino isolato (U-OPS-08). Destinazione: `storico/storico-<flusso>`. | Riuso: nessun formato o verifica nuovi. |
| S-04 | **Dati di riferimento CAD incorporati** (`icd9-membership.json`, 1,2 KB; `prestations-membership.json`, 0,5 KB), con gli SHA dichiarati dal profilo. | Sono ricavati dal tracciato regionale e già distribuiti con il bundle della 0.2.0. |

## Tracciabilità (una riga per criterio originale)

Esiti: PASS, FAIL, NON VERIFICATO, ASSUNTO, N.A., oppure «da fare» finché il
blocco non lo prova. Ogni PASS cita il comando, l'exit code e l'evidenza con
il suo SHA-256 sul commit indicato.

| ID | Blocco | Prova prevista | Esito | Commit |
| --- | --- | --- | --- | --- |
| F0.1–F0.6 | 01 | Inventario | APPROVED (review) | `d9dc355` |
| R1.1 | 02 | Test sul catalogo Rust esposto alla GUI, senza bundle esterno: esattamente CAD e SIOC; SYNTHETIC solo nei test. Cattura della GUI | da fare | |
| R1.2 | 02 | Grep di `"SIOC"`/`"CAD"` nel frontend (fuori dai test). ZZTEST copiato nella cartella esterna compare dopo l'ingresso in Analisi o «Aggiorna elenco», si valida, poi si rimuove e scompare, senza ricompilare né riavviare (D-11) | da fare | |
| R1.3 | 02 | Senza cartella esterna valgono gli incorporati. Uno schema esterno con la stessa versione e un campo cambiato produce un esito diverso (D-12) | da fare | |
| R1.4 | 02 | LocalOnly dalla GUI per ognuno degli 8 tracciati; Risultati mostra l'esito; una cattura per flusso | da fare | |
| R1.5 | 02 | Full dalla GUI per CAD e SIOC; ordine dei tracciati nel log uguale a quello dello schema, letto per fase (PASS1/PASS2, INVENTORY L6) | da fare | |
| R1.6 | 02 | Full con un tracciato mancante: errore che lo nomina | da fare | |
| R1.7 | 05 | Parità JSONL GUI↔CLI per gli scenari di R1.4/R1.5, con i campi esclusi elencati | da fare | |
| R1.8 | 02 | Fixture per flusso e tracciato: valida e una per classe d'errore, con gli expected scritti a mano prima di eseguire (D4) | da fare | |
| R1.9 | 02 | Full con un errore in un solo tracciato | da fare | |
| R1.10 | 02 | File vuoto, CRLF/LF, un flusso validato come l'altro, lettere accentate: nessun panic o blocco | da fare | |
| R1.11 | 02, 04 | Controlli nuovi confrontati con `lintra_ui_references`; elenco delle LACUNE MOCKUP | da fare | |
| R2.1 | 05 | ASSUNTO, `843e7f7` (D-02) | ASSUNTO | `843e7f7` |
| R2.2 | 05 | P804-01…15 e P807-01…04 sul commit finale; quelli in VM o CI come da F0.4 | da fare | |
| R2.3 | 05 | `calamine` fissato; build release `--locked` Linux, e Windows MSVC in CI | da fare | |
| R2.4 | 05 | DLL dell'eseguibile Windows | da fare | |
| R2.5 | 05 | `strings` sul `.exe` | da fare | |
| R2.6 | 05 | Contenuto dell'installer contro il manifest atteso, con CAD e SIOC incorporati | da fare | |
| R2.7 | 05 | Diff da `843e7f7`: RIVERIFICA MANUALE WIN 11 CONSIGLIATA, se tocca packaging, dialoghi o percorsi | da fare | |
| R3.1–R3.10 | 05 | Export (D-04) | da fare | |
| R3.11 | 05 | Nota sul limite di righe XLSX `[P2]` | da fare | |
| R4.1–R4.8 | 04 | Import xlsx strutturale da GUI e CLI (D-05, D-13, D-14) | da fare | |
| R5.1 | 02, 04, 05 | Nessuno schema SIAR, SDO/HOSPICE o COT creato o dichiarato disponibile | da fare | |
| R5.2 | 02, 04 | Coperto da R1.2 e R4.5 | da fare | |
| T1–T5 | 05 (T5 anche 02 e 04) | Gate di qualità, nessun panic, CI Windows, conteggio dei test, guida utente | da fare | |
| D-07/D-08 | 02 | CAD e SIOC dal motore storico: primo uso, bootstrap (CAD: primo snapshot e C1; SIOC: gennaio vuoto), approvazione, periodo successivo con i controlli storici; bootstrap rifiutato se c'è uno storico | da fare | |
| D-09 | 02 | Archivio predefinito per flusso risolto in Analisi e Storico; «Seleziona archivio storico»; archivio attivo visibile; archivio mancante o non valido = errore esplicito | da fare | |
| D-10 | 02 | «Importa archivio storico»: verifica, conferma di sostituzione, nessun bootstrap, nessun riavvio | da fare | |

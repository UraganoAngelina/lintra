# Candidato storico CAD: estensione additiva IPC v1

U-CAD-02, 7 dicembre 2026 (gate G-CADUI1). Estensione additiva del
[wire ratificato](CONTRACT.md), nel perimetro deciso da U-CAD-01
([dossier](../../verification/unified-post-m9/U-CAD-01.md), D-2/D-3/D-4).
Nessun campo o valore esistente cambia: `schemaVersion` resta 1, le operazioni
precedenti hanno payload e risposte identici.

## Principio

La preview del core (`HistoricalValidationPreview`) e il `HistoricalReview`
che ha prodotto restano sul thread worker che possiede repository e preview.
Lo slot del backend tiene soltanto:
- un riferimento opaco al candidato;
- i campi della review mostrati all'utente;
- il canale della decisione, usabile una sola volta.

Il renderer risponde con il riferimento e la conferma che ha mostrato, mai con
una review: non può forgiare, modificare o sostituire il candidato. Il worker
approva la review che ha conservato (`approve_reviewed`), quindi nessun valore
arrivato dal JS raggiunge il core come review. Il core stesso non permette di
deserializzare un `HistoricalReview` (`historical_validation.rs`, doctest
`compile_fail`).

Un candidato viene pubblicato solo per un esito `Preview` del core, nello stato
che il core riporta: approvabile o no lo decide il core, non lo slot né il JS
(U-CAD-01 D-5).

## Riferimento

```json
{"schemaVersion":1,"instance_id":"<32 hex minuscoli>","candidate_id":"<32 hex minuscoli>"}
```

`instance_id` è il nonce dell'istanza applicativa (lo stesso di RunRef),
`candidate_id` un nonce di 128 bit nuovo per ogni candidato. La sintassi valida
non concede nulla: il riferimento deve coincidere con quello del candidato
corrente. Un candidato per istanza: quello che attende la decisione di un
worker vivo non viene sostituito (`IPC_BUSY` verso il producer). Il worker
tiene un handle per tutto il tempo in cui possiede la preview. Se il worker
termina (cancel, chiusura, errore), il candidato viene ritirato: il suo
riferimento diventa stale e lo slot accetta il candidato successivo. Il
ritiro riguarda solo il candidato di quel worker.

## Operazioni

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_candidate_state` | `{schemaVersion, candidate: riferimento \| null}` | stato del candidato |
| `history_candidate_decide` | `{schemaVersion, candidate, confirmation, decision: approve\|abandon}` | stato del candidato dopo la decisione |

`candidate: null` risincronizza dopo un reload o una risposta persa.
`confirmation` è testo ASCII stampabile (spazio compreso), da 1 a 256 byte: il
limite rifiuta solo input fuori misura. Il controllo vero è l'uguaglianza con
la conferma del candidato.

Stato del candidato, con forma fissa:

```json
{"schemaVersion":1,"candidate":null,"state":null,"review":null}
{"schemaVersion":1,"candidate":{…},"state":"awaiting_decision","review":{"schemaVersion":1,"base_generation":"3","candidate_revision":"4","confirmation":"APPROVE 4 <fingerprint hex>"}}
```

| state | Significato | Decisione |
| --- | --- | --- |
| `awaiting_decision` | candidato nuovo (core `Validated`) | ammessa una volta |
| `already_committed` | replay di un invio già approvato (core `ApprovedImmutable`): la revisione è quella esistente | nessuna (`IPC_INVALID_STATE`) |
| `approve_requested` | approvazione consegnata al worker | nessuna (`IPC_STALE_CONTEXT`) |
| `abandon_requested` | abbandono consegnato al worker | nessuna (`IPC_STALE_CONTEXT`) |

`base_generation` e `candidate_revision` sono u64 in testo decimale canonico;
`base_generation` è `null` per il primo snapshot del namespace. `confirmation`
è la stringa del core (`HistoricalReview::confirmation`), da mostrare così com'è.
Il client rifiuta una conferma che non nomina la `candidate_revision` mostrata
accanto a essa.

`approve_requested` vuol dire che il worker ha ricevuto la decisione, non che
lo storico sia stato scritto. Gli esiti dell'approvazione (commit, conflitto
CAS, esito incerto e riconciliazione) sono il contratto di U-CAD-06.

## Errori

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, tipo sbagliato, nonce non esadecimale minuscolo, `decision` fuori enum, conferma vuota, troppo lunga o non ASCII | `IPC_INVALID_MESSAGE` |
| `schemaVersion` del payload o del riferimento ≠ 1 | `IPC_UNSUPPORTED_VERSION` |
| Nessun candidato, riferimento di un'altra istanza, di un candidato precedente o inventato | `IPC_STALE_CONTEXT` |
| Conferma diversa da quella del candidato | `IPC_STALE_CONTEXT`, nessuna decisione inviata |
| Seconda decisione | `IPC_STALE_CONTEXT` |
| Worker non più in attesa (cancel, chiusura): la preview non esiste più. Il candidato viene ritirato dallo slot, che torna `candidate: null` e accetta il candidato successivo | `IPC_STALE_CONTEXT` |
| Decisione su `already_committed` | `IPC_INVALID_STATE` |
| Prima di `app_info`, o prima che esista la configurazione (lo stesso gating delle altre operazioni del backend, come `catalog_page`) | `IPC_INVALID_STATE` |

## Cosa non attraversa l'IPC

Record, valori di correlazione delle origini C1, percorsi, chiave, report,
contenuto dello snapshot, `history_commitment`, esito o audit della run. I
byte del fingerprint compaiono solo dentro la conferma, come nella CLI.
Origini, esito e gating della preview sono di U-CAD-04/05.

## Stato dell'implementazione

- Implementato (U-CAD-02): `apps/lintra-desktop/src-tauri/src/history.rs`,
  registrazione nel dispatcher, client e decoder stretti in
  `apps/lintra-desktop/src/ipc.ts`.
- Non ancora presente: il producer, cioè il worker che esegue
  `validate_snapshot` e pubblica il candidato. Arriva con U-CAD-05 dopo il
  preflight di archivio e chiave (U-CAD-03) e le origini (U-CAD-04). Fino ad
  allora lo slot resta vuoto in produzione: `history_candidate_state` risponde
  `candidate: null` e ogni riferimento è `IPC_STALE_CONTEXT`.

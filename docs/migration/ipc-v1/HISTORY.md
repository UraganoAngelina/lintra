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

## Preflight di archivio, chiave e namespace (U-CAD-03)

Prima di una run storica il backend verifica, con le funzioni del core:
- la chiave (`FilePersistenceKeyProvider::load`: file di 32 byte, sorgente
  sicura);
- l'archivio (`SQLitePersistenceAdapter::open`: header, integrità e audit
  HMAC dell'archivio confrontato con la chiave);
- il namespace (`HistoricalValidationService::preflight_snapshot`).

L'ultima è un'API del core in sola lettura: esegue gli stessi controlli che
`validate_snapshot` fa prima di leggere un input, con lo stesso codice
(risoluzione storica, policy del profilo, binding di namespace e periodo,
audit dell'archivio, generazione corrente). Non legge input, non apre
sessioni e non scrive.

File della chiave e cartella dell'archivio si scelgono in dialoghi nativi
aperti da Rust. Il renderer invia solo il Key ID (non segreto, D06), i
riferimenti opachi, l'ID dell'invio e i valori del namespace, e non riceve
mai un percorso. Un archivio non viene mai creato qui: un archivio nuovo
appartiene al provisioning della root per account (U-OPS-03) o a
`lintra history init`.

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_archive_state` | `{schemaVersion}` | stato |
| `history_key_choose` | `{schemaVersion, key_id}` | stato; apre il dialogo del file |
| `history_archive_choose` | `{schemaVersion}` | stato; apre il dialogo della cartella |
| `history_namespace_parameters` | `{schemaVersion, schema_ref}` | parametri del profilo storico |
| `history_namespace_check` | `{schemaVersion, schema_ref, archive_ref, submission_id, values}` | esito del preflight |

Stato, a forma fissa:

```json
{"schemaVersion":1,"key":{"schemaVersion":1,"key_id":"…"},"archive":{"schemaVersion":1,"archive_ref":"<32 hex>","storage_format":"3"},"rejection":null}
```

- Un archivio esiste solo insieme alla chiave che lo ha verificato. Una nuova
  scelta della chiave lo lascia cadere; una chiave rifiutata lascia `key` e
  `archive` a `null`.
- Un dialogo annullato non cambia nulla.
- `archive_ref` è un nonce di 128 bit, nuovo a ogni verifica.
- `rejection` è valorizzato solo nella risposta alla scelta rifiutata:
  - chiave: `key_id_invalid`, `key_source_invalid`, `key_unavailable`,
    `key_unsafe`, `key_changed`, `key_length`, `key_is_input` (il file è un
    input del piano, della run corrente o dell'ultimo report, quindi i suoi
    byte possono già essere in diagnostici o report: rifiutato prima di
    leggerlo);
  - archivio: `key_inside_archive` (il file della chiave sta dentro la
    cartella, regola della CLI), `archive_missing`, `archive_unrecognized`,
    `archive_corrupt`, `archive_unsafe` (cartella non privata o percorso non
    sicuro), `archive_filesystem`, `archive_version`,
    `archive_upgrade_required`, `archive_busy`, `archive_unavailable`,
    `key_mismatch` (stesso Key ID, byte diversi), `protection_incompatible`.

  Ogni motivo è un errore del core, uno a uno, tranne `key_is_input`.

Il file della chiave non è mai un input ordinario. Un file caricato come
chiave resta escluso per tutta la vita dell'istanza, anche dopo una scelta di
chiave rifiutata o la scelta di un'altra chiave: `plan_input_choose` lo
rifiuta con `IPC_INVALID_STATE` prima di leggerlo, e `validation_start`
rifiuta un piano che ha un input diventato nel frattempo un suo alias.

Un file caricato come chiave non è nemmeno una destinazione dell'export, né
come report né come file di riepilogo (`.summary.json`), anche quando l'export
era stato preparato prima di caricare la chiave: `export_prepare` risponde
`rejected` con `destination_not_allowed`, prima di ogni conferma, ed
`export_execute` termina `failed` senza pubblicare nulla. Vale anche per le
chiavi caricate in precedenza. Mentre un export sta scrivendo,
`history_key_choose` risponde `IPC_BUSY` senza aprire il dialogo: il worker ha
già fissato i file da proteggere e non conoscerebbe una chiave caricata dopo.
Quando l'export termina o viene annullato, la scelta torna disponibile.

Gli alias si riconoscono con la regola che l'export usa per gli input
(`ProtectedInput::names`): stesso percorso canonico oppure stessa identità del
file, cioè dispositivo e inode su Unix, numero di serie del volume e indice
del file su Windows. Sono quindi coperti anche gli hard link, compresi quelli
creati dopo il caricamento della chiave.

Il namespace parte dallo schema del catalogo (`schema_ref` di `catalog_page`),
risolto come snapshot storico. Il compilatore ordinario di un piano Full
rifiuta le capability di persistenza, quindi uno schema CAD non diventa mai un
piano. `history_namespace_parameters` restituisce
`{schemaVersion, schema_ref, parameters: [{schemaVersion, parameter_id,
value_kind: text|integer}], rejection: null}`, nella stessa forma dei
descrittori del piano, oppure `parameters: null` con
`rejection: "not_historical"`. Domini e intervalli restano nel core.

`values` è `[{schemaVersion, parameter_id, value: {schemaVersion, kind:
text|integer, text}}]`: al massimo 32 voci, ogni ID una volta. Il valore ha lo
stesso DTO di `plan_parameter_set`. `submission_id` e gli ID vanno da 1 a 128
byte, senza caratteri di controllo; le altre regole sono del core. Esito:

```json
{"schemaVersion":1,"preflight":{"schemaVersion":1,"archive_ref":"…","base_generation":null,"year":2026,"quarter":1},"rejection":null}
{"schemaVersion":1,"preflight":null,"rejection":"invalid_binding"}
```

- `base_generation` è la generazione corrente del namespace in quell'archivio
  (testo u64, `null` se mai scritto). La run la osserva di nuovo e la riporta
  nella review: può cambiare fra preflight e run.
- Motivi del rifiuto:
  - `invalid_request`: ID dell'invio rifiutato dal core;
  - `not_historical`;
  - `invalid_binding`: valore assente, in più, fuori dominio o oltre i64;
  - `key_mismatch`, `protection_incompatible`;
  - i motivi di archivio elencati sopra.

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, tipo sbagliato, testo vuoto, troppo lungo o con controlli, ID ripetuto, più di 32 valori, intero non decimale | `IPC_INVALID_MESSAGE` |
| `schemaVersion` ≠ 1, anche in un valore | `IPC_UNSUPPORTED_VERSION` |
| `history_archive_choose` senza chiave caricata | `IPC_INVALID_STATE` |
| `history_key_choose` mentre un export sta scrivendo | `IPC_BUSY` |
| `schema_ref` o `archive_ref` diversi da quelli correnti | `IPC_STALE_CONTEXT` |
| Prima di `app_info` o della configurazione | `IPC_INVALID_STATE` |
| Dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Origini C1, omissioni e consenso PROCEED (U-CAD-04)

Decisioni dell'autore, 7 dicembre 2026:
- l'elenco degli eventi da attestare è un sottoprodotto della stessa run;
- l'operatore riconosce l'evento in un dialogo nativo aperto da Rust.

**Core.** `validate_snapshot_with_missing_origins` è `validate_snapshot` che
riempie anche l'elenco delle entità rimaste Unknown per mancanza di origine
(`MissingHistoricalOrigin`). Un'entità vi compare se è citata da record
sorgente della run e non ha né un'iniziale viva nell'inventario qualificato,
né un'origine nell'archivio, né un'attestazione passata alla run.

L'elenco non aggiunge valutazioni e non cambia esiti: `validate_snapshot`
delega a questa funzione con un elenco scartato. I valori di correlazione
restano nel tipo del core. `attest` costruisce l'attestazione C1 dai valori
del record stesso, con i controlli di `from_document`: documento non vuoto il
cui SHA-256 è quello dichiarato, riferimento e responsabile non vuoti, periodo
valido. Un'attestazione non può quindi nominare un evento diverso da quello
elencato. La run controlla ancora che l'origine non sia successiva al proprio
periodo (`InvalidRequest`).

**Ciclo di vita.** La run (U-CAD-05) pubblica nel backend:
- l'elenco degli eventi senza origine;
- le tracce che ha trovato assenti, calcolate da Rust sugli input.

Tutto è legato all'archivio verificato (`archive_ref`) e allo scope della run,
cioè namespace e periodo. La run successiva dello stesso scope riprende le
attestazioni e il consenso. Un altro archivio, una nuova chiave o un altro
scope li scartano. Lo stesso scope conserva le attestazioni; il consenso
resta solo se le tracce assenti sono esattamente le stesse. Fino a U-CAD-05
nessuna run pubblica in produzione: le pagine sono vuote (`period: null`,
`omission: null`).

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_origins_page` | `archive_ref`, `offset` (testo u64) | pagina di eventi |
| `history_origin_attest` | `archive_ref`, `origin_ref`, `year`, `quarter`, `reference`, `responsible`, `evidence_sha256` | esito |
| `history_origin_withdraw` | `archive_ref`, `origin_ref` | esito |
| `history_omissions_state` | `archive_ref` | omissioni |
| `history_omissions_consent` | `archive_ref`, `omission_ref`, `confirmation` | omissioni |

Pagina, al massimo 64 eventi:

```json
{"schemaVersion":1,"archive_ref":"…","period":{"schemaVersion":1,"year":2026,"quarter":1},
 "offset":"0","entries":[{"schemaVersion":1,"origin_ref":"…","join_id":"initial","trace_id":"O",
 "lines":["1"],"line_count":"1","attestation":null}],"next_offset":"1","has_more":false}
```

Un evento è citato da:
- un `origin_ref` opaco (32 hex, nonce nuovo a ogni pubblicazione, anche per
  un evento attestato che la pubblicazione conserva);
- gli ID di collegamento e tracciato dello schema;
- le prime 8 righe dell'input che lo citano, più il totale.

Le righe sono già ammesse nell'IPC delle diagnostiche. `attestation` è `null`
oppure `{schemaVersion, year, quarter, reference, responsible,
evidence_sha256}`.

**Attestazione.** Il renderer invia il riferimento e i dati dichiarati:
- periodo d'origine (anno 1–9999, trimestre 1–4);
- riferimento e responsabile (1–256 byte, non vuoti, senza controlli);
- SHA-256 atteso del documento (64 hex minuscoli).

Rust poi, in quest'ordine:
1. rifiuta un'origine successiva al periodo della run (`period_after_run`),
   prima di ogni dialogo;
2. apre il dialogo nativo del documento (annullato: `cancelled`);
3. rifiuta un file caricato come chiave in questa istanza
   (`document_is_key`), prima di leggerlo;
4. legge il documento:
   - `document_unavailable` se non è un file regolare, controllato prima di
     aprirlo (una FIFO o un device non bloccano il thread della GUI) e di
     nuovo sul file aperto, oppure se non è leggibile;
   - `document_empty` se è vuoto;
   - `document_too_large` oltre 64 MiB;
5. costruisce l'attestazione con il core; un hash diverso da quello
   dichiarato dà `evidence_mismatch`;
6. apre la conferma nativa, con Annulla come scelta predefinita. È l'unico
   punto in cui compaiono i valori di correlazione: nomi e valori dei campi
   dell'evento, collegamento, tracciato, righe, periodo, riferimento,
   responsabile, SHA-256. I valori sono resi come nelle diagnostiche: i
   caratteri di controllo (NUL compreso) e le barre rovesciate sono
   escapati, e i byte esatti compaiono in esadecimale quando il testo è
   escapato o non decodificabile, così l'API nativa non tronca né nasconde
   nulla. L'attestazione usa comunque i byte originali. Annullata:
   `cancelled`.

L'orario dell'attestazione è quello di Rust. L'esito è:

```json
{"schemaVersion":1,"origin_ref":"…","outcome":"attested","rejection":null}
{"schemaVersion":1,"origin_ref":"…","outcome":"rejected","rejection":"evidence_mismatch"}
```

`outcome` è `attested`, `cancelled`, `rejected` o, per il ritiro,
`withdrawn`. Il ritiro rimette l'evento fra quelli da attestare.

**Omissioni e PROCEED.** `history_omissions_state` restituisce
`{schemaVersion, archive_ref, omission, rejection: null}`. `omission` è
`null` se non manca alcuna traccia, altrimenti `{schemaVersion, omission_ref,
traces, consent}`: le tracce assenti come le ha calcolate Rust. Anche
`omission_ref` è nuovo a ogni pubblicazione, quando il consenso è
conservato.

Il consenso richiede la conferma letterale `PROCEED` (maiuscole, senza
spazi); ogni altro testo dà `rejection: "confirmation_mismatch"` e non
registra nulla. Rust costruisce `MissingTraceProceedConsent` con le tracce
che ha calcolato, mai con un elenco del JS, quindi le omissioni sono esatte.
Il consenso non rende la run Complete: il core la tiene Partial, e le regole
Unknown o saltate non diventano mai approvabili.

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, anno o trimestre fuori dominio, testo vuoto o con controlli, hash non esadecimale minuscolo | `IPC_INVALID_MESSAGE` |
| `archive_ref` diverso dall'archivio verificato; `origin_ref` o `omission_ref` mai pubblicati o di una pubblicazione precedente | `IPC_STALE_CONTEXT` |
| Attestare un evento già attestato; ritirare un'attestazione inesistente | `IPC_INVALID_STATE` |
| Dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Run storica, preview e gating (U-CAD-05)

Decisioni dell'autore, 9 dicembre 2026:
1. nessuna approvazione prima di U-CAD-06: la GUI offre solo l'abbandono, e
   il worker non scrive mai nell'archivio;
2. gli input della run hanno un percorso storico separato: piano e
   `configuration_select` restano invariati (uno schema CAD non diventa mai
   un piano, U-CAD-03);
3. la politica dei dati di riferimento si sceglie a ogni run, senza default;
4. la GUI ha una sezione «Storico» completa.

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_run_traces` | `schema_ref` | tracce del profilo e input scelti |
| `history_input_choose` | `schema_ref`, `trace_id` | esito del dialogo nativo |
| `history_run_start` | `schema_ref`, `archive_ref`, `submission_id`, `values`, `reference_policy` | run avviata o motivo |
| `history_run_state` | nessun campo oltre `schemaVersion` | stato della run |

**Tracce e input.** `history_run_traces` restituisce le tracce del profilo
storico nell'ordine del profilo, ciascuna con l'anteprima dell'input scelto
(gli stessi contatori di `plan_input_choose`) oppure `null`; uno schema
senza profilo dà `traces: null, rejection: "not_historical"`.
`history_input_choose` apre il dialogo nativo dei file; un file caricato
come chiave è `IPC_INVALID_STATE`, Annulla dà `disposition: "cancelled"` e
lascia la scelta precedente.

```json
{"schemaVersion":1,"schema_ref":"i_schema_0","traces":[{"schemaVersion":1,"trace_id":"A","input":{"schemaVersion":1,"file_size":"8","sampled_bytes":"8","lf":"1","crlf":"0","lone_cr":"0","reached_eof":true}},{"schemaVersion":1,"trace_id":"B1","input":null}],"rejection":null}
```

**Avvio.** `values` ha la forma di `history_namespace_check` (al massimo 32,
ID unici). `reference_policy` è `strict` o
`continue_with_available_evidence` (`DatasetPreparationPolicy`). Rust, in
quest'ordine:
1. rifiuta l'avvio con una run storica attiva (`IPC_BUSY`);
2. divide le tracce del profilo in presenti (input scelto) e assenti;
   nessun input è `IPC_INVALID_STATE`;
3. ricontrolla che nessun input sia la chiave e che ogni input sia ancora
   leggibile;
4. lega i valori come `history_namespace_check` (stessi motivi di rifiuto);
5. se mancano tracce senza il consenso PROCEED per esattamente quelle
   tracce, pubblica le omissioni (U-CAD-04) e risponde `rejection:
   "consent_required"` senza avviare nulla;
6. legge il budget soft D09 (`resource-budget.json`) come all'avvio
   ordinario: un file non valido è `IPC_INVALID_STATE` e non avvia nulla;
7. avvia il worker nello slot di validazione unico dell'istanza (`Jobs`):
   gate D09, progresso, annullamento, ack e report come la validazione
   ordinaria.

```json
{"schemaVersion":1,"run":{"schemaVersion":1,"instance_id":"…","run_id":"2"},"rejection":null}
{"schemaVersion":1,"run":null,"rejection":"consent_required"}
```

Con un budget configurato il worker conta prima gli stessi input e
reference della richiesta, con lo schema risolto sul percorso storico
(`historical_resource_preflight` nel core); oltre soglia attende la scelta
esplicita (`validation_budget`, `validation_budget_decide`) legata alla run;
la sezione «Storico» la chiede con lo stesso dialogo dell'analisi ordinaria.
Un rifiuto chiude il job `not_started`. Subito prima della lettura,
`verify_unchanged` ricontrolla file, richiesta e hash dello schema sullo
stesso percorso: un file cambiato chiude il job come errore tecnico.

Il worker esegue `validate_snapshot_with_missing_origins` sull'archivio
verificato dal preflight, con attestazioni e consenso dello stesso scope.
Alla fine pubblica gli eventi senza origine e le tracce assenti per la run
successiva. Una `Preview` del core va nello slot del candidato
(`history_candidate_state`) e attende l'operatore. Abbandono, annullamento
e chiusura dell'app cancellano la preview. Una richiesta di approvazione
chiude il candidato con `approval_unavailable` e non scrive nulla fino a
U-CAD-06.

**Stato.** `history_run_state` restituisce la run corrente, oppure tutti i
campi `null` se non ce n'è:

```json
{"schemaVersion":1,"run":{…},"archive_ref":"…","phase":"awaiting_decision","rejection":null,
 "outcome":{"schemaVersion":1,"approvable":true,"status":"completed_valid","completeness":"complete",
  "truncated":false,"non_definitive":false,"unknown_evaluations":"0","skipped_evaluations":"0",
  "reference_completeness":"complete","missing_origins":"0",
  "traces":[{"schemaVersion":1,"trace_id":"A","presence":"present","records":"5"}],
  "candidate":{"schemaVersion":1,"state":"validated",
   "audit":{"schemaVersion":1,"inserted":"1","updated":"0","disappeared":"0","reactivated":"0","unchanged":"4"},
   "origins":[]}},
 "decision":null,"terminal":null}
```

- `phase`: `running`, `awaiting_decision` (preview in attesa della
  decisione) o `finished`. La run finisce con il suo job: `finished`
  esattamente quando `terminal` non è `null`, anche se il worker non ha
  raggiunto la valutazione (annullamento prima dell'avvio o al gate D09,
  budget rifiutato).
- `terminal`: l'esito terminale del job nella forma di `outcome` di
  `validation_state` (`validation`, `technical_failure`, `not_started`).
  Resta anche dopo l'ack e dopo un'altra run nello slot. Con la politica
  `strict` e le evidenze di riferimento incomplete l'esito è
  `technical_failure`, con `rejection`, `outcome` e `decision` a `null`;
  la sezione «Storico» lo mostra come avviso e il report precedente resta.
- `rejection`: un errore del core dopo l'avvio, con i motivi del preflight
  più `generation_conflict`; il job termina come errore tecnico.
- `outcome`: fatti aggregati della run, mai record o valori. `approvable` è
  `true` solo per una `Preview` del core, e solo allora `candidate` non è
  `null`. Il gating è quindi del core: Unknown, Partial, PROCEED, evidenze
  di riferimento incomplete e origini mancanti danno `ValidationOnly`, che
  la GUI mostra con i suoi fatti e senza alcuna decisione. Una traccia
  assente ha `records: null`.
- `candidate.origins`: le origini attestate che la preview registrerebbe;
  `state: "already_committed"` per uno snapshot già nell'archivio.
- `decision`: `abandoned`, `cancelled` o `approval_unavailable`, solo per
  una preview conclusa.

Il client rifiuta come `IPC_INVALID_MESSAGE` una risposta in cui
`approvable` e `candidate` non concordano, una decisione senza candidato o
prima della fine, un `awaiting_decision` senza candidato, un `finished`
senza `terminal` o un `terminal` prima della fine.

**Ciclo di vita.** Il job della run va confermato con
`validation_acknowledge` come una validazione ordinaria, prima di un nuovo
avvio. La run resta attiva finché il suo job non è terminale; da quel
momento chiave e archivio si possono cambiare di nuovo. Mentre la preview attende una decisione lo stadio del job è
`finalizing`: `validation_cancel` risponde `too_late`, e la run si chiude
abbandonando il candidato. Con una run attiva, la scelta di chiave e
archivio è `IPC_BUSY`. Il report della run è quello ordinario, pubblicato al
termine (dopo la decisione, per una preview).

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, policy sconosciuta, valori duplicati o oltre 32, testo vuoto o con controlli | `IPC_INVALID_MESSAGE` |
| `schema_ref` o `trace_id` sconosciuti, `archive_ref` diverso dall'archivio verificato | `IPC_STALE_CONTEXT` |
| Nessun input, input che è la chiave, schema senza profilo in `history_input_choose` o all'avvio, job precedente terminato ma non confermato, `resource-budget.json` non valido | `IPC_INVALID_STATE` |
| Run storica o validazione ancora in corso | `IPC_BUSY` |
| Input non più leggibile, dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Cosa non attraversa l'IPC

Record, valori di correlazione delle origini C1, percorsi (anche del
documento di prova), byte del documento, chiave, report, contenuto dello
snapshot, `history_commitment`, righe dell'audit della run. I byte del
fingerprint compaiono solo dentro la conferma, come nella CLI. I valori di
correlazione compaiono solo nella conferma nativa dell'attestazione, fuori
dalla webview. Della run attraversano solo i fatti aggregati di
`history_run_state` (U-CAD-05): conteggi, stati e il verdetto del core.

## Stato dell'implementazione

- Implementato (U-CAD-02): `apps/lintra-desktop/src-tauri/src/history.rs`,
  registrazione nel dispatcher, client e decoder stretti in
  `apps/lintra-desktop/src/ipc.ts`.
- Implementato (U-CAD-03): `apps/lintra-desktop/src-tauri/src/history/preflight.rs`,
  `HistoricalValidationService::preflight_snapshot` nel core, selettore
  nativo di cartelle in `native_picker.rs`, client in `ipc.ts`.
- Implementato (U-CAD-04): `apps/lintra-desktop/src-tauri/src/history/origins.rs`,
  `validate_snapshot_with_missing_origins` e `MissingHistoricalOrigin` nel
  core, client in `ipc.ts`.
- Implementato (U-CAD-05): il producer in
  `apps/lintra-desktop/src-tauri/src/history/run.rs` (worker, preview,
  gating, pubblicazione di origini e omissioni), le quattro operazioni della
  run, client in `ipc.ts` e la sezione «Storico» della GUI (`History.tsx`).
  Nel core solo il getter `ResolvedHistoricalSchema::schema`.
- Non ancora presente: l'approvazione (`approve_reviewed`), con U-CAD-06.

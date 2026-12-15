# G-CADUI0..3 — Gate CAD UI finale (U-CAD-09)

Data 11 dicembre 2026. Esito: **PASS con i limiti dichiarati sotto**
per G-CADUI1, G-CADUI2 e G-CADUI3, con la CI remota verde sullo SHA
qualificato `1817f8b` (sezione «CI»). Review Codex di U-CAD-09 round 1
APPROVED su `d86d86f`, con il rilievo documentale R1-01 recepito nel limite 5;
integrazione autorizzata dall'autore l'11 dicembre. G-CADUI0 è già
PASS documentale (U-CAD-01). Questo gate non è la release interna: G-REL
richiede anche G-SIOC1, G-OPS2 e G-DUR.

Riferimenti: `MASTER_PLAN_UNIFICATO.md` §6 punto 7 e §7 (G-CADUI0..3: «T1/T2/T3
storico dalla nuova GUI, preview/review/approve CAS, due namespace,
cancel/Unknown/Partial»), riga U-CAD-09 («CI Windows/Linux applicabili,
disclosure capability, readiness interna per funzione»); DEC-MIG-07 («CAD
storico e approval non disponibili senza gate separati»); RSK-MIG-06
(«fixture sintetiche + capability disclosure, nessuna certificazione
implicita»), lasciato aperto da [G-MIG-9](G-MIG-9.md) verso G-CADUI.

**Decisioni dell'autore (11/12):** push del solo branch `work/U-CAD-09` e
avvio di `ci.yml` e `desktop.yml` con `installer=true`; disclosure anche
nell'app (sezione di Informazioni con testo fisso nel backend, campo IPC
additivo); un solo documento qualifica G-CADUI1, G-CADUI2 e G-CADUI3; Windows 11
dalla VM di U-CAD-08, senza un nuovo giro.

**Codice qualificato:** `1817f8b` (sezione «CI»). Rispetto a `4184d15`, su
cui è stata fatta la prova Windows 11 di U-CAD-08, il prodotto cambia per la
disclosure e per `serde_json` 1.0.157 (U-CAD-09.md, «Cosa cambia»).

## Voci dei gate

| Gate | Task | Uscita richiesta | Evidenza | Esito |
|---|---|---|---|---|
| G-CADUI0 | U-CAD-01 | scope storico Tauri | funzioni library, permessi invariati, nessuna norma duplicata; review round 2 APPROVED su `b02ea6c` | PASS documentale (già registrato) |
| G-CADUI1 | U-CAD-02, 03, 04 | candidato non forgiabile, preflight archivio/chiave/namespace, origini C1, omissioni e consenso | handle opaco del candidato nel backend; chiave e archivio solo da dialoghi nativi Rust, nessun percorso al client; eventi senza origine calcolati dal core, PROCEED mai Complete; review APPROVED (round 2, 5, 2) | PASS (limiti 1, 2) |
| G-CADUI2 | U-CAD-05, 06, 07 | preview e gating Unknown/Partial, review esatta e CAS commit, lettura storico e diff | solo `Preview` è un candidato, Unknown/Partial mai approvabili; approvazione del candidato verificato con export nel callback e CAS provato con due istanze; storico, diff e ricerca del record senza dati massivi nel JS; review APPROVED (round 2, 3, 2) | PASS (limiti 2, 3, 4) |
| G-CADUI3 | U-CAD-08 | T1/T2/T3 dalla nuova GUI, due namespace, annullamenti L1, C1, report, errori, riavvio | scenario CAD83 su ULSS 501 e 502 attraverso `AppState::handle` e guidato dall'app React vera; Linux e VM Windows 11 (Edge) su `4184d15`; review round 3 APPROVED | PASS (limiti 5, 6) |
| G-CADUI3 | U-CAD-09 | CI Windows/Linux applicabili | sezione «CI»: CI 48775290187 e Desktop 48775295451 (installer) su `1817f8b` | PASS |
| G-CADUI3 | U-CAD-09 | disclosure delle capability | sezione «Disclosure» | PASS |
| G-CADUI3 | U-CAD-09 | readiness interna per funzione | sezione «Readiness per funzione» | PASS |

«cancel» del master: l'annullamento di una run storica chiude la run con il
job e non scrive (`a_cancel_before_the_historical_body_ends_the_run`,
U-CAD-05); l'abbandono di un candidato non crea revisioni (U-CAD-05, U-CAD-08).

## Disclosure

DEC-MIG-07 rendeva lo storico CAD e l'approvazione indisponibili senza un gate
separato. Dopo U-CAD-02…08 la sezione Storico è nell'app; mancava un punto in
cui l'operatore leggesse cosa è qualificato e cosa no. U-CAD-09 lo aggiunge:

- `src-tauri/src/disclosure.rs`: tabella fissa nel backend, una riga per
  funzione con stato (`available` o `unavailable`) e limiti in parole;
- `app_info` porta il campo additivo `capabilities`, decodificato in modo
  stretto da `readCapabilities` (`src/ipc.ts`): lista di 1–16 voci, id unici,
  testi limitati, stato fra i due valori ammessi;
- Informazioni mostra «Funzioni e limiti» subito dopo la versione. Lo stato è
  scritto per esteso, mai affidato al colore; prima della risposta del
  servizio la sezione dice «Non ancora disponibile».

Nessuna voce dichiara una certificazione (test
`nothing_is_certified_and_sioc_declares_its_scope`). Una funzione che la
versione non ha va elencata come non disponibile invece di essere omessa;
fino a U-NORM-04 era il caso del SIOC cross-run, che da U-NORM-04 è
disponibile con i limiti di DEC-SIOC-SCOPE-01 (riga sotto). L'audit della policy di produzione
(`tests/security_audit.py`, T-MIG-P9-08) resta verde: una sola capability
Tauri locale, nessun host nuovo nel bundle.

## Readiness per funzione

Stato dichiarato nell'app (`disclosure.rs`) e sue fonti. «Disponibile» vuol
dire utilizzabile per lavoro interno con i limiti indicati, non distribuibile
ai colleghi: quello è G-REL.

| Funzione | Operazioni IPC | Task | Stato | Limiti dichiarati nell'app | Fonte dei limiti |
|---|---|---|---|---|---|
| Archivio, chiave e linea dello storico | `history_archive_state`, `history_key_choose`, `history_archive_choose`, `history_namespace_parameters`, `history_namespace_check` | U-CAD-03 | disponibile | l'app non crea archivi (`lintra history init`); archivio e chiave nelle cartelle scelte dall'operatore, radice per account non collegata | U-CAD-03 («un archivio non viene mai creato qui»), U-CAD-07 (radice per account a U-OPS-03) |
| Origini degli eventi e consenso alle omissioni | `history_origins_page`, `history_origin_attest`, `history_origin_withdraw`, `history_omissions_state`, `history_omissions_consent` | U-CAD-04 | disponibile | un'origine attestata e non approvata si perde alla chiusura | U-CAD-08 (riavvio: l'attestazione non approvata non sopravvive) |
| Anteprima, revisione e approvazione di una revisione | `history_run_traces`, `history_input_choose`, `history_run_start`, `history_run_state`, `history_candidate_state`, `history_candidate_decide`, `history_candidate_approve` | U-CAD-05, 06 | disponibile | CAD83 candidato di runtime, non FROZEN, solo da bundle esterno con i dataset; solo dati sintetici, nessuna certificazione; destinazioni di rete provate solo su cartelle locali | README dell'app (profilo CAD), U-CAD-06 («Limiti») |
| Consultazione dello storico, diff e ricerca di un record | `history_read_snapshots`, `history_read_diff`, `history_read_diff_state`, `history_read_diff_cancel`, `history_read_diff_export`, `history_read_record` | U-CAD-07 | disponibile | solo dati sintetici; export del diff sul thread della GUI senza prove di carico; dialogo Win32 della chiave del record mai provato a mano | U-CAD-07 (`shortcut:` in `read.rs`, Win32 verificato per tipi) |
| Run mensile SIOC e controllo delle chiavi primarie fra invii diversi | le stesse dello storico, con `kind: "cross_run"` | U-NORM-03/04 | disponibile | solo tracciati 1–3 (4.1/4.2 di Azienda Zero fuori dal flusso dell'operatore); dati sintetici; confronto limitato all'archivio scelto; nessuna prova di carico con volumi reali; distribuibile solo dopo G-REL | DEC-SIOC-SCOPE-01, U-NORM-04 (review Codex R1-02) |

**Aggiornamento U-OPS-03 (11 dicembre 2026).** La riga «Archivio, chiave e
linea dello storico» descrive la qualifica su `1817f8b`. Con U-OPS-03 l'app
crea un archivio nuovo solo in `<radice per account>/archives/<nome>`
(`history_archive_create`) e la disclosure lo dice: i limiti della voce
`history_archive` in `disclosure.rs` sono ora «un archivio nuovo si crea solo
nella cartella dati dell'account…» e «la chiave resta nella cartella scelta
dall'operatore: l'app non ne fa copie». Il limite 2 qui sotto vale per la
chiave e per i report; per gli archivi vale il dossier
[U-OPS-03](U-OPS-03.md). Il resto della tabella non cambia.

## CI

Push del solo branch `work/U-CAD-09` (nessun push di `integration`), `ci.yml`
e `desktop.yml` con `installer=true` avviati sul branch.

**Codice qualificato: `1817f8b6a11da584b3d7f924fc480add929bd5b0`.**

| Run | Job | Esito |
|---|---|---|
| [CI 48775290187](https://github.com/UraganoAngelina/lintra/actions/runs/48775290187) | Verify Linux e Windows MSVC, Reopen counterpart snapshot Linux e Windows, Compare Linux and Windows JSONL bytes | success |
| [Desktop 48775295451](https://github.com/UraganoAngelina/lintra/actions/runs/48775295451) | Linux: test 154 passati e 5 ignorati, smoke X11, supply chain `CHECK_PASS` e `ADVISORIES_PASS` | success |
| | Windows Server MSVC: test 151 passati e 4 ignorati, compreso `cad83_t1_t2_t3_two_namespaces_through_the_real_ipc`; smoke | success |
| | installer NSIS `Lintra_0.1.1-rc.5_x64-setup.exe` `fd6dd4b0…2897`, exe installato `067526db…781a`, WebView2 offline firmato Microsoft | success |

Artefatti della run: installer `sha256:580eeabf…ae4c`, eseguibile Windows
`sha256:b17d5008…6327`, eseguibile Linux `sha256:c7e70d88…4fc2`.

Prima run, su `cbe461e`: [CI 48766604196](https://github.com/UraganoAngelina/lintra/actions/runs/48766604196)
success, [Desktop 48766610016](https://github.com/UraganoAngelina/lintra/actions/runs/48766610016)
failure in due job, nessuno dovuto alla disclosure:
- Linux, audit degli advisory: RUSTSEC-2026-0649, -0650 e -0659 su
  `serde_json 1.0.151`, pubblicati il 6 dicembre. Corretti con 1.0.157
  (`8fe9933`), per decisione dell'autore;
- Windows, test CAD83 di U-CAD-08, alla sua prima esecuzione remota: il
  controllo dell'albero dei dati di riferimento (U-FIX-04) rifiutava la
  cartella del test con `SharedMutation`, perché sul runner altri account
  possono scriverci. Causa trovata con una build di diagnosi su un branch
  temporaneo, poi cancellato; il test ora mette il bundle in una cartella
  privata creata dal core (`1817f8b`). Il prodotto non cambia.

La disclosure resta come in `cbe461e`; i due commit successivi cambiano solo
una dipendenza e il fixture di un test.

## Limiti

1. **Dialoghi nativi reali.** GTK e Win32 non hanno test automatici; in
   U-CAD-08 li risponde l'operatore scriptato. Il dialogo Win32 della chiave
   del record è compilato nella build Windows ma non è mai stato usato a mano.
2. **Radice per account.** Archivi, chiave e report stanno dove li sceglie
   l'operatore; la radice per account è U-OPS-03 (G-OPS1).
3. **Export del diff sul thread della GUI**, senza prove di carico (U-CAD-07).
4. **Destinazioni condivise** provate solo su cartelle locali (U-CAD-06, 07).
5. **Webview e trasporto.** Il test GUI usa Chromium/Edge e un ponte HTTP che
   serializza le richieste. Lo smoke nativo prova solo l'avvio di
   WebKitGTK/WebView2 e l'handshake React/IPC; la concorrenza del trasporto
   Tauri nello scenario GUI non è provata (U-CAD-08). I test concorrenti del
   backend sono evidenze distinte (R1-01 della review di U-CAD-09).
6. **Windows 11.** La prova in VM è su `4184d15`. Su `1817f8b` Windows è
   provato dalla CI (Windows Server: test, compreso lo scenario CAD83, smoke e
   installer), non da un nuovo giro in VM (decisione dell'autore).
7. **Dati.** Solo fixture sintetiche; CAD83 resta candidato di runtime e non
   FROZEN. Con dati reali vale G-REAL (U-OPS-09).

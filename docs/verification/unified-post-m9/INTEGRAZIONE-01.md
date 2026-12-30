# INTEGRAZIONE-01: flussi di novembre 2026 e correzioni della ultrareview

Stato al 30 dicembre 2026: branch locale `work/INTEGRAZIONE-01`, creato da `work/T-UR-P0` (`67ec84d`) con la
fusione di `work/SIAR-01` (`117c2ab`). `integration` è ancora `450d931`, base comune dei due branch. Non ancora in
review e non pubblicato.

I dossier delle singole task restano la fonte per il loro contenuto: [T-UR-P0](T-UR-P0.md), [ADI-01](ADI-01.md),
[SIOC-01](SIOC-01.md), [HOSPICE-01](HOSPICE-01.md), [COT-01](COT-01.md). Qui c'è solo ciò che nasce dalla fusione.

## Conflitti

38 file in conflitto. In generale la logica è quella delle correzioni T-UR e i testi mostrati sono quelli italiani di
SIAR-01. Sono stati tradotti anche i messaggi che le correzioni avevano aggiunto in inglese.

| Punto | Scelta |
|---|---|
| Profili CAD | Le correzioni T-UR-077 (posizione 60 di 2.22), T-UR-078 (valutazione iniziale richiesta all'evento) e T-UR-079 (codice della prestazione senza accesso) valgono ora in tutti e tre: 2024-06 candidato 1 e 2, 2026-11. In 2026-11 la regola UCPDOM vale per i valori 2 e 3 di 2.3 (ADI-01). |
| `src/schema/raw.rs` | Rigenerato dalla grammatica fusa. `generate_raw_model.py` conosce ora `unique_keys`, il trimestre del confronto fra invii e il parametro di `derived_compare`. |
| Funzionalità dichiarate (T-UR-013) | Il controllo copre anche `calendar_quarter` e la condizione `when` di `unique_keys`. |
| Presenza condizionale | L'errore riporta sia i valori che l'hanno deciso (T-UR-003) sia la condizione in parole. |
| Confronto fra invii | «Nessun invio approvato» resta non determinabile per i flussi mensili fuori da gennaio. Per i trimestrali il primo invio può essere di qualunque trimestre, come deciso per HOSPICE. |
| Rinvio modificato (T-UR-059) | Vale anche per i trimestrali: lo stesso invio con altri contenuti è rifiutato e non più giudicato sui singoli record. |
| Progressivo già usato (T-UR-080) | Vale anche per SIAR: è un errore sul record, senza anteprima. Prima fermava l'esecuzione. |
| Bundle incorporato | `operational-embedded-2026-12-30.1`, 8 schemi di 5 flussi. |

## Difetti emersi dalla fusione

- Git non segnalava un errore in `history/preflight/storico.rs`: l'importazione cercava il recupero nella cartella del
  flusso (`storico-sioc`) e non in quella della versione (`storico-sioc-2026-11`). Un'importazione interrotta e ripetuta
  nella stessa sessione lasciava l'archivio precedente con il nome `-sostituito` senza dirlo. Il test è in
  `analysis_full_of_sioc_november_2026_uses_its_own_archive`: fallisce con la vecchia riga e passa con la nuova.
- `test_windows_manifests.py` falliva su GitHub (run 52710530189): Windows PowerShell 5.1, avviato da PowerShell 7, ne
  eredita `PSModulePath` e il manifest restava vuoto. Correzione in `51a0b75`, confermata su Windows dalla run
  52710974232.
- Desktop Windows (run 52710534613), due test. `every_registered_operation…` cercava `\n` in un sorgente che lì ha
  CRLF; provato qui convertendo i due file. In `a_capture_the_browser_never_answers…` il server finto chiudeva la
  connessione con dati non letti: Windows la azzera e perde la risposta. Ora attende che il client chiuda.
- La prova dell'interfaccia aspettava le versioni di aprile e giugno. Ora attende quelle di novembre, e in SIOC il
  tracciato 1 è parziale perché ha un controllo verso il tracciato 2 (`SIOC-1-EPISODE`).

## Test cambiati

- Testi inglesi attesi sostituiti con quelli italiani, senza togliere asserzioni.
- `adi_accepts_and_rejects…`, `adi_reports_a_blank…` e `every_blank_field…`: i record UCPDOM hanno ora la posizione 60
  di 2.22 compilata. Tre casi nuovi provano il rifiuto in 2026-11.
- Chiavi trimestrali e storico SIAR: attese aggiornate a T-UR-059 e T-UR-080.
- `unique_keys_can_compare_only…` dichiara `expressions.v1`, richiesta da T-UR-013.
- `test_release.py` e i probe nativi tengono conto dei cinque flussi. Il testo della release dice ora «with their
  reference data».
- Transcript, golden e impronte in `parity-fixtures.json` rigenerati con i loro script.

## Verifiche

Tutte su Linux, sull'albero fuso, prima del commit.

| Comando o ambito | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1320 test |
| `cargo test --workspace --locked` | PASS, 1269 test |
| `cargo test -p lintra --no-default-features --locked` | PASS |
| Desktop: `cargo test --locked`, clippy | PASS, 202 test |
| Node: test, lint, build | PASS, 313 test |
| `scripts/tests` con PowerShell 7, `xtask` con i test ignorati | PASS, 108 test di script |
| Clippy di core (predefinito e tutte le feature) e `xtask`, fmt, workspace, piano unificato | PASS |
| Smoke dei tre benchmark | PASS |
| Generatori: `raw.rs`, ADI, SIOC, HOSPICE, COT, SIAR | PASS, nessuna differenza |
| Interfaccia vera in Chromium headless: LocalOnly CAD e SIOC, Full SIOC, HOSPICE, COT e CAD, importazione XLSX | PASS |
| CI remota di questo branch | NOT_RUN, non pubblicato |

CI remota dei due branch di partenza:

| Branch | CI | Desktop | SQLite |
|---|---|---|---|
| `work/SIAR-01`, `117c2ab` | PASS, 52710538912 | PASS, 52710543280 | non avviata |
| `work/T-UR-P0` | PASS su `51a0b75`, 52710974232 | FAIL su `67ec84d`, 52710534613 | PASS su `67ec84d`, 52710547598 |

I due test falliti nel desktop Windows sono corretti qui e la conferma su Windows manca ancora.

## Limiti e punti da confermare

- Gli hash dei tre schemi CAD cambiano a versione invariata. Un archivio approvato con un hash precedente non è più
  compatibile. L'autore ha dichiarato il 23 dicembre che nessun archivio CAD contiene invii approvati.
- T-UR-078 in 2026-11: ogni evento deve avere la valutazione iniziale nell'archivio nuovo o nell'invio. È coerente con
  la decisione che chiude tutte le prese in carico il 31/12 e le riapre l'1/1. Un evento non riaperto è un errore.
- `python verify_full_contract.py` fallisce già su `integration`, come scritto nel dossier T-UR-P0.
- Desktop su Windows, VM, probe nativi e build di release riproducibile: NOT_RUN su questo branch.

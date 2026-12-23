# SIOC-01: tracciato SIOC di novembre 2026 (ICD-10-IM e CIPI)

Stato al 23 dicembre 2026: commit `c3bc517` su `work/SIAR-01`, sopra ADI-01.
CI remota superata su `91570db`. Non ancora in review.

Formalizzazione: [README](../../normative/sioc/2026-11/README.md),
[decisioni e gap](../../normative/sioc/2026-11/decisions.md),
[matrice](../../normative/sioc/2026-11/traceability.md).

## Che cosa cambia

- Nuovo profilo `SIOC/2026-11.runtime-candidate.1`, tracciati 1-3, predefinito, nel
  bundle `operational-embedded-2026-12-23.1`.
- Schema completo `schemas/sioc/2026-11.complete.1`, con 4.1 e 4.2, usato solo dai test.
- Desktop: il nuovo formato usa l'archivio `storico-sioc-2026-11`. L'importazione di un
  archivio dell'altro formato è rifiutata.
- Rust: registrazione del file in `src/bundle.rs` e nome dell'archivio in
  `apps/lintra-desktop/src-tauri/src/history/preflight/storico.rs`, approvati dall'autore
  il 23 dicembre.
- DSL, compiler e motore: un'aggiunta sola, approvata dall'autore il 23 dicembre. L'asserzione
  `derived_compare` confronta un valore derivato con un parametro dell'invio, con la
  capability `parameters.compare.v1`. Test in `tests/parameter_compare.rs`.
- I test desktop che usano i record di aprile scelgono ora quella versione in modo esplicito.

Dopo le risposte dell'autore del 23 dicembre: procedure 2.38-2.48 controllate sull'elenco
sistematico CIPI (D-11), 99 in 3.21 legato solo a 2.7 = 8 (D-15), forma di 2.26 più
precisa (D-14), dimissione nel periodo dell'invio (G-02). SIAR, ADI e SIOC usano tutti il
Testo Revisionato di ICD-10-IM (D-10).

## Completezza

| Voce | Quantità |
|---|---:|
| Campi del PDF censiti | 135 su 135 |
| Regole eseguibili oltre ai controlli di campo | 75, di cui 71 nel profilo operativo |
| Requisiti documentati e non eseguiti | 12, di cui 1 gap della DSL |
| Casi di prova con codici attesi scritti dalla fonte | 138 |
| Primitive nuove | 1 operando, `parameter` |

Dopo la prima esecuzione sono cambiate due attese. Con provenienza 14 la fonte richiede
anche 2.29, che mancava dal record di prova. Un record 2 diverso da quello approvato non è
più il padre delle sue valutazioni: agli errori si aggiunge un `E_MISSING_PARENT_RECORD`
per ogni valutazione, per come il motore tratta i record non validi.

## Compatibilità

- Schemi SIOC di aprile, in sorgente e nel bundle: identici a `0bc437a`.
- SIAR e ADI: cambia solo la tabella ICD-10-IM, con la stessa versione dello schema. Il
  passaggio non è stato provato su un archivio con invii già approvati.
- Schemi CAD 2024-06: SIOC-01 non li tocca; li modifica ADI-01.
- Chiavi, lunghezze, parametri e policy storica sono quelli di aprile, verificati da
  `storico_identico_ad_aprile`.
- Un invio già approvato con aprile non entra nel nuovo archivio.

## Verifiche locali del 23 dicembre 2026 (Linux)

| Controllo | Esito |
|---|---|
| `cargo test --workspace --all-features --locked` | PASS, 1178 passati, 8 ignorati |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, anche con `--all-features` | PASS |
| `cargo test` in `src-tauri` | PASS, 181 passati, 8 ignorati |
| `cargo clippy --all-targets --locked -- -D warnings` in `src-tauri` | PASS |
| `cargo fmt --check` nei due workspace | PASS |
| `npm test`, `npm run lint` | PASS, 273 test |
| `flussi_gui` con Chromium | PASS da sola; una volta FAIL per timeout mentre giravano le altre suite |
| Generatori SIOC, SIAR e ADI in confronto | PASS |
| `python3 -m unittest discover -s scripts/tests`, `scripts/check_workspace.py` | PASS |
| `cad_gui` con Chromium, fallito anche su HEAD pulito in ADI-01 | NOT_RUN |
| Prestazioni, prove manuali su Windows 11, file SIOC reali | NOT_RUN |

Tutti i controlli PASS sono stati ripetuti dopo l'estensione della DSL e il cambio di tabelle. Gli eseguibili di
test del core sono stati avviati a tre per volta; codici di uscita 0.

I due transcript desktop sono stati rigenerati con `LINTRA_UPDATE_GOLDEN=1`.

## CI remota del 23 dicembre 2026

Eseguita su `91570db`, che contiene ADI, SIOC, HOSPICE e COT. I commit delle singole task non
hanno una CI remota propria.

| Run | Linux | Windows |
|---|---|---|
| [`ci.yml` 51431632543](https://github.com/UraganoAngelina/lintra/actions/runs/51431632543), core con tutte le feature | PASS, 1207 | PASS, 1196 |
| Stesso run: byte JSONL uguali fra i due sistemi, database riaperto sull'altro | PASS | PASS |
| [`desktop.yml` 51431638704](https://github.com/UraganoAngelina/lintra/actions/runs/51431638704) | PASS, 183 | PASS, 179 |
| Installer Windows (NSIS), solo su richiesta | NOT_RUN | NOT_RUN |

Il primo giro, su `c158272`, era fallito su Windows per un test non aggiornato ai testi
italiani: causa e correzione sono in [ADI-01](ADI-01.md).

## Limiti e punti aperti

- LocalOnly non conosce il periodo: `SIOC-2-PERIOD` è eseguita solo in Full (G-02).
- Coerenza della diagnosi con sesso ed età non eseguita (G-01).
- Le tabelle ICD-10-IM e CIPI hanno licenza CC BY-NC-ND 4.0. L'autore ha autorizzato il push il
  23 dicembre 2026; la compatibilità con la licenza non è stata verificata.

# T-UR-P0: correzioni P0 della ultrareview

Stato al 25 dicembre 2026: branch `work/T-UR-P0`, creato da `integration` (`450d931`), lo snapshot
revisionato. Non ancora in review, non pubblicato.

Fonte: le 13 task P0 di `TASK_INDEX.md` nella cartella `remediation` della ultrareview. L'autore ha
autorizzato lo sviluppo; merge e push restano da autorizzare.

## Che cosa cambia

| Task | Commit | Comportamento dopo la correzione |
|---|---|---|
| T-UR-005 | `5726a81` | Senza il parametro del namespace, il controllo saltato si conta su ogni record, anche di lunghezza errata o con il campo non valido |
| T-UR-011 | `de19bd8` | Un piano con `cross_run_validation` non parte senza il produttore dell'evidenza (`InvalidPlan`) |
| T-UR-018 | `e8cbeeb` | Il compilatore rifiuta uno schema in cui una valutazione mancante non è Unknown |
| T-UR-041 | `aafad3e` | I campi di correlazione delle prestazioni e degli accessi valgono solo se PASS1 li ha qualificati |
| T-UR-048 | `67f1a95` | Un ID di invio già approvato non si riusa con periodo, schema o hash diversi |
| T-UR-051 | `06c5955` | Un'attestazione di origine vale solo per l'entità elencata |
| T-UR-055 | `3984993` | Evidenza storica e candidato devono poggiare sulla stessa generazione, altrimenti `GenerationConflict` |
| T-UR-057 | `1ea277d` | Fuori da gennaio, senza una base approvata del flusso, le chiavi strette sono Unknown |
| T-UR-077 | `e820057` | Il CAD operativo applica le due regole T70 sulla posizione 60 del campo 2.22 |
| T-UR-030 | `8c90201` | Il manifest accanto alle radici si trova con qualunque grafia dei percorsi: è verificato e non è sovrascrivibile |
| T-UR-052 | `55527f4` | Ogni ricerca confronta `latest` con `records`; se non concordano l'errore è `CorruptStorage` |
| T-UR-064, T-UR-065 | `fc45b8f` | Backup e restore rimuovono solo ciò che hanno creato; su Unix aprire o chiudere un adapter non libera più i lock SQLite del processo |

T-UR-064 e T-UR-065 sono in un solo commit perché riscrivono la stessa funzione di
`file_security.rs`.

## Verifiche locali, Linux, 25 dicembre 2026

| Verifica | Esito |
|---|---|
| `cargo fmt --all -- --check`, core, `xtask` e desktop | PASS |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, anche con `--all-features` | PASS |
| `cargo test --workspace --locked` | PASS, 1135 superati, 8 ignorati |
| `cargo test --workspace --all-features --locked` | PASS, 1157 superati, 8 ignorati |
| `cargo test -p lintra --no-default-features --locked` | PASS, 1135 superati, 8 ignorati |
| `xtask`: clippy e test con `--include-ignored` | PASS |
| Desktop: `cargo test --locked` e clippy, profilo debug | PASS, 190 superati |
| Desktop: `npm run lint`, `npm test`, `npm run build` | PASS, 273 test Node |
| Test degli script, `check_workspace.py`, smoke dei tre benchmark | PASS |
| `cargo clippy -p lintra --all-targets --target x86_64-pc-windows-gnu` con compilatore C fittizio | PASS, solo controllo dei tipi |
| `cargo check --all-targets` su ogni commit del branch | PASS |
| CI remota, test eseguiti su Windows, VM | NOT_RUN |
| Build release del desktop, smoke Xvfb, riproducibilità, SBOM | NOT_RUN |

I test Rust girano con `profile.dev.package.lintra.debug=0`, che toglie solo i simboli di debug.
Dopo la corsa completa è cambiato soltanto un attributo `allow(dead_code)` in un file di supporto
dei test.

Regressioni viste fallire senza la correzione: T-UR-005, 030 (CLI e import strutturale), 052, 065 e
077 sul codice originale; T-UR-064 rimettendo nel codice nuovo la pulizia precedente. Per T-UR-011,
018, 041, 048, 051, 055 e 057 questa prova non è stata eseguita.

Costo di T-UR-052, misurato con 1000 eventi per namespace e tre trimestri in debug: due corse con la
query precedente e tre con la nuova. Una delle tre coincide con le precedenti in cinque campioni
su sei, le altre due sono più lente del 15-35%. Su un archivio con molte revisioni non è misurato.

## Limiti e punti da confermare

- T-UR-077 cambia l'hash di `CAD/2024-06.runtime-candidate.1` senza cambiarne la versione. Un
  archivio approvato con l'hash precedente non è più compatibile.
- `work/SIAR-01` ha lo stesso difetto in `CAD/2024-06.runtime-candidate.1`,
  `CAD/2024-06.runtime-candidate.2` e `CAD/2026-11.runtime-candidate.1`: in B1 mancano le due regole
  T70. Vanno corretti lì.
- La fusione di prova con `work/SIAR-01` dà conflitti in 7 file: `ci.yml`, i due transcript
  desktop, `MANIFEST.json`, `src/application/cross_run.rs`, `tests/cross_run_validation.rs` e
  `tests/flows_embedded.rs`.
- T-UR-041: gli stati di PASS1 arrivano dall'osservatore storico. `FlowValidator::validate` senza
  osservatore non li ha, come per gli altri operandi.
- T-UR-057: un tracciato stretto sempre assente in una storia approvata è giudicato dall'archivio,
  non reso Unknown.
- T-UR-064: chi scrive in una cartella di backup prima che la copia sia verificata perde quanto
  scritto, perché la copia non corrisponde più ed è rimossa. Un restore fallito lascia la copia se
  non riesce a rileggerla.

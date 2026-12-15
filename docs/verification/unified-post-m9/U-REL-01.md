# U-REL-01 — Scope della distribuzione interna, nessun freeze clinico

Stato: **DONE** (15 dicembre 2026). Review Codex round 1 APPROVED su
`c62ae1a` (codice `843e7f7`), con R1-01 MINOR recepito nel registro P0/P1;
integrazione autorizzata dall'autore: fast-forward di `integration` da
a071948 a c62ae1a, nessun push di `integration`. Branch `work/U-REL-01` da
`integration` `a071948` (chiusura U-NORM-04). Gate G-REL, che resta
NOT_VERIFIED: lo chiudono U-REL-02 e la firma dell'autore.

Fonti: prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-REL-01.md`;
`MASTER_PLAN_UNIFICATO.md` D14, §6 punto 6, §7 (G-REL), §11; ratifica
2026-11-10 («Gate e distribuzione»); `PROMPT_ZERO_AGENT.md` punto 7;
`DEPENDENCY_GRAPH.json` e `DEPENDENCY_MAP.md`; [G-MIG-9](G-MIG-9.md)
(scoreboard e RSK-MIG); `LINTRA_POST_M9_GAP_REGISTER.md`; dossier delle
funzioni citate sotto; stato unificato.

## Prerequisiti

U-UI-02, U-CAD-09, U-NORM-04 e U-OPS-08 DONE. I cinque gate componenti di
G-REL sono positivi con limiti: G-MIG-9, G-CADUI3, G-SIOC1 (15/12), G-OPS2,
G-DUR (software; hardware NOT_TESTED_HARDWARE).

## Decisioni dell'autore (15 dicembre 2026)

- **Versione dell'app desktop: 0.2.0**, finale e non candidata: U-REL-02
  prova proprio l'installer che si distribuisce, senza ricostruirlo alla
  firma. Non è una 1.0 né un profilo FROZEN (D14).
- **Core e CLI restano `0.1.1-rc.3`**: `validator_version`, report e golden
  non cambiano byte.
- **«Funzioni e limiti» elenca tutte le funzioni della release**, non solo
  quelle dello storico.

## Cosa cambia

| File | Perché |
| --- | --- |
| `apps/lintra-desktop/package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json` | Versione 0.2.0 |
| `apps/lintra-desktop/sbom.cdx.json` | Rigenerato con `scripts/supply_chain.py sbom`: cambiano solo la versione e i due hash dei lock |
| `.github/workflows/desktop-installer.yml` | Nomi degli installer: `Lintra_0.2.0_x64-setup.exe`; quello di sola prova dell'aggiornamento diventa `0.2.1-rc.1` (mai distribuito, come prima `0.1.1-rc.6`) |
| `apps/lintra-desktop/src-tauri/src/disclosure.rs` | Cinque funzioni nuove nella disclosure, ognuna con limiti presi dai dossier; test della lista completa |
| `apps/lintra-desktop/src/About.tsx`, `README.md` | Il testo non parla più solo di «funzioni dello storico» |
| `apps/lintra-desktop/tests/ipc-vectors.json`, `cad-e2e-transcript.json`, `sioc-e2e-transcript.json` | `app_version` e `capabilities` di `app_info`; transcript rigenerati con `LINTRA_UPDATE_GOLDEN=1`, il resto delle frame è identico |
| `scripts/tests/test_release.py` | Una versione sola in manifest, lock, SBOM e workflow dell'installer |
| `docs/releases/desktop-0.2.0.md` | Note di rilascio per i colleghi |

Nessuna modifica al core, al contratto IPC (il decoder accetta già fino a 16
voci da 8 limiti), alla normativa, ai golden o alle dipendenze.

## Capability effettive

Sono quelle che `app_info.capabilities` dichiara, tutte `available`, in
quest'ordine:

| id | Funzione | Fonte dei limiti |
| --- | --- | --- |
| `validation_local_only` | Validazione di un singolo tracciato | T-MIG-P9-01, `MIGRATION_SCOPE_PARITY.md`; una run attiva (`jobs.rs`, `ErrorCode::Busy`) |
| `validation_full` | Validazione di un invio con più tracciati | T-MIG-P9-08; Windows 11 in VM su uno SHA precedente (T-MIG-P7-09, 14/14), poi solo CI |
| `report_export` | Esportazione JSONL, CSV, XLSX | U-OPS-04 (consenso, sovrascrittura, SMB in CI), RSK-MIG-04 |
| `history_archive`, `history_origins`, `history_run`, `history_read` | Storico CAD | U-CAD-03…08, G-CADUI3 (invariati) |
| `sioc_cross_run` | Run mensile SIOC | U-NORM-04, DEC-SIOC-SCOPE-01 (invariato) |
| `archive_backup` | Backup verificato | U-OPS-06 (sincrono, nessuna rotazione, Windows solo CI) |
| `archive_restore` | Ripristino in un archivio nuovo | U-OPS-08 (freschezza, journal, sincrono, Windows solo CI) |

Nessuna voce dichiara una certificazione; `Unavailable` resta nel contratto
per le funzioni future.

## Registro P0/P1

**Criterio.** P0: una funzione della release dà un esito falso (Complete o
Valid non veri), perde o espone dati, o rompe un confine di sicurezza. P1:
una funzione della release non funziona, oppure un requisito di G-REL non
è ancora provato; avere un responsabile non lo chiude. P2: limite noto, mostrato all'operatore o con
un responsabile. P3: strumenti o documenti, non il prodotto.

**Ricognizione del 15/12** (fuori dal repository dove indicato):

1. Esito dell'ultima review Codex di ogni task, da
   `lintra-review-handoffs/` e dal registro unificato: tutte APPROVED tranne
   due chiuse dall'autore senza secondo round.
2. `git grep -n "shortcut:"` su core, app, xtask e script: quattro voci.
3. Rischi RSK-MIG-01..10 di [G-MIG-9](G-MIG-9.md), voci P1 del registro
   delle lacune, gate non chiusi nello stato unificato.
4. Controlli eseguiti su questo codice: suite desktop, `security_audit.py`,
   `verify_full_contract.py`.

| Voce | Classe | Esito |
| --- | --- | --- |
| T-MIG-P7-08: round 1 BLOCKED (R2, R3 MAJOR) | P3 | Difetti degli script del banco privacy, non del prodotto; corretti e provati in VM; chiusura senza secondo round per decisione dell'autore |
| T-MIG-P4-11: P411-01 MAJOR | P3 | Un test non compilava contro `integration`; corretto nel rework, la suite compila e passa oggi (169/0/7) |
| `shortcut:` backup, ripristino (`history/preflight.rs`) ed export del diff (`history/read.rs`) sul thread della GUI | P2 | La finestra si ferma con archivi grandi; dichiarato in «Funzioni e limiti» |
| `shortcut:` RUSTFLAGS in `scripts/desktop_reproducible.py` | P3 | Strumento di build |
| RSK-MIG-06 (SIOC e CAD normativi) | — | Chiuso da G-SIOC1 e G-CADUI3, limiti nella disclosure |
| RSK-MIG-01 (memoria del motore Full) | P2 | Misurata in U-PERF-02 (G-PERF PASS); SIOC non misurato, dichiarato |
| RSK-MIG-03 (crash dump non provocato), RSK-MIG-08 (nessun secure erase) | P2 | Limiti; i dati reali passano da G-REAL |
| GAP-01..06 «P1 prima dell'uso reale» | P2 per la release | Condizione d'uso, non difetto: dati reali solo con la checklist G-REAL chiusa, scritto nelle note di rilascio |
| Prove manuali su Windows 11 (installer pulito con due account, Full sullo SHA finale, backup, ripristino, dialogo della chiave) | P1 aperto | Responsabile U-REL-02, requisito di G-REL da chiudere con evidenze reali sull'installer finale; la disclosure dice cosa manca |
| `verify_full_contract.py` FAIL | P3 | Già noto da U-CAD-09: fissa il contenuto di `tests/cli_full.rs` alla qualifica Full, poi cambiato; strumento, non prodotto |
| `security_audit.py` fuori dalla CI | P2 | Eseguito su questo codice: `PRODUCTION_POLICY_AUDIT_PASS` |
| G-OPS0 aggregato NOT_VERIFIED | P3 | Non è un componente di G-REL; G-OPS1 e G-OPS2 PASS coprono l'operatività |
| G-DUR hardware NOT_TESTED_HARDWARE | P2 | Limite ratificato (master §5) |

**Esito: nessun difetto P0/P1 di prodotto individuato. Resta aperto un P1
di qualifica:** le prove manuali su Windows 11 dell'installer finale, a
carico di U-REL-02. Va chiuso con evidenze reali prima di G-REL; avere un
responsabile non lo chiude (R1-01 della review Codex).

## Installer per i colleghi autorizzati

`desktop-installer.yml` costruisce l'installer NSIS per macchina, con
WebView2 offline, e la ricevuta. Non pubblica nulla. Push del branch
autorizzato dall'autore il 15/12; Desktop adapter
[49523755387](https://github.com/UraganoAngelina/lintra/actions/runs/49523755387)
con `installer=true` su `843e7f7`: success sui tre job.

Artefatti scaricati in `/home/alberto/Desktop/LINTRA/lintra-releases/desktop-0.2.0/`
(fuori dal repository), con `release-manifest.json` e `SHA256SUMS` come per
rc.5; gli hash dei file scaricati coincidono con la ricevuta e con i
SHA256SUMS della CI.

| Artefatto | SHA-256 |
| --- | --- |
| `installer/Lintra_0.2.0_x64-setup.exe` (304.785.097 byte) | `1cb9f407f6e0688eae3762a08f25bae7e428a7fae09362a96304e32aae72e1b6` |
| eseguibile installato (dalla ricevuta) | `54e922c1b5fa31fe139b7c7542e785a26cf7ac80de15a30d03a3f567131e0513` |
| WebView2 incluso, 1.3.327.23 | `00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb` |
| `test-only/Lintra_0.2.1-rc.1_x64-setup.exe`, mai distribuito | `4ee84cd80ae4011516e96f2cead0986b4192a9f172b415d139fb98ca59cdc258` |
| `windows/lintra-desktop.exe`, riproducibile | `ebd44924f75f6f9a6e51c8d288fbc2ee715b5b40bf407f8664c1184c933448f7` |
| `linux/lintra-desktop`, riproducibile | `640535cf78e4a6d7ec2e8203ba0c2a65725d447bbb54eba605507165050e4b3e` |

Nessun tag e nessuna release GitHub: l'installer arriva ai colleghi
dall'autore, dopo G-REL. Non è firmato Authenticode, come rc.5. U-REL-02 lo
prova su Windows 11.

## Test e verifiche

Log in `lintra/target/codex-review-evidence/U-REL-01-dev/`.

| Controllo | Esito |
| --- | --- |
| desktop `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS |
| desktop `cargo test … --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol` | PASS, 169/0/7 (prima 168: più `the_internal_release_discloses_every_function_it_offers`) |
| desktop `cargo clippy … --all-targets -- -D warnings` | PASS |
| `npm run lint`, `npm test`, `npm run build` | PASS, 258/258 |
| `python3 scripts/supply_chain.py check` | PASS |
| `python3 -m unittest discover -s scripts/tests` | PASS; il test nuovo fallisce se `tauri.conf.json` torna a `0.1.1-rc.5` (`version-mutation.log`) |
| `apps/lintra-desktop/tests/security_audit.py` | `PRODUCTION_POLICY_AUDIT_PASS` |
| `tests/native_smoke.py` su Wayland (CachyOS) | `NATIVE_DESKTOP_SMOKE_PASS`, nessun processo rimasto |
| `cargo xtask verify-artifact --product desktop` in locale | NOT_RUN valido: senza le RUSTFLAGS di remap della CI l'eseguibile locale contiene `/home/` e viene rifiutato; lo esegue la CI |
| CI remota Desktop adapter 49523755387 su `843e7f7`, `installer=true` | PASS. Linux: Node 258/258, Rust desktop 169/0/7, `verify-artifact`, eseguibile riproducibile, smoke X11 `NATIVE_DESKTOP_SMOKE_PASS`, `SUPPLY_CHAIN_CHECK_PASS` e `SUPPLY_CHAIN_ADVISORIES_PASS`. Windows: Node 258/258, Rust desktop 166/0/6, smoke, eseguibile riproducibile. NSIS: due installer e ricevuta con WebView2 verificato. `the_internal_release_discloses_every_function_it_offers` PASS su entrambi gli OS. Log `desktop-49523755387.log` |
| CI remota CI 49531766137 su `843e7f7` | PASS, cinque job: Verify Linux e Windows MSVC (con `unittest discover -s scripts/tests`, 51 test, `test_desktop_version_is_one_across_manifests_locks_sbom_and_installer` ok su entrambi), riapertura degli snapshot e confronto dei byte JSONL. Il core non cambia: la CI conferma che i suoi gate restano verdi. Log `ci-49531766137.log` |

## Limiti

- La 0.2.0 non è distribuibile prima di G-REL.
- Se U-REL-02 trova un difetto, la correzione richiede un nuovo installer e,
  a scelta dell'autore, una nuova versione (0.2.1).
- L'installer di prova dell'aggiornamento `0.2.1-rc.1` esiste solo per i
  test: la prova dell'aggiornamento reale da rc.5 è di U-REL-02.

## Review

| Round | SHA | Esito |
| --- | --- | --- |
| 1 | `c62ae1a` (codice `843e7f7`) | APPROVED; R1-01 MINOR (un responsabile non chiude il P1 Windows 11) recepito nel registro P0/P1 alla chiusura |

Rapporto: `lintra-review-handoffs/U-REL-01.review-1.md` (fuori dal
repository).

## Prossima task

U-REL-02 (installer per macchina, aggiornamento e disinstallazione
conservativi su Windows 11 pulito con due account): dipendenze U-REL-01,
U-OPS-06 e U-REL-03, dopo l'integrazione di questa.

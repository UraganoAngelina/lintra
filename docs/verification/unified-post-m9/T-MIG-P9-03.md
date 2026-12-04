# T-MIG-P9-03 — Cutover release controllato UI

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1
**APPROVED** su `1336086` senza rilievi
(`lintra-review-handoffs/T-MIG-P9-03-CODEX-REVIEW.md`). Integrazione per
fast-forward di `integration` a `1336086`, senza push di branch. G-MIG-9 resta
NOT_VERIFIED. Prerequisiti
T-MIG-P9-01, T-MIG-P9-02 e T-MIG-P9-08 DONE. Branch `work/T-MIG-P9-03` da
`integration` `0bf6a40` (chiusura di P9-08), worktree
`/home/alberto/Desktop/LINTRA/lintra-p9-03`.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-03.md` («Tag/version/source SHA,
  SHA256SUMS, manifests and notices; gate umano cutover»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga P9-03, G-MIG-9, checklist
  prima del cutover);
- `MASTER_PLAN_UNIFICATO.md` (D14; §1 punti 7–8: MM9/cutover non è
  distribuzione, G-REL separato);
- ADR-MIG-001 e ADR-MIG-002 («nessun tag/release/pubblicazione arbitraria»,
  release da CI, SHA256SUMS);
- `RUNBOOK_RELEASE.md` (identità, P8-06, P9-02);
- dossier P8-02, P8-04, P8-06, P9-01, P9-02 e P9-08, `T-P16-08-qualified-archives.json`.

Il `TASK_PROMPTS/T-MIG-P9-03.md` originale non è nel kit.

## Esito

**Cutover approvato dall'autore il 4 dicembre 2026.** L'app desktop
React/Tauri `0.1.1-rc.3` (source `2edfe80`) è la GUI di riferimento; Slint
`0.1.1-rc.1` resta per il rollback fino a T-MIG-P9-04. Il tag annotato
`desktop-v0.1.1-rc.3` (oggetto `8455b0fa1cce268c1d9674a93d15069056035239`,
commit `2edfe80`) è stato creato e pushato da solo su origin, su
autorizzazione esplicita. Nessun branch pushato. G-MIG-9 resta NOT_VERIFIED:
mancano P9-04..P9-07.

## Preflight e decisioni dell'autore

- **Cosa è il cutover.** Le fonti lo separano dalla distribuzione: MM9 non
  autorizza la consegna ai colleghi (G-REL) né tag o release «arbitrari».
  `release.yml` pubblica solo la CLI e l'app desktop non ha una pipeline di
  release. Il cutover quindi fissa un candidato identificato (versione, SHA,
  tag, artefatti CI con digest, notice e manifest) e lo approva come GUI di
  riferimento, senza pubblicare binari.
- **Decisioni chieste prima di agire (4/12):**
  1. candidato: artefatti esistenti di `2edfe80`, versione `0.1.1-rc.3`
     (alla prima risposta, «usa l'ultima versione possibile», ho chiesto un
     chiarimento con le opzioni concrete);
  2. tag: annotato, con push del solo tag;
  3. artefatti conservati fuori dal repository.
- **Firma Full.** `2edfe80` ha gli stessi file di prodotto di `2baa48d`: la
  regola di T-MIG-P9-08 non stampa nulla (registrato nel manifest). Nessuna
  nuova firma necessaria.
- **Stato superato.** `INTERNAL_USE.md` dice ancora che l'installer Tauri è
  «da qualificare» e descrive Slint come GUI corrente. L'allineamento dei
  documenti è il compito di T-MIG-P9-05: qui cambia solo il runbook di
  release, con la sezione del cutover.

## Cosa cambia

- `docs/RUNBOOK_RELEASE.md`: sezione «App desktop: cutover controllato
  (T-MIG-P9-03)», con identità, artefatti, verifica, notice e validità della
  firma Full.
- `T-MIG-P9-03-evidence/`:
  - `cutover-manifest.json`: versione, tag, SHA, run CI, 8 artefatti con
    byte e SHA-256, notice e manifest della supply chain (digest dei file a
    `2edfe80`), firma Full e regola, archivi Slint di rollback, cosa non si
    afferma;
  - `SHA256SUMS` della cartella degli artefatti;
  - copie di `BUILD.json` Linux e Windows e della ricevuta dell'installer.
    La ricevuta ha fine riga CRLF: un `.gitattributes` nella cartella
    (`-text -whitespace`, come per i golden) la conserva byte per byte, così
    il suo digest resta quello di `SHA256SUMS`. Senza, `text=auto` l'avrebbe
    convertita in LF.
- Fuori dal repository (non versionati, sotto
  `/home/alberto/Desktop/LINTRA/lintra-releases/`):
  - `desktop-0.1.1-rc.3/`: eseguibili scaricati dalla Desktop 47133317441,
    installer rc.3 e ricevuta spostati da `~/Downloads`, rc.4 in
    `test-only/`, `SHA256SUMS`, manifest;
  - `legacy-slint-0.1.1-rc.1/`: copia degli archivi Slint qualificati, che
    stavano solo in `lintra/target/` (cartella di build cancellabile).
- Tag `desktop-v0.1.1-rc.3` su origin.

## Cosa NON cambia

Nessun file di prodotto, test o workflow. Nessuna rimozione di Slint, nessuna
release pubblicata, nessuna distribuzione. `INTERNAL_USE.md` e gli altri
documenti di architettura restano a P9-05.

## Verifiche

| Verifica | Esito |
|---|---|
| `sha256sum -c` dei `SHA256SUMS` interni Linux e Windows | OK |
| `BUILD.json`: `source_sha` `2edfe80…`, run 47133317441, `reproducible: true` (Linux e Windows) | OK |
| Installer rc.3 contro la ricevuta CI: `7bcead8b…`, 303.154.866 byte | OK |
| Archivi Slint contro T-P16-08: `ffc7655c…`, `ac265cc3…` | OK |
| `sha256sum -c SHA256SUMS` della cartella degli artefatti (8 file) | OK |
| Versione `0.1.1-rc.3` in `tauri.conf.json`, `package.json`, `src-tauri/Cargo.toml` a `2edfe80` | OK |
| Regola della firma Full fra `2baa48d` e `2edfe80` | output vuoto |
| CI su `2edfe80` (`gh run view`): CI 47133309429 e Desktop 47133317441 | success |
| Gate supply chain nel log del job Linux 144348652356 | `SUPPLY_CHAIN_CHECK_PASS`, `SUPPLY_CHAIN_ADVISORIES_PASS` |
| `dist` del frontend: digest con il metodo di `desktop_reproducible.py` di un build locale da checkout LF di `2edfe80` | `d6a8ef77…` = `dist_sha256` Linux della CI: l'eseguibile Linux incorpora questo frontend, con `THIRD_PARTY_NOTICES` e `OFL.md` |
| `dist` Windows | `499b6881…`, non ricostruito: un build da checkout CRLF dà `41b3cd00…`. La causa della differenza non è determinata |
| Tag: assente prima in locale e su origin; dopo il push `ls-remote` = locale (`8455b0fa…` → `2edfe80`) | OK |
| Workflow avviati dal push del tag | nessuno (`gh run list`) |
| `git diff --check`; link del dossier e del runbook su `git archive` | PASS |

## Rischi residui

- Gli artefatti esistono come file locali con digest nel repository e come
  artefatti di Actions fino al 10/12. Non c'è una release immutabile né un
  backup: la cartella `lintra-releases/` è l'unica copia durevole.
- L'installer non ha firma Authenticode (ratifica), e la build CI non è
  Windows 11 (la qualifica Windows 11 è in P8-04 e P9-02 con lo stesso
  installer).
- Il contenuto del `dist` Windows non è confrontato col sorgente. Lo coprono
  solo il gate di riproducibilità della CI e le catture Windows 11 di
  P8-04/P9-02.
- `INTERNAL_USE.md` è disallineato fino a P9-05.
- Nessuna distribuzione ai colleghi prima di G-REL.

Prossima tecnicamente disponibile dopo l'integrazione: **T-MIG-P9-04**
(rimozione di Slint in fase separata), che richiede P9-03 DONE.

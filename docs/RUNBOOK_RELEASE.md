# Runbook di release Lintra

Procedura T-P18-03, 5 novembre 2026. Contratti: ARCH §39C.4–5, piano N-19/N-23,
[ratifica DEC-RELEASE-SETUP-01 A](verification/DEC-RELEASE-SETUP-01-ratification.md).
Workflow effettivo: `.github/workflows/release.yml`; controlli: `scripts/release.py`.
L’esecuzione della procedura si registra nel dossier di verifica con SHA, URL,
esiti e digest reali. Il semplice avvio di Actions non conclude una release.

## Identità e contenuto

Il repository sorgente è `UraganoAngelina/lintra`; gli eseguibili sono pubblicati
solo dalla CI in `UraganoAngelina/lintra-binaries`, privato e con immutabilità
abilitata. I bundle dati hanno repository e ciclo di vita separati: vedere
[aggiornamento schemi](RUNBOOK_SCHEMA_UPDATE.md). Non cambiare visibilità.

Usare una versione esplicita `MAJOR.MINOR.PATCH[-prerelease]` accettata dal tooling;
per una prova usare un suffisso come `0.1.1-rc.2`. Incrementare il suffisso a ogni
nuova prova. La versione deve coincidere con Cargo.toml, la voce
first-party in Cargo.lock e la dipendenza lintra in xtask/Cargo.lock. Il tag di destinazione è `v<versione>`.
Il commit sorgente completo è registrato in BUILD.json e in `lintra --version`.
Il tag del repository binari identifica il commit di quel repository, non lo SHA
del codice Rust: per la provenienza del codice usare BUILD.json e il link al
commit sorgente nella descrizione della release.

Una release executable contiene esattamente:

- `lintra-<versione>-x86_64-unknown-linux-gnu.tar.gz`;
- `lintra-<versione>-x86_64-pc-windows-msvc.zip`;
- `SHA256SUMS`, con i due digest degli archivi.

Ogni archivio contiene esattamente il binario nativo (`lintra`/`lintra.exe`),
BUILD.json e SHA256SUMS interno. Il workflow corrente pubblica solo la CLI;
l'app desktop ha l'installer di `desktop.yml` (sezioni sotto). Il bundle incorporato
è quello operativo (`bundles/embedded`): i profili CAD e SIOC e i dati di riferimento
CAD. SYNTHETIC/v1 resta nelle sole build di collaudo (decisione D-03). La descrizione
della release riporta versione e profili dal manifest del bundle. Nessuna chiave
operativa, archivio o dato sanitario accompagna la release.

## Preparazione del commit

1. Verificare branch e working tree. Preservare le modifiche estranee; non
   pubblicare pazienti, credenziali o file di provisioning. Scrivere note di
   versione in `docs/releases/<versione>.md`, incluse limitazioni e motivo di
   eventuale ripubblicazione. Il commit sorgente linkato dalla release le conserva.
2. Aggiornare i manifest, Cargo.lock e xtask/Cargo.lock coerentemente. Nei golden che includono
   la versione software cambiare solo quel metadata, verificando che ogni altro
   valore resti identico; non rigenerare baseline normative per un bump.
3. Eseguire fmt, Clippy e test pertinenti con `--locked`, compresi i test Python
   `python3 -m unittest discover -s scripts/tests -v`. Verificare anche il workspace separato del tooling con
   `cargo fmt --manifest-path xtask/Cargo.toml -- --check`,
   `cargo clippy --manifest-path xtask/Cargo.toml --all-targets --locked -- -D warnings`
   e `cargo test --manifest-path xtask/Cargo.toml --locked`. Registrare gli esiti.
4. Commit/push sul branch concordato `work/p1-foundations`. Salvare lo SHA esatto
   con `git rev-parse HEAD`. Avviare la CI nativa sullo stesso branch:

   ```sh
   gh workflow run ci.yml --repo UraganoAngelina/lintra --ref work/p1-foundations
   ```

5. Annotare la run restituita e leggerla con `gh run view <run-id> --repo
   UraganoAngelina/lintra --json status,conclusion,headSha,jobs,url`. Rispettare
   AGENTS.md: letture distanziate almeno 60 secondi, non più di tre ordinarie per run;
   diagnosi e lettura finale necessarie restano autorizzate. Richiedere
   completed/success sullo SHA preparato e tutti i job richiesti positivi.
   Il packaging UI opzionale può risultare skipped senza qualificare nuovi asset UI.

## Avvio della pubblicazione

Il secret sorgente `LINTRA_RELEASE_TOKEN` è un PAT dedicato al solo repository
binari, Contents write/Metadata read, scadenza 90 giorni. Lo configura il proprietario
in GitHub. Non copiarlo da credenziali locali, non stamparlo e non passarlo alle
build. `GITHUB_TOKEN` legge il gate del sorgente; il PAT serve negli step di
preflight/pubblicazione. Credenziale scaduta o non disponibile è un gate tecnico,
non autorizza un token alternativo o l’allargamento dei permessi.

Dopo il gate positivo e prima di nuovi push sul branch, avviare:

```sh
gh workflow run release.yml --repo UraganoAngelina/lintra \
  --ref work/p1-foundations -f version=0.1.1-rc.2
```

Sostituire la versione per la release effettiva; non ripetere questo esempio se
rc.2 è già riservata. Annotare subito la run e controllare il suo headSha. La
procedura Python rifiuta esecuzioni fuori Actions del repository sorgente e
versioni diverse dal package. Non simulare variabili Actions sul computer locale.
Il preflight richiede l’ultima CI sullo SHA esatto completed/success: una run
più recente fallita o pendente non viene nascosta da un successo precedente.

La CI verifica che tag e release, inclusi draft, non esistano. Costruisce Linux
su ubuntu-24.04 GNU e Windows su windows-2025 MSVC; applica i controlli nativi,
CRT statico Windows, allowlist dipendenze e due build riproducibili per target.
BUILD.json conserva toolchain, immagine runner, baseline glibc effettiva, SHA,
versione e digest. Linux non promette compatibilità con ogni glibc; Windows non
ha firma Authenticode, secondo ratifica. Non usare una build Arch come release.

## Pubblicazione e comportamento in caso di errore

Il publisher controlla di nuovo gate, versione e due archivi. Riserva atomicamente
il tag nel repository binari, crea un draft, carica tre asset e confronta nome,
dimensione, digest SHA256 e stato uploaded restituiti dal server. Controlla
l’inventario completo prima di pubblicare; dopo draft=false richiede
immutable=true e verifica nuovamente gli asset. Concurrency impedisce release
workflow simultanei; non cancellare un run in pubblicazione per avviarne un altro.

Un timeout o errore dopo una scrittura può avere lasciato tag, draft o release.
Prima di qualsiasi retry leggere lo stato remoto: non dedurre assenza da un
403, timeout o errore di rete. Una versione riservata non si riusa. Conservare
run/log/stato per diagnosi e correggere il problema in un nuovo commit e una
nuova versione, con una nota esplicativa. Non eliminare tag/draft per liberare il
nome; non modificare asset o rendere mutabile una release pubblicata. Se il
fallimento precede qualsiasi scrittura e l’assenza è realmente verificata, si
può riavviare la prova sullo stesso SHA/versione. Il publisher non esegue retry
automatici delle scritture ambigue né resume dei draft.

Una ripubblicazione anche di contenuto equivalente richiede una nuova versione
e note nel commit sorgente che identifichino precedente versione e motivo.
Un rollback operativo seleziona una precedente release verificata in una nuova
cartella, mantenendo identità e bundle dati espliciti. Non implica compatibilità
dello storage né autorizza una migrazione dello storico o sostituzione di chiavi.

## Verifica degli asset pubblicati

Richiedere tutti i job della release completed/success, headSha esatto,
repository privato, release non draft, tag corretto e immutable=true.
Scaricare in una directory nuova, senza sovrascrivere file preesistenti:

```sh
gh api repos/UraganoAngelina/lintra-binaries/releases/tags/v0.1.1-rc.2
mkdir /tmp/lintra-release-rc2-review
gh release download v0.1.1-rc.2 --repo UraganoAngelina/lintra-binaries \
  --dir /tmp/lintra-release-rc2-review
```

Controllare che l’inventario sia esattamente i tre asset sopra descritti. Per
ciascuno confrontare dimensione e SHA256 locale con size/digest/stato uploaded
nell’API. Confrontare SHA256SUMS esterno con i due archivi; su Linux eseguire
`sha256sum --check SHA256SUMS` dalla directory di download. Su Windows usare
`Get-FileHash -Algorithm SHA256` e confrontare i due digest. Il solo hash non è
una firma indipendente: usare repository e run autorizzati per la provenienza.

Prima di estrarre, importare `scripts/release.py` dal checkout sorgente verificato
e chiamare `inspect_archive(path, versione, sha_sorgente, target)` su entrambi gli
archivi. L’inspector rifiuta inventari inattesi, duplicati, link, dimensioni
anomale, identità o checksum diversi; restituisce BUILD.json verificato.
Richiedere anche reproducible=true e artifact_verified=true in entrambi gli audit.
Estrarre soltanto il binario già verificato in una cartella isolata, eseguire
`--version` sul proprio OS e confrontare versione/SHA. Un binario Windows non
eseguito su Linux resta qualificato dalla build/gate Windows, senza dichiarare
uno smoke locale inesistente.

Conservare nel dossier task: URL/SHA CI e release, metadati API senza segreti,
inventario/digest/dimensioni, audit degli archivi e output di --version. Non
versionare gli archivi. DONE richiede questi esiti effettivi, non solo test con
API simulate. La prova non chiude policy reali, normative CAD o milestone M9.

## App desktop: riproducibilità, checksum e provenienza (T-MIG-P8-06)

Il workflow sopra pubblica solo la CLI. L'app desktop React/Tauri non ha
ancora una release (G-REL); fino ad allora i suoi eseguibili esistono solo come
artefatti di `desktop.yml`, con questa policy:

- **Cosa si afferma.** Per lo stesso SHA, la stessa toolchain e la stessa
  immagine del runner, una build pulita dell'eseguibile (`lintra-desktop` su
  Linux GNU, `lintra-desktop.exe` su Windows MSVC) è identica byte per byte a
  quella del job. Lo prova a ogni run `scripts/desktop_reproducible.py`:
  ricompila il frontend (stesso `dist/`) e l'eseguibile da una cartella target
  vuota e confronta i byte. Una differenza fa fallire il job con lunghezze e
  primo offset; non si normalizza nulla. Lo script vuole un checkout senza
  modifiche né file nuovi, prima e dopo la build: in locale serve prima un commit.
- **Come.** Checkout, cargo, rustup e cartella target sono rimappati su alias
  fissi (`/lintra`, `/cargo`, `/rustup`, `/lintra-build`); su Windows il link
  usa `/Brepro` al posto della data nel PE. Il verifier di P8-03 resta il gate
  dei path host su Linux.
- **Checksum e provenienza.** L'artefatto `lintra-desktop-<os>-<sha>` contiene
  solo l'eseguibile confrontato, `BUILD.json` (SHA sorgente, target, digest
  dell'eseguibile e di `dist/`, rustc/cargo/node, run e immagine del runner) e
  `SHA256SUMS`. Gli artefatti di Actions scadono in 7 giorni e non sono una
  release immutabile.
- **Cosa non si afferma.** Riproducibilità fra runner, toolchain o host
  diversi; installer NSIS e redistributable WebView2 identici byte per byte
  (sono identificati dai digest nella ricevuta di T-MIG-P8-04, e l'installer
  ricompila l'eseguibile senza questi flag); build personali CachyOS uguali a
  quelle della CI.

## App desktop: rollback e coesistenza con Slint (T-MIG-P9-02)

Questa sezione descrive la coesistenza fino a T-MIG-P9-04. Da quella task il
sorgente `ui/`, il suo packaging e le sue workflow non sono più nel
repository: il rollback verso Slint usa solo la release legacy archiviata (vedi
«Slint archiviato» più sotto).

- **Coesistenza.** L'app Slint è un archivio portabile versionato,
  `lintra-ui-<versione>-<target>`. L'app React/Tauri si installa con NSIS
  `perMachine` su Windows 11 e su CachyOS è una build personale. Le due app non
  condividono file:
  - Tauri usa `%LOCALAPPDATA%\Lintra` (configurazione e profilo WebView2) e
    su Linux le cartelle XDG di `it.lintra.desktop`;
  - Slint non salva impostazioni e usa solo uno spool temporaneo privato.

  Si possono avere aperte entrambe sullo stesso account.
- **Rollback verso Slint.** Release legacy qualificata: `lintra-ui 0.1.1-rc.1`,
  sorgente `aa7be4f`, CI 41036453232. Archivi e digest sono in
  [T-P16-08-qualified-archives.json](verification/T-P16-08-qualified-archives.json).
  1. Verificare il digest dell'archivio contro quel file prima di estrarlo.
  2. Estrarre in una cartella nuova.
  3. Controllare `SHA256SUMS` interno e `BUILD.json`.
  4. `lintra-ui --version` deve indicare la stessa versione e lo stesso commit.

  L'app Tauri può restare installata: la disinstallazione conserva comunque
  i dati dell'account (ADR-MIG-002). Limite: Slint offre solo l'analisi
  LocalOnly. Le analisi Full si fanno con la CLI (`lintra validate-flow`)
  finché si resta sul legacy.
- **Rollback dell'app Tauri a una versione precedente.** L'installer ha
  `allowDowngrades: false`: un installer più vecchio non sostituisce quello
  installato. In T-MIG-P9-02, rc.3 lanciato con `/S` sopra rc.4 è uscito con
  codice 2 senza cambiare versione né eseguibile.
  Procedura:
  1. disinstallare la versione corrente da amministratore (`uninstall.exe`):
     dati e profili degli account restano;
  2. installare l'installer precedente, dopo averne verificato il digest
     contro la sua ricevuta CI;
  3. aprire l'app e controllare che configurazione e budget dell'account siano
     quelli di prima.

  L'app desktop non ha ancora un database: il rollback non tocca formati
  persistenti. Quando ci sarà storage persistente, servirà una prova di
  compatibilità propria (BACKUP-B, U-OPS-06/08).
- **Cosa non si afferma.** Compatibilità di storage o storico fra versioni;
  rollback dopo la rimozione di Slint (T-MIG-P9-04), che userà solo la release
  legacy archiviata; versioni Slint diverse da `0.1.1-rc.1`.

## App desktop: cutover controllato (T-MIG-P9-03)

Da questo cutover la GUI di riferimento del progetto è l'app desktop
React/Tauri. Slint è stato poi rimosso in T-MIG-P9-04: per il rollback resta
la release legacy archiviata (sezione successiva). Il cutover non è una distribuzione ai
colleghi: quella richiede G-REL.

- **Identità.** Versione `0.1.1-rc.3`, source SHA
  `2edfe801ff42b017576cebf57bcffb06daf0bdb5`, tag annotato
  `desktop-v0.1.1-rc.3`. CI 47133309429 e Desktop 47133317441, con installer,
  entrambe success su quello SHA.
- **Artefatti.** Installer Windows 11 `Lintra_0.1.1-rc.3_x64-setup.exe`
  (`7bcead8b…`), eseguibili CI Linux e Windows con `BUILD.json` e
  `SHA256SUMS`. Elenco completo e digest nel
  [manifest](verification/unified-post-m9/T-MIG-P9-03-evidence/cutover-manifest.json)
  e in [SHA256SUMS](verification/unified-post-m9/T-MIG-P9-03-evidence/SHA256SUMS).
  Non sono una release pubblicata: gli artefatti di Actions scadono, quindi
  la copia di lavoro sta fuori dal repository in
  `lintra-releases/desktop-0.1.1-rc.3/`, accanto agli archivi Slint di
  rollback in `lintra-releases/legacy-slint-0.1.1-rc.1/`.
- **Verifica prima dell'uso.** Dalla cartella degli artefatti,
  `sha256sum -c SHA256SUMS`; poi, per ogni eseguibile CI, il `SHA256SUMS`
  interno e il `source_sha` di `BUILD.json`. L'installer si confronta con
  `installer-receipt.json`. Su Windows usare `Get-FileHash -Algorithm SHA256`.
- **Notice e manifest.** SBOM, `THIRD_PARTY_NOTICES`, `OFL.md`, provenienza
  degli asset ed eccezioni della supply chain sono quelli di `2edfe80`
  (digest nel manifest). Sullo stesso SHA i gate `supply_chain.py check` e
  `advisories` sono passati. Il testo delle licenze è incluso nell'app
  (Informazioni).
- **Firma Full.** Vale per questo cutover perché la regola di T-MIG-P9-08
  non stampa nulla fra `2baa48d` e `2edfe80`. Un nuovo cutover con file di
  prodotto diversi richiede un nuovo report Full, una nuova firma e una nuova
  versione.

## Collaudo

Prima prova della catena: [T-P15-05](verification/T-P15-05-executable-release.md),
release privata rc.1, immutabile e verificata. Collaudo di questo runbook con nuova
versione: [T-P18-03](verification/T-P18-03-release-runbook.md),
[note rc.2](releases/0.1.1-rc.2.md). Consultare il dossier per lo stato reale;
questo documento non anticipa l’esito della nuova pubblicazione.

## Slint archiviato (T-MIG-P9-04)

Dopo il cutover, Slint non è più nel grafo dei prodotti: niente crate `ui/`,
spike `spikes/ui-prototype`, workflow `ui-package.yml`, `ui-results.yml` e
`ui-spike.yml`, prodotto `ui` in `release.py` e `cargo xtask`, job di
confronto dei pixel Slint in `ci.yml`. `scripts/check_workspace.py` (in CI)
fallisce se un pacchetto Slint ricompare nel grafo del core o nel lock
dell'app desktop.

- **Sorgente.** Due tag annotati su origin:
  - `ui-v0.1.1-rc.1` → `aa7be4f`, il sorgente della release legacy
    qualificata (T-P16-08);
  - `slint-legacy-final` → `1ae43d6`, l'ultimo `integration` con Slint
    (chiusura di T-MIG-P9-03).

  Per ricostruire o consultare: `git fetch origin tag slint-legacy-final`,
  poi `git worktree add <cartella> slint-legacy-final`.
- **Binari.** Gli archivi qualificati `lintra-ui 0.1.1-rc.1` sono in
  `lintra-releases/legacy-slint-0.1.1-rc.1/`, con i digest di
  [T-P16-08-qualified-archives.json](verification/T-P16-08-qualified-archives.json).
  La procedura di rollback è quella della sezione su coesistenza e rollback.
- **Font e token.** I font IBM Plex e `OFL.md` dell'app desktop sono copie
  dei file Slint: `assets-provenance.json` ne indica l'origine nel tag
  (`slint-legacy-final:ui/ui/fonts/…`) con gli stessi SHA-256.

## App desktop: candidato finale dopo il cleanup (T-MIG-P9-06)

Il candidato rc.3 del cutover è stato costruito prima della rimozione di
Slint. Il candidato finale ha una nuova versione e uno SHA che contiene il
cleanup; le suite sono rieseguite su quello SHA. Non è una distribuzione ai
colleghi: quella richiede G-REL.

- **Identità.** App desktop `0.1.1-rc.5`, source SHA
  `39c1ffa049e413dccdc2e1aac257fd0d0a34a09c` (branch `work/T-MIG-P9-06`),
  nessun tag. Il core resta `0.1.1-rc.3`: `validator_version` e golden non
  cambiano. CI 47354773784 e Desktop 47354781681, con installer, entrambe
  success su quello SHA.
- **Artefatti.** Installer `Lintra_0.1.1-rc.5_x64-setup.exe` (`d388ce9f…`,
  exe installato `88cd0e23…`), eseguibili CI Linux e Windows con
  `BUILD.json`. L'installer `rc.6` serve solo al test di aggiornamento della
  CI. Copia di lavoro in `lintra-releases/desktop-0.1.1-rc.5/`; digest e
  provenienza nel
  [manifest](verification/unified-post-m9/T-MIG-P9-06-evidence/release-manifest.json).
  Verifica come per il cutover: `sha256sum -c SHA256SUMS` nella cartella,
  poi `SHA256SUMS` interni, `source_sha` di `BUILD.json` e ricevuta
  dell'installer.
- **Aggiornamento da rc.3.** Provato su Windows 11 (VM): l'installer rc.5
  aggiorna la rc.3 e conserva i dati dell'account. Il downgrade diretto resta
  rifiutato (`allow_downgrades: false`): per tornare alla rc.3 disinstallare
  e reinstallare, come in T-MIG-P9-02.
- **Firma Full.** La regola di T-MIG-P9-08 non è vuota fra `2baa48d` e
  questo SHA: build, CI, lock del workspace, script, versione e i file Slint
  rimossi, nessun sorgente di prodotto. Su decisione dell'autore (4/12) la
  firma è riusata con una nuova esecuzione Full su questo SHA (scorecard
  nativa Linux e test Full MSVC della CI). Elenco dei percorsi nel manifest.

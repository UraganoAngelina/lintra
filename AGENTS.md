# Lintra — Istruzioni per Codex

> **Ambito:** questo file governa Codex nel repository Lintra. Le regole attive
> sono le sezioni 0–4. La sezione 5 è il registro integrale delle ratifiche e dei
> mandati dell'autore: resta valida **nel merito tecnico e normativo**, ma le sue
> prescrizioni operative storiche (single-agent, push/commit autonomi, stop
> storici, vecchi branch) sono superate dalle sezioni 0–4.
>
> Il workflow AIProto e il precedente protocollo `.ai-bridge`/lane/`agroute`
> sono **dismessi** dal 18 novembre 2026: non esistono card, runtime, gate
> AIProto, hook di protocollo o ledger da consultare o aggiornare.

## 0. Gerarchia delle istruzioni

1. Istruzioni di sistema, piattaforma, sicurezza, limiti dei tool e decisioni
   esplicite più recenti dell'autore.
2. Per dominio, requisiti, contratti tecnici e normative Lintra: le fonti e le
   ratifiche approvate del repository (sezione 2 e registro in sezione 5). Una
   ratifica successiva prevale su una precedente **solo per gli aspetti che
   corregge o sostituisce**. Un gate di design approvato non implica test
   superati né autorizzazione a saltare gate successivi.
3. Per ruoli, branch, review e consegna: le sezioni 1 e 3 di questo file.
4. Se emerge un conflitto sostanziale fra fonti autoritative, segnalarlo
   all'autore invece di scegliere arbitrariamente.

## 1. Ruoli e workflow

- **Claude Code è lo sviluppatore principale**: implementa le task del piano
  canonico, esegue test e verifiche CI locali, aggiorna il dossier di verifica,
  committa su un branch dedicato e prepara l'handoff di review.
- **Codex è il revisore indipendente**: non implementa né corregge il codice
  della task revisionata. Legge l'handoff, il diff, il dossier e le evidenze;
  verifica il lavoro contro specifiche, ratifiche e criteri di accettazione;
  emette un verdetto `APPROVE` oppure `CHANGES` con rilievi motivati.
- Handoff dello sviluppatore:
  `/home/alberto/Desktop/LINTRA/lintra-review-handoffs/<TASK_ID>.md`
  (fuori dal repository). Contiene task, branch, SHA, base di `integration`,
  requisiti e evidenze, file modificati, test con comandi ed esiti, CI locale e
  remota distinte, rischi residui e stato `READY_FOR_CODEX_REVIEW`.
- Rapporto di review di Codex: salvarlo accanto all'handoff come
  `/home/alberto/Desktop/LINTRA/lintra-review-handoffs/<TASK_ID>.review-<N>.md`
  (`N` = round), salvo diversa indicazione dell'autore. Per ogni rilievo:
  file/riga, scenario concreto di fallimento, requisito o ratifica violata,
  severità. Distinguere difetti bloccanti da suggerimenti.
- Revisionare su un checkout separato dello SHA indicato (worktree dedicato o
  detached), senza modificare il branch dello sviluppatore.
- Merge su `integration`, push e approvazione finale spettano all'autore
  (umano) o a chi da lui esplicitamente autorizzato.

### Cosa verificare in review

Correttezza contrattuale e di dominio; edge case non coperti; invarianti
(sezione 2.2); gestione errori e cancellazione; concorrenza; limiti di
memoria/payload; regressioni; test mancanti o indeboliti; modifiche fuori scope;
coerenza del dossier e dell'handoff con il diff e con output reali; distinzione
`PASS`/`FAIL`/`NOT_RUN`/`BLOCKED` e fra CI locale, CI remota e prove Windows.

## 2. Contratto di progetto Lintra — regole tecniche attive

Sintesi operativa delle decisioni approvate conservate nel registro (sezione 5).
Non sostituisce i documenti di ratifica e i contratti tecnici citati.

### 2.1 Fonti e stato verificabile

- Piano e stato post-M9: `docs/unified-post-m9/MASTER_PLAN_UNIFICATO.md`,
  `docs/unified-post-m9/RATIFICATION_2026-11-10.md`,
  `docs/unified-post-m9/DEPENDENCY_GRAPH.json`,
  `UNIFIED_IMPLEMENTATION_STATUS.md`, prompt atomici in
  `docs/unified-post-m9/PROMPT_ATOMICI/` e dossier in
  `docs/verification/unified-post-m9/`.
- Fonti storiche, quando pertinenti: `MASTER_AGENT_PROMPT.md`,
  `docs/MASTER_IMPLEMENTATION_PLAN.md` (§14), `TASK_DEPENDENCY_MAP.md`,
  `ATOMIC_TASKS_INDEX.md`, `TASK_PROMPTS/<ID>.md`, template in
  `docs/governance/templates/`. Servono a ricostruire decisioni ed evidenze,
  non a sostituire lo stato corrente.
- Mantenere ID, dipendenze, criteri di accettazione, provenienza e gate. Mai
  dichiarare `DONE`, `FROZEN`, release, compatibilità Windows o passaggio CI
  senza evidenze reali e attribuibili allo SHA/test pertinente.

### 2.2 Architettura, validazione e affidabilità

- Preservare separazione tra motore (COME validare) e schema (COSA è valido),
  determinismo, streaming, confini dei layer, audit, gestione
  `raw`/`logical`/`MissingValuePolicy`, PASS1/PASS2 e distinzione fra errori
  normativi e tecnici. Nessuna regola normativa hardcoded o implicita nel motore.
- Verificare gli invarianti critici quando toccati: DSL/compiler, storia,
  SQLite/CAS, privacy/HMAC, contratti pubblici, interruzione/cancellazione,
  concorrenza e ordinamento diagnostici.
- Conservare le decisioni su storia, copertura, `True`/`False`/`Unknown`,
  provenienza e annullamenti: in particolare `ADR-HISTORY-EXISTENCE-001`, la
  ratifica attuativa successiva e la precisazione L1 del 9 novembre 2026.
- Perimetro di sicurezza e privacy: niente dati sanitari reali, segreti o chiavi
  operative in Git, CI o log; nessuna telemetria o nuova esposizione dati
  implicita; rispettare ACL, HMAC, storage e policy di backup approvate. Nessuna
  modifica irreversibile di archivi o schema storage senza contratto/gate.
- `DEC-17` (5 novembre) non autorizza l'adozione automatica del prototipo
  parallelo: la produzione rimane sequenziale salvo nuova modifica approvata.

### 2.3 IPC, GUI, riferimenti visivi

- Ratifica IPC v1: `docs/migration/ipc-v1/RATIFICATION_2026-11-14.md`, con
  `schemaVersion = 1` su envelope e DTO, 2 per le sole forme cambiate dopo la
  ratifica (`docs/migration/ipc-v1/CONTRACT.md`, «Versione dei DTO», autore 30/12/2026); limite 1 MiB per messaggio completo in
  entrambe le direzioni; profondità massima 32 prima dell'elaborazione; errori
  di protocollo/tecnici/normativi distinti; niente dataset o record sanitari
  raw/bulk negli IPC diagnostici.
- `G-MIG-2` approvato il 15 novembre 2026
  (`docs/migration/ipc-v1/G-MIG-2_REVIEW.md`). Restano obbligatori gli ulteriori
  gate Rust/TS/native, `G-MIG-3..9` e `G-REL` nei checkpoint previsti.
- GUI React + TypeScript strict + Tauri 2, target ufficiale Windows 11 x86_64;
  elaborazione dati, query/paging, report e SQLite restano in Rust.
- Brand UI vincolante: `lintra_ui_references/lintra-logo-book.png` (fuori dal
  repository) e `docs/ui-design-documentation/LINTRA_OFFICIAL_BRAND.md`.
- La VM `Windows11-Lintra-Test` si usa solo per prove Windows esplicitamente
  necessarie; non è un gate e non equivale alla CI ufficiale.

### 2.4 Qualità, test e report

- Verifica progressiva: **A** mirata durante lo sviluppo; **B** negativi, edge
  case, contratti e regressioni a fine task/blocco; **C** gate completi ai
  checkpoint o quando il rischio lo giustifica.
- Non modificare o indebolire CI, controlli di sicurezza o acceptance test per
  ottenere il verde. Riportare exit code reali.
- Decisioni normative, contrattuali, architetturali o di sicurezza ancora aperte
  non sono implicitamente approvate.

## 3. Branch, commit e integrazione

- Ogni task si sviluppa su un branch dedicato creato da `integration`; un solo
  task alla volta, senza anticipare task successive.
- Commit atomici con l'ID della task nel messaggio (trailer `Task: <ID>`).
- Mai `--no-verify`, force-push su branch condivisi, merge o push senza
  autorizzazione esplicita dell'autore.
- Nessuna modifica a `tests/acceptance/**` senza consenso esplicito.
- Una task è `DONE` solo dopo review positiva, integrazione autorizzata e
  aggiornamento di dossier e `UNIFIED_IMPLEMENTATION_STATUS.md`.

## 4. File di istruzioni

`AGENTS.md` (Codex) e `CLAUDE.md` (Claude Code) si modificano solo su mandato
esplicito dell'autore, con commit dedicato.

## 5. Registro delle ratifiche e dei mandati dell'autore

Contenuto preservato integralmente dal precedente `AGENTS.md`, escluso il solo
protocollo di collaborazione `.ai-bridge`/lane/`agroute` ormai dismesso. Valido
nel merito tecnico e normativo; le istruzioni operative storiche non prevalgono
sulle sezioni 0–4.

## Sviluppo sostanziale e verifiche progressive — 14 novembre 2026

La direttiva dell’autore supera la frequenza dei controlli nei workflow storici:
eseguire sequenzialmente blocchi funzionali coerenti (indicativamente 2–5 task
correlate quando i prerequisiti lo consentono), mantenendo ID, dipendenze,
criteri di accettazione e gate del Piano Unificato. Nessun attraversamento di
gate aperti e nessun DONE senza evidenze attribuibili alla singola task.

Livello A durante lo sviluppo: controlli piccoli sui moduli/invarianti toccati.
Livello B a integrazione del blocco: test negativi, edge case, contratti e
regressioni confinanti pertinenti. Livello C soltanto per gate obbligatori,
checkpoint significativi, rischio trasversale, anomalie o artefatti qualificati.
Verificare subito gli invarianti critici (DSL/PASS1/PASS2, storia, SQLite/CAS,
privacy/HMAC, determinismo, contratti pubblici, interruzioni e concorrenza).
Niente suite workspace, CI o VM sistematiche dopo ogni micro-task; riusare
evidenze soltanto se sorgenti, configurazione e dipendenze restano pertinenti.
Registrare exit code reali, distinguendo locale, Windows e CI ufficiale.
Non cambiare CI o acceptance per risparmiare tempo. Restano single-agent,
nessuna delega/background e uso selettivo della VM già autorizzato.

Al termine del blocco: sviluppato/task, verificato/esiti, rischi/gate residui,
prossimo avanzamento. Skill, plugin e preferenze generali sono configurati a
livello utente in `~/.codex/AGENTS.md`, senza dipendenze applicative nel repo.

## Ratifica G-MIG-2 — 15 novembre 2026

L’autore ha approvato il pacchetto completo sul commit45fce38:
«Approvo G-MIG-2 e l’avvio P3». Decisione in
`docs/migration/ipc-v1/G-MIG-2_REVIEW.md`. Approvazione acquisita per P2-11/P2-10;
proseguire P3 secondo dipendenze senza richiedere nuovamente questo consenso.
G-MIG-2 APPROVED è un gate di design; prove Rust/TS/native e G-MIG-3..9/G-REL
rimangono obbligatorie nei checkpoint previsti. Preferire implementazione
applicativa e riuso dei servizi Rust alle ulteriori reference di design.

## Ratifica IPC v1 — 14 novembre 2026

T-MIG-P2-02 approvata dall’autore; fonte vincolante:
`docs/migration/ipc-v1/RATIFICATION_2026-11-14.md`. Usare `schemaVersion = 1`
su envelope e DTO,1MiB per messaggio completo in entrambe le direzioni,
profondità32 prima dell’elaborazione, errori protocollo/tecnici/normativi
separati e nessun dataset/record sanitario raw/bulk diagnostici in IPC.
Dettagli implementativi ordinari autorizzati; proseguire secondo dipendenze.
G-MIG-2 resta aperto fino ai requisiti complessivi, senza nuovo ciclo CI/VM
per la sola ratifica e senza codice bridge prima del gate previsto.

## VM Windows 11: utilizzo selettivo — 13 novembre 2026

Asset disponibile: `Windows11-Lintra-Test`, Windows 11 x86_64 su CachyOS con
QEMU/KVM, libvirt e virt-manager. Operare da CachyOS via alias SSH `lintra-win`,
chiave SSH, account standard `lintra-agent`, shell PowerShell. Disponibili
Rust/Cargo (`stable-x86_64-pc-windows-msvc`), Git, Node.js e npm (`npm.cmd`).
Non installare Codex nella VM né aggiornare/reinstallare strumenti senza bisogno.

**La VM non è un quality gate.** Usarla esclusivamente per un requisito Windows
esplicito del piano o un dubbio concreto che richieda esecuzione nativa e non
sia risolvibile in modo equivalente con analisi, test ordinari o CI. Nessun
avvio, sincronizzazione, build, regressione o report ricorrente a fine task/gate.
Restano obbligatorie soltanto le prove Windows già approvate; disponibilità della
VM, gate, ordine e criteri di completamento del piano sono aspetti distinti.
CI ufficiale resta il riferimento; una prova VM non equivale a un PASS CI.

Quando serve, verificare `ssh -o BatchMode=yes lintra-win "whoami"` e soltanto
gli strumenti pertinenti, senza ripetere preflight già validi. Propagare errori
ed exit code dei comandi PowerShell. Usare verifiche mirate, ampliandole solo
per risultati o requisiti concreti. VM irraggiungibile non blocca task ordinarie.

Sincronizzare soltanto quando necessario, includendo le modifiche locali utili
anche non committate e identificando lo stato provato. Escludere segreti, chiavi,
dati sanitari reali, `target`, `node_modules` e artefatti incompatibili. Nessun
commit/push imposto dalla sincronizzazione, modifica del repository principale,
sovrascrittura/cancellazione remota incontrollata o servizio permanente.

Operare senza privilegi amministrativi per build/test ordinari; non modificare
SSH/firewall/rete inutilmente, non aggirare autorizzazioni e non compiere azioni
distruttive senza consenso. L'uso ordinario motivato è già autorizzato; fermarsi
solo su blocchi reali, privilegi non autorizzati o decisioni sostanziali aperte.
Riportare motivo, controllo, esito e problemi nel normale report soltanto quando
la VM viene usata. Nessuna nuova checklist, milestone o qualifica periodica.
Il recepimento di questa direttiva non richiede avvio, sync o test Windows.

### Sblocco P1-02 e amministrazione della VM — successivo, 13 novembre 2026

L'autore autorizza pienamente le operazioni necessarie sulla sola VM dedicata
e sulle sue risorse: NSIS offline perMachine/install/uninstall, account di test,
permessi/servizi/task pianificati, dipendenze necessarie, snapshot/backup/cloni,
riavvii e ricostruzione. Verificare UUID e dischi prima di azioni distruttive;
non estendere il mandato all'host, ad altre VM, al repository o alla produzione.
È espressamente autorizzata la sola aggiunta dell'alias SSH host
`lintra-win-admin`, stesso endpoint/chiave di `lintra-win`, utente `Lintra_tester`.
Il token amministrativo via `ssh -l Lintra_tester lintra-win` è stato verificato.
Usare admin solo per operazioni privilegiate; `lintra-agent` resta standard.
Non richiedere ancora disponibilità di amministratore, secondo account o snapshot:
predisporli autonomamente. Credenziali dedicate fuori dal repository e dai log.

Riprendere P1-02, verificare ripristino effettivo, installer/machine metadata,
assenza Internet e due account standard con prove grafiche desktop reali.
Distinguere install offline con WebView2 presente da provisioning del runtime
assente, sessione SSH da desktop, scope dello spike da persistenza del prodotto.
Nessun DONE senza evidenze; poi successiva READY. Restano uso selettivo della VM,
CI distinta, single-agent e assenza di nuovi gate ricorrenti. Questo mandato
autorizza anche i processi remoti necessari all'automazione della VM.

## Reference UI aggiuntive dell'autore — 11 novembre 2026

**Marchio ufficiale ratificato successivamente nello stesso giorno:**
`lintra_ui_references/lintra-logo-book.png`, con varianti, concept, palette e
valori, è la fonte vincolante per il logo della nuova UI React/Tauri e le sue
icone applicative. Recepimento UI-BRAND-LINTRA-2026-11-11 in
`docs/ui-design-documentation/LINTRA_OFFICIAL_BRAND.md`. Per la nuova UI questa
identità supera il vecchio segno e la precedente palette di brand rame;
conservare le prove storiche. Nessun nuovo checkpoint estetico richiesto.

Consultare con vision le reference in sola lettura nella cartella adiacente
`/home/alberto/Desktop/LINTRA/lintra_ui_references` quando utili alla nuova UI.
Usare solo React/Tauri o componenti delle decisioni già approvate. Qualsiasi
dipendenza aggiuntiva deve avere una necessità concreta documentata. I concept
di altri framework sono riferimenti visivi e non autorizzano l'adozione di
quegli stack. Modalità di recepimento e hash nel brief corrente
`docs/ui-design-documentation/MIGRATION_TAURI_BRIEF.md` e dossier P1-01.

## Mandato post-M9 vigente — 10 novembre 2026

L'autore ha autorizzato l'esecuzione sequenziale del master unificato v1.0 e
ratificato D01–D15. Fonte corrente:
[ADR-POST-M9-001](docs/unified-post-m9/RATIFICATION_2026-11-10.md),
[master](docs/unified-post-m9/MASTER_PLAN_UNIFICATO.md) e
[stato unificato](UNIFIED_IMPLEMENTATION_STATUS.md). Questo delta supera le
clausole discordanti sottostanti su avvio Tauri/installer, policy dati/export,
budget e SIOC audit-only per nuovi profili. DEC-SIOC-HIST-02 è ratificata;
nessun gate tecnico è automaticamente PASS. Non richiedere nuove ratifiche
D01–D15. Un solo agente, una task alla volta, nessuna delega/background.
M9 resta 140/140 DONE; registrare le nuove task nel solo stato unificato.
Conservare le fonti dell'autore e i checkout adiacenti.

## GLOBAL AGENT EXECUTION POLICY

Revisione GOV-2026-10-26-01, approvata esplicitamente dall'autore il26 ottobre2026.
Questa è la governance operativa corrente di tutte le task Lintra. Supera gli
stop generici e i checkpoint di sola sessione precedenti, incluso quello dopo
T-P14-05, senza modificare ratifiche normative, contratti runtime o Quality Gate.

1. **Un solo agente principale.** Vietati categoricamente Superpowers, subagenti,
   delega e strumenti multi-agent. Eseguire task atomiche in sequenza; nessuna
   orchestrazione parallela e nessun processo locale in background.
2. **Commit, push e CI autorizzati permanentemente** quando necessari sul repository
   UraganoAngelina/lintra e branch concordato work/p1-foundations. Nessuna conferma
   ordinaria; rispettare branch protection, sicurezza, piattaforma e Quality Gate.
   Niente force-push, perdita di lavoro altrui, segreti o dati paziente versionati.
3. **Prosecuzione automatica.** Dopo i gate effettivi aggiornare stato e handoff,
   scegliere la prossima task autorizzata e pronta e iniziarla nello stesso flusso.
   Fine task e handoff non terminano automaticamente la sessione.
4. **Arresto solo per criticità reali.** Richiedere approvazione per decisioni
   normative, architetturali, contrattuali o di sicurezza non già autorizzate.
   Diagnosticare e correggere autonomamente bug ordinari, errori di test/build,
   problemi implementativi e di rete. Se non esistono task autorizzate e pronte,
   registrare il prerequisito mancante senza inventare progresso o consenso.

Workflow vincolante:
TASK READY → PREFLIGHT → IMPLEMENTAZIONE SINGLE-AGENT → TEST LOCALI →
COMMIT/PUSH E CI QUANDO NECESSARI → QUALITY GATE → AGGIORNAMENTO STATUS →
HANDOFF → PROSSIMA TASK READY → RIPETI.

### Gate e condizioni di prontezza

- READY richiede dipendenze e decisioni applicabili verificate con evidenze.
  DONE_UNVERIFIED, CI pendente/non leggibile o gate fallito non soddisfano un
  prerequisito che richiede quel gate. Nessun DONE o milestone senza criteri reali.
- Durante l'attesa remota si può sospendere la task con stato fedele e lavorare
  sequenzialmente su una task indipendente autorizzata; mai aggirare dipendenze.
- Conservare determinismo, streaming, audit, confini di layer, gestione byte/raw/
  logical/MissingValuePolicy e separazione errori normativi/tecnici. Il motore sa
  COME validare; lo schema sa COSA è valido. Nessuna norma hardcoded o implicita.
- Restano validi i gate umani reali (norme/ADR/CNF/contratti/sicurezza irrisolti).
  Gli stop storici di sola sessione sono superati dalla presente autorizzazione.
- CI sobria: pianificare non più di tre interrogazioni ordinarie per run, con
  almeno60s fra letture. Log necessari, retry motivati e letture finali mancanti
  sono già autorizzati: il vecchio limite non è una barriera di approvazione per
  diagnosi o chiusura. Evitare busy polling e pipeline duplicate. Non trasformare
  timeout in successi e non indebolire controlli TLS o confini di sicurezza.
- Spiegare dettagliatamente codice nuovo/modificato (struct, funzioni, condizioni,
  motivi di correttezza) con commenti/documentazione e report consultabile;
  comunicare per ogni task un breve recap dei file e degli esiti effettivi.

### Fonti operative e memoria storica

- Leggere MASTER_AGENT_PROMPT.md, docs/MASTER_IMPLEMENTATION_PLAN.md §14,
  TASK_DEPENDENCY_MAP.md, ATOMIC_TASKS_INDEX.md e TASK_PROMPTS/<ID>.md del
  repository. Template correnti in docs/governance/templates/.
- Il kit adiacente LINTRA_STARTER_KIT_FINAL_20261016, docs/bootstrap, i vecchi
  piani Superpowers e i report/ratifiche/handoff precedenti sono fonti storiche
  per contratti/evidenze. Non costituiscono un'autorizzazione a delegare o uno
  stop operativo corrente. Non riscriverli retroattivamente.
- Le ratifiche contrattuali presenti nella cronologia seguente continuano a
  valere nel merito; soltanto le clausole operative incompatibili sono superate.
  Specifiche normative, ARCH e DET non sono modificate da questa policy.
- Nessun override annidato può ripristinare uno stop generico o la delega; eventuali
  istruzioni successive dell'autore e le regole della piattaforma mantengono la
  propria priorità. Verificare override reali durante ogni ripresa.

## Mandato successivo dell’autore — 2026-10-27

Autorizzato l’avvio delle task dopo la recovery: eseguire il workflow concordato,
avviare autonomamente CI e task successive con prerequisiti verificati e senza
conflitti contrattuali. Richiedere aiuto solo quando effettivamente necessario.
Superato l’arresto di recovery dopo15-05/06; restano gate reali, scope, invarianti,
un solo agente e divieto Superpowers/subagenti/background.

## Mandato UI dell’autore —2026-10-27

Fonte mockup/prototipo: `/home/alberto/Desktop/LINTRA/mockup_slint_UI`, autorizzata
la consultazione di tutte le sottocartelle. Usare no-ai-slop, Impeccable e Hallmark
per il modulo UI, preservando il workflow single-agent e i contratti Lintra.
Aggiungere selettore temi chiaro/scuro: il chiaro deve riprodurre la palette del
mockup Slint; scuro nero con accenti rosso/arancione, mai gradiente nero/viola.
Il requisito temi è autorizzato, da attuare nel perimetro delle task UI dopo il
collaudo del prototipo, senza riscrivere il riferimento chiaro o aggirare gate.

## Ratifica provisioning portabile — 2026-11-04

PERSIST-KEY-PROVISIONING-01 alternativa A approvata con prescrizioni vincolanti:
chiave HMAC comune di32byte in file esterno nel bundle privato portabile Slint,
Key ID stabile, nessun installer ora, CLI esplicita e risoluzione Slint limitata
all'eseguibile/config controllata. Garanzie del file aperto/ACL/link immutate;
archivi locali indipendenti, nessuna chiave operativa in Git/CI/log o generata
dall'agente. Continuità negli aggiornamenti; nessuna migrazione tacita.
Fonte dettagliata: docs/verification/PERSIST-KEY-PROVISIONING-01-ratification.md.
Autorizzata T-PERSIST-10, superato il blocco di scelta; cifratura/retention/backup
completo/dati reali restano aperti. Single-agent, commit/push/CI e prosecuzione
READY confermati. Nessuna anticipazione installer/Tauri/credential manager.

## Mandato di arresto corrente — 2026-11-04

L’autore chiede «stoppati dopo aver completato la task corrente». La task
corrente è T-P17-04 (DEC-16 A ratificata). Completare commit/push, Quality Gate
locali/nativi effettivi e handoff, quindi fermarsi e attendere ripresa esplicita.
È ammessa la chiusura documentale di T-PERSIST-12 già avviata e conCI positiva;
non iniziare altre task, release o sviluppo CAD/18/17-05 durante l’attesa.
Questo checkpoint supera temporaneamente la prosecuzione automatica; restano
autorizzati commit/push/CI necessari a concludere17-04. Nessun subagente.

## Ripresa dell’autore — 2026-11-05

L’autore chiede di proseguire lo sviluppo seguendo il workflow concordato.
Revocato il checkpoint dopo T-P17-04: verificarne il gate e chiudere l’handoff,
poi proseguire automaticamente con task autorizzate e READY. Restano single-agent,
nessun background, gate effettivi, commit/push/CI autorizzati e decisioni reali.

## Ratifiche dell’autore —2026-11-05

DEC-17 A estesa: autorizzati A1LocalOnly, A2Full con passata1 parallela selettiva
fra trace e passata2 sequenziale, A3misure end-to-end. Prima ricostruire pipeline
reale/piani/proiezioni/store; nessuna API/CLI/UI/dipendenza nuova o adozione nel
prodotto. Branch/isolamento equivalente, workerRust interni foreground con
join obbligatorio autorizzati; restano single-agent/no subagenti/background.
Fonte vincolante: docs/verification/DEC-17-ratification.md.

CNF-CAD-NAMESPACE-BINDING-01 A estesa: binding generico stringa/logical_text_exact,
fonte unica namespace request/validazione/join/storia, passata1 dopo campo valido;
Full/storico richiedono parametro valido, LocalOnly diagnostico senza parametro
ammesso ma binding non valutato, mai finta conformità. Formato3 se libero e
capability esplicita,1/2/FROZEN/HMAC/storage invariati, no DSL Parameter generale.
Fonte completa: docs/verification/CNF-CAD-NAMESPACE-BINDING-01-ratification.md.
T-CAD-02 dopo prerequisiti/gate reali; nessun nuovo consenso ordinario necessario.

## Registro storico e ratifiche precedenti

Mandato dell'autore aggiornato il 2026-10-19:

- Non usare le skill Superpowers o i relativi workflow.
- Procedere direttamente, una task atomica alla volta, verificandone il risultato.
- Avanzare senza conferme ordinarie quando prerequisiti ed esito sono chiari.
- Fermare l'avanzamento interessato in presenza di ambiguità o decisioni mancanti.
- Per questa modalità lavorare senza subagenti; non avviare processi in background.
- Rispettare ARCH, DET, Master Plan e prompt atomici dello starter kit;
  il nuovo mandato sostituisce il precedente flusso di orchestrazione.
- Registrare stato, evidenze reali e handoff in `IMPLEMENTATION_STATUS.md`.
- I file di pianificazione e orchestrazione precedenti sono materiale storico.
- Mandato successivo dell'autore: dopo una task verificata, iniziare subito
  la successiva se prerequisiti ed esito sono chiari. Questo mandato prevale
  sullo stop tra task contenuto nei prompt atomici; restano i blocchi reali.
- Alla fine di ogni task comunicare un breve recap dei file creati/modificati.

Mandato specifico successivo — CNF-AUDIT-01 approvata:
- Implementare T-P5-05 con le precisazioni dell’autore su EOF, sorgente
  autorevole degli audit, overflow, cancellazione e test.
- Fermarsi al termine di T-P5-05 e attendere autorizzazione prima della
  task successiva; questo mandato supera la progressione autonoma generale.

Mandato successivo dell'autore — 2026-10-20:
- Autorizzata la prossima task, T-P5-06, dopo la consegna di T-P5-05.
- Regola vincolante: «OGNI QUAL VOLTA SCRIVI DEL CODICE DEVI ESPRIMERE
  DETTAGLIATAMENTE COSA FA E COME MAI FUNZIONA, CON DEL CODICE INTENDO
  STRUCT FUNZIONI IMPLEMENTAZIONI E CONDIZIONI».
- Accompagnare quindi il codice nuovo o modificato con spiegazioni del
  comportamento e delle ragioni di correttezza: documentazione/commenti
  pertinenti, spiegazione tecnica consultabile e recap finale dei file.

Mandato più recente — ripresa del workflow autonomo, 2026-10-20:
- Dopo T-P5-07, procedere da T-P6-02 e iniziare autonomamente le task successive
  quando la precedente è verificata e prerequisiti/contratti non presentano blocchi.
- Questo mandato supera gli stop ordinari dei prompt e lo stop storico dopo
  T-P5-05. Restano vincolanti i gate e le decisioni realmente mancanti.
- Restano esclusi Superpowers, subagenti e processi locali in background;
  mantenere spiegazioni dettagliate del codice e recap dei file per ogni task.

Decisione successiva — CNF-ALIGNMENT-01, scelta B:
- L'autore ha scelto «B: definiamo prima il contratto fisico».
- Non attuare la proposta A di consegna parziale/prosecuzione con residuo.
- Definire e sottoporre il contratto fisico completo prima di implementare
  T-P6-03; la scelta B non approva automaticamente i dettagli proposti.

Decisione finale dell'autore — supera la precedente scelta B:
- T-P6-03 consegna solo estrazione logical zero-copy dal lato dichiarato;
  preserve_width/exact invariati, all-fill vuoto solo sotto stripping.
- Autorizzata revisione del prompt T-P6-03 e di DET §44. Nessun validator
  fisico, E_ALIGNMENT o nuovo parametro opposite_edge_fill nel formato 1.
- Nessun residuo fisico aperto: CNF-ALIGNMENT-01 archiviata come estensione
  futura non implementata. Dopo verifica procedere a T-P6-04.
- Lo spazio iniziale in testo libero resta lecito; altri stage verificano
  valori, larghezza, chiavi e date senza garanzia assoluta sugli shift di colonne.

Ratifica CNF-RECORD-01 — T-P6-08 LocalOnly:
- Proposta A approvata con precisazioni dell'autore: validate_local restituisce
  LocalRecordValidationArtifacts { identity, valid }; valid riguarda solo
  controlli locali supportati, mai conformità globale.
- Errori tecnici RecordValidationError nell'engine, senza import application.
- ProjectionPlan invariato e non consumato in LocalOnly: non è un errore se
  non vuoto. Regole locali/condizioni richieste ma non supportate vanno rifiutate.
- Nessun placeholder, reference dataset o proiezione simulata; P11/P13 e
  residuo T-P2-03/M1 restano aperti; fonti architetturali invariate.
- STOP obbligatorio dopo T-P6-08 e handoff: non implementare P7 o altre task
  senza nuova autorizzazione. Il riordino P7 è approvato solo come piano.

Mandato 2026-10-21 — ripresa autonoma dopo T-P6-08:
- Autorizzata la continuazione da T-P7-01 e l'avanzamento automatico dopo ogni
  task verificata, quando prerequisiti/output non presentano ambiguità.
- Superato lo stop storico dopo T-P6-08. Restano gate e blocchi reali,
  esclusione Superpowers/subagenti e spiegazioni dettagliate del codice.

Ratifica CNF-RUN-SCOPE-01 — 2026-10-21:
- Proposta A approvata: ValidationMode neutro nel dominio, re-export compatibili;
  validation_mode esplicita in RunMetadata/ValidationSummary/summary JSON.
- Fonte autorevole metadata dalla request verificata, nessun default indipendente.
- LocalOnly serializzato local_only, Full full ma resta non eseguibile fino P13.
- Autorizzati aggiornamenti dei soli golden tecnici; RunStatus/Cancelled/truncated,
  input audit e baseline normative invariati. Procedere con T-P7-04 e verifiche.

Ratifica CNF-SERVICE-DI-01 — 2026-10-21:
- T-P7-05 autorizzata solo come API LocalOnly: factory esplicita schema_root/encoding,
  repository/registry/SystemClock reali e DI new/with_clock preservata.
- Nessun fallback, provider/repository fittizio o parametro ignorato; Full rifiutato.
- Handle compiled pubblici di sola lettura ratificati, non-forgiabilità obbligatoria.
- P11, P13, PERSIST e T-P2-03/M1 restano aperte secondo il ledger di task.
- La ratifica non sostituisce la CI precedente: verificare i gate Linux/Windows.
- STOP dopo T-P7-05 e handoff; attendere autorizzazione prima di T-P7-06, CLI
  o qualunque altra task. Questo mandato supera la progressione autonoma generale.

Mandato successivo — ripresa dopo T-P7-05, 2026-10-21:
- L’autore revoca lo stop dopo T-P7-05: continuare da T-P7-06 e poi
  automaticamente una task alla volta con dipendenze/gate soddisfatti.
- Fermarsi solo sulle attività con ambiguità o blocchi reali; restano
  esclusi Superpowers/subagenti e obbligatori spiegazioni e recap dei file.

DEC-12 — prima CLI, scelta A ratificata dall’autore:
- Riga vuota = record zero byte; terminatore finale non inventa una riga extra.
- BOM Reject, errore tecnico; nessun --bom strip nella prima CLI.
- Nessuna modifica della request/pipeline per simulare stripping non selezionabile.

Ratifica dell'autore — 2026-10-22 — Decimal importi / formato 2:
- Approvata docs/proposals/decimal-amount-contract.md: procedere T-P9-03,
  inclusi aggiornamenti authoring/meta-schema/lowering/DET §137/mappa/prompt.
- Formato 2 aggiunge Decimal; formato 1 invariato, nessuna migrazione automatica.
- Solo importi monetari diretti: dot al terzultimo byte, due cifre frazionarie,
  unsigned, non negativi con zero ammesso, niente separatori delle migliaia.
- Codici/range di compartecipazione e qualunque campo esistente restano invariati.
  Niente classificazione per nome o ID hardcoded, niente baseline riscritte.
- Exact/preserve width per il nuovo Decimal; CNF-ALIGNMENT-01 invariata per v1.
- Nessun floating point; gate locali/native CI e spiegazioni dettagliate richiesti.

Ribadito dall'autore — 2026-10-22:
- Iniziare automaticamente la task successiva dopo esito e gate non ambigui.
- Un handoff o la fine di una task non sono motivi per chiudere il turno.
- Nessuna conferma ordinaria ulteriore; fermarsi per criticità contrattuali reali
  o nuove istruzioni esplicite dell'autore, preservando tutti i Quality Gate.

Ratifica successiva — CNF-REFERENCE-FORMAT-01 aggiornata, 2026-10-23:
- Membership v1 approvata con Verified/Degraded/Unavailable ed evidenze distinte.
- Hash mismatch non equivale a JSON malformato: file conforme e identità affidabile
  resta consultabile soltanto come degradato con entrambi i digest conservati.
- ContinueWithAvailableEvidence esplicita; Strict compatibile, sicurezza filesystem
  mai rilassata. Nessun recupero permissivo inventato per JSON malformato.
- T-P11-03 consegna provider/preparazione/stati/evidenze e test, non summary/DSL/UI
  o Union completi: mantenere ledger futuro, proporre API minime e additive.
- Baseline CAD/SIOC, flow grammar e fonti architetturali non modificabili qui.
- STOP obbligatorio dopo T-P11-03, gate/handoff; non iniziare task successive
  senza autorizzazione. Questo mandato supera la progressione autonoma generale.

Mandato successivo — ripresa automatizzata, 2026-10-23:
- L'autore autorizza la ripresa delle task e l'avvio automatico della successiva
  se non emergono ambiguità/conflitti; superato lo stop dopo T-P11-03.
- Chiamate GitHub automatiche, massimo tre chiamate Actions per gate con almeno
  45 secondi di intervallo. Restano gate, spiegazioni e divieti precedenti.

Mandato successivo — checkpoint di avanzamento, 2026-10-23:
- L'autore chiede: «appena finisci la prossima task fermati un attimo e fammi
  un resoconto completo [...] voglio capire a che percentuale di progresso siamo».
- Workflow fermo al checkpoint T-P12-03 locale verificata/gate nativo pendente;
  nessuna nuova task dopo il resoconto prima della ripresa dell'autore.
- Consultare IMPLEMENTATION_STATUS e PROJECT_PROGRESS_2026-10-23 nel dossier:
  nessun DONE fittizio, push bloccato dal timeout del controllo automatico.
- Restano valide autonomia commit/GitHub sul repository/branch concordati e
  le regole del workflow alla ripresa; non richiedere nuovamente conferme ordinarie.

Mandato successivo — ripresa dopo l'allineamento, 2026-10-23:
- L'autore ordina: «prosegui con il workflow concordato sulle attività di
  sviluppo a pieno ritmo». Revocata la pausa del checkpoint precedente.
- Riprendere da pubblicazione/gate di 12-03 e 11-06 senza duplicare codice;
  dopo evidenza positiva iniziare automaticamente 12-04 e le task successive
  con prerequisiti verificati e senza conflitti sostanziali.
- Commit, push su UraganoAngelina/lintra work/p1-foundations e CI autonomi
  nel workflow già concordato; massimo tre chiamate Actions per gate, ≥45s.
- Restano vietati Superpowers, subagenti e processi locali in background.

Ratifica CNF-SIOC-REFERENTIAL-G0-01 — 2026-10-25:
- Autorizzata una nuova revisione operativa SIOC derivata da structural-minimal.1,
  preservando integralmente .1, FROZEN e documenti normativi sorgente.
- Quattro regole REL-* esplicite approvate con provenance per relazione e
  condizioni verificate; nessun controllo implicito generato dai join nell'engine.
- revoking_act mantiene self-join 4.30→4.22 zero_or_many e guard; record assente
  verificato Violation E_RELATED_RECORD_MISSING, universo indisponibile Unknown.
- Anagrafica→ricovero opzionale NotApplicable invariata. Niente first(), nuove
  regole cliniche o rimozione delle capability mancanti dal profilo completo.
- Per 13-08 autorizzato sottoinsieme operativo esplicito/tracciato per golden
  con almeno una relazione cross-trace reale, dati sintetici e ledger esclusioni.
- Memoria indipendente; 13-08/M6 solo dopo golden reale e tutti i gate effettivi.
- STOP al termine del perimetro T-P13-08: attendere nuova autorizzazione prima
  di ulteriori task. Questo stop specifico prevale sul workflow automatico generale.

Mandato successivo — ripresa del workflow dopo T-P13-08, 2026-10-25:
- L’autore ordina «procedi con il workflow concordato a sviluppare le task».
- Riprendere dalla verifica del gate13-08 già avviato; se positivo, chiudere
  la task e avanzare automaticamente con prerequisiti/contratti verificati.
- Superato lo stop specifico dopo13-08. Restano gate, spiegazioni dettagliate,
  esclusione Superpowers/subagenti/background e limite tre chiamate Actions
  con intervalli≥45s nella ripresa autorizzata. Nessuna baseline riscritta.

Mandato aggiornato — ripresa autonoma push/CI,2026-10-25:
- L’autore rinnova autonomia nei push e negli avvii CI e autorizza l’avvio
  automatico della task successiva con output/prerequisiti senza criticità.
- Limite aggiornato: tre chiamate CI, distanziate di almeno un minuto.
- Riprendere dalla pubblicazione14-04 senza duplicare codice; poi14-01 usando
  il solo workbook SIOC fornito. Nessun altro flusso o funzionalità fuori piano.

Precisazione dell'autore — prosecuzione indipendente,2026-10-25:
- Procedere con la task successiva se lo sviluppo precedente e i prerequisiti
  non presentano problemi o criticità normative. Il solo gate remoto non letto
  non blocca task indipendenti con prerequisiti soddisfatti.
- T-P14-01 avviata: richiede T-P3-01/G0, non T-P14-04. Tenere14-04 aperta
  sulla verifica MSVC senza dichiararla DONE. Nessuna quarta chiamata al vecchio
  gate; il gate della nuova consegna reale include le regressioni precedenti.

Checkpoint successivo dell’autore —2026-10-25:
- «Completa la prossima task poi fermati e dimmi a che percentuale»:
  checkpoint dichiarato su T-P14-02 dopo verifica della consegna14-01.
- Terminata14-02 e relativi gate, fermarsi con resoconto/progresso verificato.
  Nessuna14-05/P15 o ulteriore task prima di nuova autorizzazione.

Mandato successivo dell'autore — ripresa2026-10-26:
- Autorizzato lo sviluppo delle task del piano dopo il checkpoint14-02.
- Niente Superpowers o task parallele; restano esclusi subagenti/background.
- Autorizzati push sul repository e avvii CI quando necessari.
- Dopo ogni task verificata proseguire automaticamente senza criticità.
- Fermarsi per criticità evidenti sottoponendo proposte risolutive all'autore;
  le decisioni esplicitamente aperte non sono ratificate implicitamente.
- Restano limite tre chiamate CI per gate distanziate almeno un minuto,
  spiegazioni dettagliate del codice, gate reali e recap file.

Ratifica DEC-18 —2026-10-26:
- Proposta catalogo approvata con precisazioni vincolanti; vedere
  docs/verification/DEC-18-ratification.md. Autorizzata T-P14-05.
- Catalogo separato da load; inventory reference schema-scoped e trust effettivo;
  import draft/lint reali, nessuna certificazione normativa implicita.
- STOP dopo T-P14-05 e relativi gate/handoff: nessuna task successiva senza
  nuova autorizzazione. Questo stop prevale sulla progressione generale.

Eccezione dell'autore — log MSVC T-P14-05,2026-10-26:
- Autorizzata una chiamata GitHub aggiuntiva per leggere il log diagnostico del
  job fallito121483043646, run40296287288. Nessuna estensione generale del polling.

## Ratifica visiva UI —2026-10-27

L’autore approva esplicitamente il riferimento chiaro («Approvo il riferimento chiaro»): docs/ui/review/results-1x.png e results-2x.png, font IBM Plex e differenze tipografiche dichiarate. Soddisfatto ARCH39D.5; T-P16-00 può chiudersi con gli altri gate positivi. Nessun cambiamento alla palette originale; tema scuro nero/rosso/arancione e selettore restano autorizzati per il successivo sviluppo UI.

## Mandato skill UI aggiornato dell’autore —2026-10-27

Per le task T-P16-* usare no-ai-slop, Impeccable e ui-ux-pro-max
(`.codex/skills/ui-ux-pro-max/SKILL.md`). Restano vincolanti mockup/font/palette
approvati e adattamento Slint nativo, con governance single-agent. Il commit
utente ae348af salva il lavoro parziale e il contesto remoto; non è una chiusura
implicita dei gate o di T-P16-03. Proseguire dal residuo verificato.

## Ratifica ADR-PERSIST-002 —2026-10-28

L’autore approva SQLite incorporato/statico per T-PERSIST-05, eccezione N-20
circoscritta al motore C e dipendenze qualificate DEC-15. Vincolante il registro
`docs/verification/ADR-PERSIST-002-ratification.md`: port SQL-free, protezione
prima dello storage, DELETE/EXTRA effettivi, commit ambiguo verificabile,
versionamento storage indipendente, indici/query e memoria misurati, archivio
solo locale e controlli privacy/permessi/ACL. Nessuna nuova norma, servizio
storico/UI/lifecycle/backup completo o migrazione anticipati. Implementare05,
poi proseguire alle READY dopo gate; nessun nuovo stop ordinario a fine task.

## Requisito dell'autore — diagnostici chiari, 2026-10-29

Gli errori mostrati devono spiegare dominio ammesso (tutti i valori consultabili
anche per range discreti), tipo, posizioni, larghezza, allineamento e riempimento
secondo lo schema effettivo. Requisiti e test in docs/ui/DIAGNOSTIC_REQUIREMENTS.md;
implementazione ancora aperta. Numeri in AN non sono vietati implicitamente;
nessuna nuova norma o validator fisico dedotto da questa richiesta di chiarezza.

## Priorità dell'autore —2026-10-29

Terminare la task attiva T-PERSIST-07 con tutti i gate, poi concentrarsi sulle
tre task UI restanti T-P16-06→07→08, includendo il requisito diagnostici
concordato. Non avviare PERSIST08 prima di questo perimetro UI. Restano single
agent, evidenze reali e prosecuzione automatica senza stop ordinari.

## Mandato Signature UI —2026-10-29

L'autore autorizza il redesign integrale Slint e sostituisce le indicazioni
estetiche precedenti incompatibili (palette/geometrie/gerarchie), preservando
norme, architettura, sicurezza e funzionalità. Prompt integrale conservato in
`docs/ui/signature/REQUEST.md`. Sequenza vincolante single-agent:
ui-ux-pro-max del repository → Impeccable → no-ai-slop → revisione integrata.
Decisioni stilistiche ordinarie delegate; nessun nuovo checkpoint estetico.
Riferimenti precedenti conservati come storia, senza sovrascriverli. Direzione
corrente e design system in `docs/ui/LINTRA_DESIGN_DIRECTION.md` e `DESIGN.md`.
Non introdurre funzionalità storiche o capability future per il redesign.

## Assetto documentale UI dell'autore —2026-10-30

Il commit ee33d64 sposta i documenti stilistici in docs/ui-design-documentation
ed elimina le vecchie cartelle di capture/log. Preservare questa organizzazione:
DESIGN.md, PRODUCT.md e LINTRA_DESIGN_DIRECTION.md in tale directory sono le
fonti correnti. Le evidenze rimosse restano nella cronologia Git. Le sole2
reference necessarie a visual.rs sono mantenute in ui/tests/reference, con
provenienza/hash e senza rigenerazione implicita. Il refactoring non cambia
sorgenti, palette o comportamento UI. Prima di riprendere08 eseguire il preflight
richiesto, poi continuare il workflow già autorizzato senza regressioni.


## Ratifica conclusiva DEC-17 —2026-11-05

Fonte corrente docs/verification/DEC-17-final-ratification.md: esito D, prototipo
non adottato, produzione sequenziale con architettura a due passate invariata.
Nessun trasferimento del codice sperimentale o attivazione cfg(test); conservare
branch e commit 8a02f55 e tutte le evidenze. Nessuna nuova campagna/ottimizzazione
automatica: prima profiling reale CAD/SIOC e proposta autorizzata. Conflitto
d’ordine separato aperto, senza modifica prodotto. Gate finale42038174791 positivo
sullo SHA esatto; T-P17-05 DONE come valutazione, non feature parallela.
Proseguire T-CAD-02 con prerequisiti verificati e successive READY; single-agent.

## Ratifiche dell'autore — 8 novembre 2026

CNF-DIAGNOSTIC-ORDER-01 A ratificata con condizioni vincolanti: verificare ordine
interno reale prima di DET79/115; solo documentazione e test mirati, nessuna
modifica funzionale a runtime/sink/ordinamento/budget/cancellazione. Prove S0/T1,
prefissi in entrambe le passate, cancellazione e regressione. Chiudere il CNF
solo dopo gate effettivi; nessuna chiusura automaticaP18-04. Fonte operativa:
docs/verification/CNF-DIAGNOSTIC-ORDER-01-ratification.md e messaggio autore.

ADR-HISTORY-EXISTENCE-001 A ratificata esclusivamente per contratto attuativo,
analisi/versionamento proposto, modello fatti/copertura/provenienza/query/
lifecycle/transazioni/privacy/compatibilità e matrice verificabile. STOP al
limite della specifica e relativo handoff: NON implementare codec/storage/fatti
persistenti/crypto/runtimehistory né disabilitare fail-closed senza successiva
autorizzazione separata. Positive witness non richiede universo completo; False
richiede copertura normativa qualificata, non prima sessioneDB. Legacy/missing/
incompatibilità semantica danno Unknown secondo causa; errori tecnici distinti.
Annullamenti di iniziali non determinati dai contratti e nuovi usi del segreto
richiedono decisioni materiali separate. Nessuna nuova normaCAD, migrazione,
FROZEN/CAD12DONE/M9 impliciti. Fonte operativa:
docs/verification/ADR-HISTORY-EXISTENCE-001-ratification.md e messaggio autore.
Proseguire soltanto attività indipendentiREADY nel loro scope; single-agent.

### Ratifica sostitutiva ADR-HISTORY-EXISTENCE-001 — successiva, 8 novembre2026

Il limite alla sola specifica scritto sopra è REVOCATO dal successivo messaggio
dell'autore. Autorizzati specifica tecnica breve→implementazione generica→codec/
fatti/copertura/transazioni→integrazione applicativa realeCAD83→golden→gate→
CAD12DONE→P18-04quandoREADY→M9effettiva. Nessuna seconda approvazione ordinaria
né rinvio postM9/fase nuova. Restano True con prova valida, False con universo
completo provato, Unknown se manca base affidabile; no migrazione automatica,
archivi approvati invariati, privacy/HMACv1/ACL/chiavi immutati. Se l'autenticità
richiede davvero un nuovo protocolloCrypto, sospendere solo quel punto e chiedere
scelta mirata; stessa regola per casi normativi realmente non coperti. Nessuna
nuova norma implicita. Fonte operativa completa: docs/verification/
ADR-HISTORY-EXISTENCE-001-implementation-ratification.md e messaggio autore.


### Precisazione normativa L1 — 9 novembre 2026

L’autore esclude il mantenimento come witness dell’iniziale annullata: per una
rivalutazione serve un’altra iniziale valida. Audit immutabile non mantiene la
validità del fatto annullato. Nessun OR indiscriminato di tutti i positivi storici;
namespace/evento, Present/Absent e copertura True/False/Unknown invariati.
Fonte: docs/verification/ADR-HISTORY-EXISTENCE-001-L1-ratification.md.
L1 non è più in attesa di decisione. Proseguire implementazione e qualifica CAD12;
nessun nuovo gate umano ordinario o DONE implicito.


## Mandato attuativo completo — 9 novembre 2026

L'autore conferma prosecuzione immediata fino a CAD12 eseguibile e qualificata,
poi P18-04/M9 secondo i gate. Nessuno stop ordinario fra componenti; C1 e L1
già approvate, non ripresentarle. Qualificare storage sullo SHA esatto, completare
compiler history/Eq/dipendenze, observer con validità degli operandi, query L1/C1,
PASS2/Partial/ValidationOnly/approval, CAD83 effettivo e golden applicativi/nativi.
Single-agent; test/refactoring necessari/commit/push/CI autonomi. Stop soltanto
per conflitti sostanziali normativi/crypto/sicurezza/compatibilità non risolvibili
con i contratti ratificati. Nessun DONE/FROZEN/release/M9 senza i rispettivi gate.

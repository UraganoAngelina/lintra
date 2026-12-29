# U-REL-02: NSIS per macchina, aggiornamento e disinstallazione conservativi

Stato: **DONE** (15 dicembre 2026). Review Codex round 1 APPROVED su
`642d91d`; integrazione autorizzata dall'autore: fast-forward di
`integration` da d3403a7 a 642d91d, nessun push di `integration`. Branch
`work/U-REL-02` da `integration` `d3403a7` (chiusura U-REL-01). Gate G-REL:
questa task porta la prova su Windows 11 che mancava. G-REL resta
NOT_VERIFIED fino alla firma dell'autore.

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-REL-02.md` («Install offline
  Windows11 clean-room 2 account, preserva DB e backup, art SHA»);
- `MASTER_PLAN_UNIFICATO.md` §5 (G-REL), §6 punto 6, §7 e il criterio
  conclusivo («G-REL … solo dopo installer Windows11 realmente provato»);
- ratifica del 10 novembre, «Gate e distribuzione»;
- dossier [U-REL-01](U-REL-01.md) (installer e registro P0/P1),
  [T-MIG-P8-04](T-MIG-P8-04.md) e [T-MIG-P9-06](T-MIG-P9-06.md) (banco VM),
  [U-OPS-03](U-OPS-03.md), [U-OPS-06](U-OPS-06.md) e [U-OPS-08](U-OPS-08.md);
- `docs/adr/ADR-MIG-002.md`.

## Prerequisiti

U-REL-01 (integrata in `d3403a7`), U-OPS-06 e U-REL-03 sono DONE. La
configurazione dell'installer era già quella richiesta, in
`src-tauri/tauri.windows.conf.json`:
- NSIS `perMachine`;
- WebView2 `offlineInstaller`;
- `allowDowngrades: false`.

I dati di ogni account stanno in `%LOCALAPPDATA%\Lintra`. **La task non cambia
il prodotto**: prova l'artefatto di U-REL-01, byte per byte.

## Decisioni dell'autore (15 dicembre 2026)

1. **Backup alla distribuzione** (domanda aperta da T-MIG-P8-08):
   - nessun backup prima della prima installazione della 0.2.0, perché i
     colleghi non hanno dati;
   - prima di ogni aggiornamento successivo, un backup verificato dalla
     scheda «Chiave e archivio» (BACKUP-B).

   Le note di rilascio lo scrivono.
2. **Funzioni nella finestra su Windows 11**: Full, backup, ripristino e
   dialogo della chiave del record li automatizzo io nella VM, invece di
   farli provare a mano all'autore.

## Cosa cambia

Solo documentazione ed evidenze:

| File | Perché |
| --- | --- |
| `docs/verification/unified-post-m9/U-REL-02.md` | Questo dossier |
| `docs/verification/unified-post-m9/U-REL-02-evidence/` | Banco, risultati e controllo delle evidenze ([README](U-REL-02-evidence/README.md)) |
| `docs/releases/desktop-0.2.0.md` | Limiti Windows 11 aggiornati alla prova; regola del backup prima degli aggiornamenti |

Nessun file di prodotto, test, golden o workflow cambia. L'eseguibile provato
è quello della ricevuta di U-REL-01.

## Il banco

È la VM `Windows11-Lintra-Test`: Windows 11 Enterprise Evaluation, build
26300, 2 vCPU, 4 GiB.
- Snapshot nuovo `LINTRA-U-REL-02-PRETEST-20261215`, creato a VM spenta e
  ripristinato alla fine. `restore-check` conferma che non restano Lintra,
  banco, regola, task, autologon, `lintra-test2` né dati.
- La fotografia iniziale `s0` e `00-prepare` registrano lo stato pulito:
  niente Lintra in Program Files né in HKLM, nessun dato di `lintra-agent`,
  nessun profilo `lintra-test2`.
- **Offline:** regola Windows Firewall in uscita verso Internet. `1.1.1.1:443`
  e `8.8.8.8:443` sono irraggiungibili in ogni fotografia (`s0`…`s7`).
- **Due account standard,** solo nel gruppo Users: `lintra-agent` e
  `lintra-test2`, quest'ultimo creato per la prova.
  - Ognuno lavora nella propria sessione console, con un task pianificato
    Interactive e Limited dopo l'autologon. Autologon è di Sysinternals, con
    firma Microsoft `Valid` e SHA-256 `1da6e327…`.
  - Le password sono casuali e mai stampate.
- **Installazione e disinstallazione** le esegue l'amministratore via SSH, in
  modo silenzioso (`/S`). Prima di ogni installazione si ricontrolla nella VM
  l'hash dell'installer rispetto alla ricevuta.
- **Sessione dell'operatore:** `stage.ps1` avvia l'app installata con il
  bundle sintetico e la porta DevTools di WebView2, aperta solo per quel
  processo e solo su loopback. Valuta [`flows.js`](U-REL-02-evidence/win11/bench/flows.js)
  nella pagina: lo script clicca, scrive e legge la pagina come
  `tests/cad-gui/probe.ts`. I dialoghi nativi (file, cartelle, salvataggio,
  conferma, chiave del record) li apre l'app e il banco li compila con
  messaggi Win32 o con la tastiera, nell'ordine atteso.
- **Dati:** dopo ogni passo dell'amministratore, `data.ps1`, eseguito da
  SYSTEM, calcola lo SHA-256 di ogni file di archivi, backup, chiave e report
  dei due account.

## Esiti

Controllo: `python3 U-REL-02-evidence/check_evidence.py` stampa
`U_REL_02_EVIDENCE_PASS` (exit 0). `--self-test` stampa `SELF_TEST_PASS`:
il controllo fallisce con un byte dei dati cambiato, una sessione non passata
e una ricevuta messa al posto di un'altra.

Dal 29 dicembre 2026 (T-UR-221…223) il controllo legge anche account, fase e
digest dell'eseguibile dichiarati da ogni sessione, l'etichetta e
l'installazione di ogni fotografia, e la ricevuta `uninstall`. Le evidenze del
15 dicembre, invariate, passano.

| Passo | Esito |
| --- | --- |
| Installazione 0.2.0 `/S`, offline (`install-0.2.0`) | exit 0. Installer `1cb9f407…`, eseguibile installato `54e922c1…` uguale alla ricevuta, HKLM `0.2.0`, nessun servizio |
| `lintra-agent`, prima sessione (`lintra-agent-first`) | **PASS**: nove passi, dodici dialoghi, chiusura exit 0, sessione 1 non elevata |
| `lintra-test2`, prima sessione (`lintra-test2-first`) | **PASS**: gli stessi passi con la chiave `rel02-b`; elenco dei dati di `lintra-agent` **negato** |
| Dati dopo le prime sessioni (`s2`) | 16 file: per account due archivi (originale e ripristinato), un backup, la chiave e quattro file del report |
| Aggiornamento a `0.2.1-rc.1` `/S`, installer di sola prova (`update-0.2.1-rc.1`) | exit 0. Eseguibile `286155b6…` uguale alla ricevuta, HKLM `0.2.1-rc.1`. **Dati `s3` identici a `s2` byte per byte** |
| `lintra-agent` dopo l'aggiornamento (`lintra-agent-reopen`) | **PASS**: archivio originale aperto con la stessa chiave e alla revisione 1; record trovato; archivio ripristinato aperto e alla revisione 1; elenco dei dati di `lintra-test2` negato. Dati `s4` identici a `s2`: riaprire non cambia byte |
| Disinstallazione `/S` (`uninstall`) | exit 0. Eseguibile, cartella e chiave HKLM rimossi; nessun collegamento nel menu Start comune né sul desktop pubblico. **Dati `s5` identici** |
| Reinstallazione 0.2.0 `/S` (`reinstall-0.2.0`) | exit 0. Eseguibile `54e922c1…`, HKLM `0.2.0`. **Dati `s6` identici** |
| `lintra-test2` dopo la reinstallazione (`lintra-test2-reopen`) | **PASS**, come sopra con i propri archivi; elenco dei dati di `lintra-agent` negato. Dati finali `s7` identici a `s2` |
| Ripristino della VM | revert dello snapshot, `restore-check` pulito, VM spenta |

I nove passi della prima sessione:

1. Informazioni mostra la 0.2.0 e dichiara LocalOnly, Full, backup e
   ripristino.
2. **Full:** bundle sintetico, file S e T scelti nel dialogo nativo,
   parametri `unit=a` e `year=2026`. Esito «Nessuna violazione nei controlli
   eseguiti».
3. **Chiave:** Key ID, file della chiave scelto nel dialogo.
4. **Archivio nuovo `rel02`** nella cartella dati dell'account.
5. **Run CAD83 T1** dell'unità 501, policy strict: cinque file scelti nel
   dialogo, verifica del namespace («Primo snapshot del namespace»).
   Candidato «ammissibile» e «Nessuna violazione». Approvazione confermata
   nel dialogo, report salvato con il dialogo di salvataggio: alla revisione
   1, con report, riepilogo, audit e riepilogo dell'audit.
6. Lo storico di 501 è `1 T1`.
7. **Ricerca del record** di A con il dialogo Win32 della chiave del record
   (`501` / `000000000001`): «Record presente nell'ultima revisione, la 1
   (invio «T1»)».
8. **Backup:** «Backup verificato: «rel02-20261215-142307»».
9. **Ripristino** del backup scelto nel selettore di cartelle: «… e
   verificato: 1 namespace, 1 revisioni, 10 record, 1 fatti. È l'archivio in
   uso.» Lo storico dell'archivio ripristinato è `1 T1`.

Gli hash dei file di dati per account sono in
`U-REL-02-evidence/win11/out/data-s2-after-first.json`. Gli archivi
originale, ripristinato e il backup hanno hash diversi fra loro: sono tre
database verificati, non copie byte per byte. Dalla fotografia `s2` alla
`s7`, invece, ogni file resta identico.

## Tentativi falliti del banco

Nessun difetto del prodotto. Ogni tentativo è conservato in
`win11/out/*-attemptN/`, con `result.json` e, dove c'è, la cattura dello
schermo.

| Sessione | Tentativo | Causa | Correzione |
| --- | --- | --- | --- |
| `lintra-agent` prima | 1 | PowerShell passa `$null` a un parametro stringa .NET come stringa vuota: il filtro delle finestre escludeva il dialogo | `[NullString]::Value`; diagnosi in `diag-lintra-agent.json` |
| | 2 | In Windows PowerShell 5.1 il client UI Automation vede i controlli del dialogo solo come riquadri, senza ValuePattern (`diag3`) | Messaggi Win32 (`WM_SETTEXT`, `BM_CLICK`) |
| | 3–4 | Il dialogo di salvataggio ignora il nome impostato con `WM_SETTEXT` e propone il proprio nome predefinito nell'ultima cartella; Windows chiede allora di salvare altrove (cattura `dialog-still-open.png`) | Il nome si scrive con la tastiera |
| | 5 | Il selettore di cartelle non ha una casella sotto una ComboBox | Casella `1152` («Cartella:») |
| `lintra-test2` prima | 1–2 | Il dialogo non riceve il primo piano: i tasti finiscono nella ricerca di Windows (cattura) | `AttachThreadInput`; se il primo piano manca, i caratteri vanno alla casella con `WM_CHAR` (usato 2 volte, `typed_without_foreground`) |
| | 3 | Casella del selettore di cartelle, come sopra | Come sopra |
| `lintra-agent` dopo l'aggiornamento | 1–2 | Il nome dell'archivio ripristinato termina con la data (`…-ripristino-<data>`): il filtro non lo trovava | Filtro `rel02-*-ripristino-*` |

Prima di ripetere una prima sessione, `reset-agent.ps1` o `reset-test2.ps1`,
eseguiti da SYSTEM, hanno tolto chiave, archivi, backup e report del
tentativo. Il risultato è registrato in `reset-*-after-attemptN`. Le sessioni
finali partono quindi da un account senza dati Lintra e senza chiave.

## Registro P0/P1 dopo U-REL-02

Il P1 di qualifica lasciato aperto da U-REL-01 era: le prove manuali su
Windows 11 di installer pulito con due account, Full sullo SHA finale,
backup, ripristino e dialogo della chiave. **Ora ha evidenze reali
sull'installer finale `1cb9f407…`.** Nessun difetto P0/P1 di prodotto emerso.
Restano i P2 di U-REL-01 (limiti dichiarati) e i limiti sotto.

## Limiti

- **WebView2 già presente.** La VM ha il runtime 158.0.4370.61, più recente
  del redistributable incluso (1.3.327.23): l'installer non l'ha usato. Il
  caso «runtime assente» con il redistributable offline è provato da
  T-MIG-P8-04 su rc.3, con lo stesso meccanismo di bundle, non su questo
  installer.
- **Macchina virtuale, non un PC fisico**, con Basic Display Adapter. È la
  stessa VM delle task precedenti, riportata a uno snapshot senza Lintra; non
  è un'installazione di Windows appena fatta.
- **Strumentazione.** La porta DevTools è aperta per il solo processo di
  prova, con una variabile d'ambiente, e i dialoghi li compila il banco. Il
  binario è quello della ricevuta, ma un operatore usa mouse e tastiera:
  questa prova non misura l'usabilità.
- **Aggiornamento provato solo verso `0.2.1-rc.1` di prova** (stesso sorgente,
  mai distribuito). L'aggiornamento da rc.5 a 0.2.0 non è provato: nessun
  collega ha una versione precedente.
- **Funzioni non esercitate in Windows 11:** LocalOnly, SIOC, export CSV e
  XLSX, diff, origini attestate, cartelle di rete. Sono provate nella CI
  Windows Server e, alcune, in VM con versioni precedenti.
- **Solo dati sintetici.** Con dati reali vale la checklist G-REAL.
- **La disclosure dentro la 0.2.0 resta più prudente della prova.** I testi
  «Su Windows è provato dalla CI su Windows Server, non a mano su Windows 11»
  (backup e ripristino), «questa versione solo dalla CI su Windows Server»
  (Full) e «il dialogo … non è ancora stato provato a mano» (ricerca del
  record) sono nel binario provato. Cambiarli vuol dire un nuovo installer da
  riqualificare. La prova li supera: non dichiarano nulla di falso a favore
  del prodotto. Le note di rilascio dicono cosa è stato provato.
- Installer non firmato Authenticode: SmartScreen può avvisare.

## Test e verifiche

| Controllo | Esito |
| --- | --- |
| `python3 U-REL-02-evidence/check_evidence.py` | PASS, exit 0, `U_REL_02_EVIDENCE_PASS` |
| `python3 U-REL-02-evidence/check_evidence.py --self-test` | PASS, exit 0, `SELF_TEST_PASS` |
| `python3 -m unittest discover -s scripts/tests` | PASS, exit 0, 51 test |
| `python3 scripts/check_unified_plan.py` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0 |
| CI remota | NOT_RUN: nessun file di prodotto cambia. La CI di `843e7f7` (49523755387 e 49531766137) resta quella del codice provato |

## Review

| Round | SHA | Esito |
| --- | --- | --- |
| 1 | `642d91d` | APPROVED, nessun rilievo da correggere. Nota del revisore: i tentativi falliti del banco sono 10 (5 + 3 + 2, come nella tabella sopra), non gli 8 del riepilogo dell'handoff |

Rapporto: `lintra-review-handoffs/U-REL-02.review-1.md` (fuori dal
repository).

## Prossima task

Nessuna task U-* dopo questa (128/128 alla chiusura). Poi la firma G-REL
dell'autore: con U-REL-02 integrata, i componenti di G-REL sono tutti
positivi con limiti e il P1 Windows 11 è chiuso da evidenze.

# U-OPS-03 — cartella dati per account su Windows 11 (VM)

Evidenza VM, non CI remota. 11 dicembre 2026.

- Guest `Windows11-Lintra-Test`, Windows NT 10.0.26300.0. Snapshot
  `LINTRA-U-OPS-03-PRETEST-20261211` creato prima della prova e ripristinato
  dopo (la VM torna senza banco, senza `lintra-test2` e senza dati Lintra
  nuovi).
- Eseguibile: artifact `lintra-desktop-windows-f0944f7…` della run Desktop
  48800310191 (commit `f0944f7`), `lintra-desktop.exe` SHA-256
  `5e8411df14fb5cc3f87f4f2bd718a96e97afa572287b7aa7a5b3a8808dd10be2`,
  uguale a `SHA256SUMS` dell'artifact e ricontrollato nella VM. Il commit
  successivo `fcd08b4` cambia solo un test del core e commenti: il codice
  dell'app è lo stesso.
- Banco `C:\LintraUOPS03` con ACL protetta: Users lettura ed esecuzione,
  `out` modificabile da Users per i risultati. [`setup.ps1`](setup.ps1)
  (amministratore) imposta le ACL e crea l'account standard `lintra-test2`
  con una password casuale mai stampata né salvata.
- Account standard `lintra-agent` (A) e `lintra-test2` (B), entrambi solo in
  Users. Per B il task pianificato non è mai partito (0x41303) e
  `Start-Process -Credential` dalla sessione SSH è fallito con 0xC0000142;
  [`keyb.ps1`](keyb.ps1) ha autorizzato per B la stessa chiave pubblica SSH
  di A, quindi entrambi gli account hanno lavorato in una propria sessione
  SSH con il proprio profilo.
- [`probe.ps1`](probe.ps1) avvia l'app con `--smoke-test` (90 s), legge
  proprietario e DACL di `%LOCALAPPDATA%\Lintra`, `spool` e `archives`,
  prova a elencare le cartelle dell'altro account; con `-Widen` prima
  concede Controllo completo a Everyone su `spool`.
  [`sentinel.ps1`](sentinel.ps1) scrive o rilegge un file sintetico in
  `archives`.

| Passo | Esito |
|---|---|
| A, primo avvio ([json](lintra-agent-first.json)) | `LINTRA_DESKTOP_READY`; `Lintra` con proprietario A, ACL ereditata da `%LOCALAPPDATA%` (SYSTEM, Administrators, A); `spool` e `archives` con proprietario A, **DACL protetta con le sole voci A e SYSTEM**, vuote |
| B, primo avvio ([json](lintra-test2-first.json)) | come A, con proprietario e voce B; elenco di `Lintra`, `spool` e `archives` di A **negato** (`UnauthorizedAccessException`) 3/3 |
| A, secondo avvio ([json](lintra-agent-cross.json)) | stesse cartelle riusate; elenco delle cartelle di B **negato** 3/3 |
| A, `spool` allargata a Everyone, terzo avvio ([json](lintra-agent-widened.json)) | l'app parte; `spool` **resta com'era** (voce Everyone presente): rifiutata, non riparata |
| A, sentinella in `archives`, quarto avvio ([json](lintra-agent-restart.json)) | SHA-256 della sentinella `7019efcdb864eeac56c8aa8eabf894fe37ce3d4553df80f3352033c929fa90bd` uguale prima e dopo (letto nell'output della sessione, non salvato in un file); `sentinel` presente in `archives`; `spool` ancora con Everyone |

L'app dentro la sessione SSH non interattiva stampa `LINTRA_DESKTOP_READY` a
ogni messaggio IPC (sei volte nei log) e non termina da sola: il probe la
chiude dopo 90 s (`exited: false`). Non ho verificato se lo stesso accade con
un eseguibile precedente; l'avvio e la chiusura normali in una sessione
desktop reale sono la prova di T-MIG-P8-04, non ripetuta qui.

Non provati nella VM: la scritta «Cartella dati dell'account non
utilizzabile» (lo smoke non legge la finestra; il motivo `unsafe` e il
rifiuto delle run sono nei test, compresi quelli Windows della CI), la
creazione di un archivio dalla finestra, una run reale con spool.

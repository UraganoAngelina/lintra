# Report per scambio e lettura in spreadsheet

Contratto D08 ratificato il 10 novembre 2026. JSONL, CSV e XLSX derivano dagli
stessi diagnostici Rust; l'esportazione non corregge i dati ricevuti.

| Formato | Uso | Trattamento dei valori |
|---|---|---|
| JSONL | Elaborazione e audit canonico | UTF-8, una diagnostica per riga, ordine canonico; summary separato |
| CSV | Scambio dei valori originali | RFC4180, CRLF, quoting di virgole/virgolette/newline; nessun prefisso aggiunto o valore normalizzato |
| XLSX | Consultazione in Excel/LibreOffice | Celle diagnostiche scritte esplicitamente come testo, anche zeri iniziali e valori che sembrano formule |

Per leggere il report in uno spreadsheet scegliere **XLSX**. Un CSV conserva
anche i prefissi `=`, `+`, `-`, `@`: il quoting CSV delimita la cella, ma non ne
stabilisce il tipo per il programma che lo apre. Se è necessario importare un
CSV in uno spreadsheet, usare l'importazione guidata e impostare le colonne
come testo prima di caricare i valori. L'apertura con doppio clic non fa parte
del contratto di preservazione dei tipi. Non viene creata una variante CSV
sanificata, né aggiunto un apostrofo ai dati canonici.

La colonna `actual` di CSV e XLSX riporta il testo ricevuto, compresi backslash
e caratteri di controllo. In JSONL `display` è la forma leggibile, con questi
caratteri in escape, e `raw_hex` dà allora i byte esatti. Se i byte non sono
UTF-8 tutti i formati usano `display` (DET §34).

L'app desktop esporta tramite i writer Rust, come faceva la GUI Slint ritirata. La CLI offre
JSONL (`--errors`), CSV (`--csv`, da M-FLUSSI-05) e XLSX (`--xlsx`): CSV e XLSX
si ricavano dal JSONL canonico come nell'export della GUI, quindi i tre formati
hanno le stesse righe. Lo schema di una riga JSONL è
[errors-jsonl.v1.schema.json](reports/errors-jsonl.v1.schema.json)
(JSON Schema 2020-12). Un foglio XLSX ha al massimo 1.048.576 righe,
intestazione compresa: gli errori oltre il limite continuano in «Errori (2)»,
«Errori (3)» e così via, ognuno con la stessa intestazione (`tests/xlsx.rs`).
L'export è integrale, non una riscrittura dei soli risultati filtrati. La
receipt distingue i singoli output riusciti e gli errori: report e summary
non costituiscono una sola transazione di filesystem.

Le intestazioni di CSV e XLSX e il foglio «Riepilogo» sono in italiano dal 23 dicembre
2026: le parole del riepilogo sono in `src/report/summary_terms.json`. JSONL e summary
JSON tengono le chiavi originali, perché l'app e gli script li rileggono. Le righe JSON
della CLI restano tali se l'output è rediretto; su un terminale compaiono in italiano.

Prove automatizzate sintetiche: tests/csv_sink.rs verifica byte RFC4180, UTF-8,
zeri, valori formula e fallimenti tecnici; tests/xlsx.rs rilegge con un reader
indipendente i testi e l'assenza di formule; tests/xlsx_writer.rs ispeziona
anche XML e celle stringa. Non sono prove manuali di una versione specifica
di Excel/LibreOffice, che non viene dichiarata collaudata qui.

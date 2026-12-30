# SIAR: formalizzazione del tracciato regionale

Stato: formalizzazione chiusa il 22 dicembre 2026, nessuna decisione aperta. Profilo
operativo incluso nel bundle, provato solo con dati sintetici.

Fonte: `SIAR_Tracciato_Regionale_ICD10_202611.pdf`, 16 pagine, ultimo
aggiornamento 3 novembre 2026, SHA-256
`603220569949bad836459139ea589b88124c3cd21f977201db0f3e96d18f33c8`.
L'autore ha confermato che è la versione definitiva (D-01).

| Tracciato | Campi | Byte nel PDF | Byte nello schema | Pagine |
|---|---:|---:|---:|---|
| A, presa in carico | 77 | 256 | 257 (D-04) | 1-9 |
| B, trattamento, rivalutazione, sospensione, conclusione | 46 | 189 | 189 | 10-14 |
| C, ore erogate per struttura e anno | 17 | 94 | 94 | 15-16 |

## File

- [fields.json](fields.json): trascrizione letterale delle tabelle del PDF.
- [Schema operativo](../../../schemas/operational/SIAR/2026-11-03.runtime-candidate.1/flow.json).
- [traceability.md](traceability.md): requisito, fonte, primitiva, stato e test.
- [decisions.md](decisions.md): decisioni, ambiguità e gap della DSL.
- `tests/siar_schema.rs` e `tests/fixtures/SIAR/cases.json`: test con soli dati sintetici.

`python3 docs/verification/generate_siar_schema.py` confronta schema,
copia nel bundle, matrice e record di prova con trascrizione e formalizzazione;
`--write` li riscrive. Dopo una riscrittura va aggiornato l'hash in
`bundles/embedded/MANIFEST.json`.

## Convenzioni

Il PDF non numera i campi. Gli ID seguono l'ordine della fonte, con prefisso 1
per A, 2 per B e 3 per C, come in CAD.

Il PDF SIAR non dice come riempire i campi. Valgono le regole che la stessa
Regione scrive nei tracciati SIOC e Hospice di novembre 2026, già adottate
dall'importer (D-18 di M-FLUSSI): alfanumerici a sinistra con spazi, numerici a destra con
zeri, spazi se il campo non è valorizzato. Stato: DERIVATA.

I tipi della fonte sono corretti dove il contenuto li smentisce. I codici ICD e
la durata media `0,5` sono tipizzati N ma contengono lettere o virgola, quindi
sono alfanumerici; ADI usa già AN per ICD-10-IM. La data di nascita è tipizzata
N con formato GGMMAAAA, quindi è una data.

## Vincolo del motore sulle condizioni locali

Una presenza condizionale o una regola locale che risulta indeterminata ferma
l'intera esecuzione con un errore tecnico. Per questo ogni condizione locale
dello schema controlla prima che i campi letti siano valorizzati. Il controllo
sull'età (campo 1.41) può restare indeterminato anche con una data non valida:
passa quindi dalla seconda passata, tramite un join del record con sé stesso, e
in LocalOnly non viene eseguito.

## Completezza

- Campi censiti: 140 su 140.
- Regole eseguibili oltre ai controlli di campo: 10 in A, 7 in B.
- Primitive nuove: `unique_keys`, generica e facoltativa, approvata dall'autore (D-18).
- LocalOnly controlla un solo tracciato. Full passa sempre dal servizio storico,
  con archivio, trimestre e approvazione, come in CAD (D-15).
- I codici ICD-10 sono cercati nella tabella ministeriale 2025 Delta 1.0, Testo Revisionato (D-09).

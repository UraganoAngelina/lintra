# COT novembre 2026: formalizzazione del tracciato regionale

Stato al 23 dicembre 2026: candidato operativo incluso nel bundle, provato solo con dati
sintetici. Non è FROZEN.

Fonti:

- `COT_Tracciato_regionale_ICD10_202611.pdf`, novembre 2026, 8 pagine, SHA-256
  `c50433675424769e8511e843295dc6696e380d1279e8571145bbf5d97b16c90c`: campi, codici e
  obblighi.
- Decreto 58 del 17 luglio 2025, allegato B, 5 pagine, in `schemas/xlsx/Flusso COT.pdf`,
  SHA-256 `ed127528d0fef5cf71605f3abdf467fa63afbfff13aabb1fe3a65c8ec28f7ce8`: relazioni fra i
  tracciati e periodicità, che il PDF di novembre non riporta. È una scansione, letta a video.

| Tracciato | Campi | Byte | Pagine |
|---|---:|---:|---|
| A, dati anagrafici | 17 | 163 | 1-3 |
| B, segnalazione | 15 | 85 | 4-5 |
| C, proposte di setting assistenziali | 27 | 83 | 6-8 |

## File

- [fields.json](fields.json): trascrizione letterale delle tabelle del PDF, 59 campi.
- [Schema operativo](../../../schemas/operational/COT/2026-11.runtime-candidate.1/flow.json).
- [traceability.md](traceability.md): requisito, fonte, primitiva, stato e test.
- [decisions.md](decisions.md): decisioni, punti da confermare ed estensione della DSL.
- `tests/cot_schema.rs` e `tests/fixtures/COT/`: test con soli dati sintetici.

`python3 docs/verification/generate_cot_schema.py` confronta schema, copia nel bundle,
matrice e record di prova con trascrizione e formalizzazione; `--write` li riscrive. Dopo
una riscrittura va aggiornato l'hash in `bundles/embedded/MANIFEST.json`.

## Come si esegue

Il controllo completo richiede i tre file, l'azienda (`azienda`, tre cifre, per esempio 503),
l'anno (`anno`) e il trimestre (`trimestre`, da 1 a 4) dell'invio. Nel desktop i tre campi
compaiono in Analisi scegliendo COT e «Flusso completo (Full)».

Serve anche un archivio storico. La prima volta si crea in Storico, con la chiave di
protezione, e si chiama `storico-cot`. Se il controllo riesce l'invio viene approvato e
aggiunto all'archivio, come per CAD e SIAR. Da riga di comando `lintra history preview`
mostra il confronto con l'archivio senza approvare l'invio.

Il controllo su un solo tracciato verifica i campi. Non verifica le date, il periodo, le
chiavi, lo storico e la corrispondenza fra i file.

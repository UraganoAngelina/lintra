# HOSPICE novembre 2026: formalizzazione del tracciato regionale

Stato al 23 dicembre 2026: candidato operativo incluso nel bundle, provato solo con dati
sintetici. Dello storico controlla solo l'unicità delle chiavi fra trimestri, come deciso per
ora dall'autore ([decisions.md](decisions.md), D-01). Non è FROZEN.

Fonte: `Hospice_Tracciato_regionale_ICD10_202611.pdf`, novembre 2026, 12 pagine, SHA-256
`ffb3c06473103ebbc9d916df0ac5b1b1e97452e10317a8a4da06fb2da016af8b`.

| Tracciato | Campi | Byte | Pagine |
|---|---:|---:|---|
| 1, dati anagrafici assistito | 23 | 263 | 4-6 |
| 2, presa in carico e attività | 23 | 156 | 7-9 |

I campi conservano il numero stampato nel PDF, da 1 a 46. Le regole generali sono a pagina
3, le tabelle dei segni e sintomi alle pagine 10-12.

## File

- [fields.json](fields.json): trascrizione letterale delle tabelle del PDF, 46 campi.
- [Schema operativo](../../../schemas/operational/HOSPICE/2026-11.runtime-candidate.1/flow.json).
- [traceability.md](traceability.md): requisito, fonte, primitiva, stato e test.
- [decisions.md](decisions.md): decisioni, punti aperti ed estensioni della DSL.
- `tests/hospice_schema.rs` e `tests/fixtures/HOSPICE/`: test con soli dati sintetici.

`python3 docs/verification/generate_hospice_schema.py` confronta schema, copia nel bundle,
matrice e record di prova con trascrizione e formalizzazione; `--write` li riscrive. Dopo
una riscrittura va aggiornato l'hash in `bundles/embedded/MANIFEST.json`.

## Come si esegue

Il controllo completo richiede i due file, l'azienda (`azienda`, sei cifre), l'anno (`anno`) e
il trimestre (`trimestre`, da 1 a 4) dell'invio. Nel desktop i tre campi compaiono in Analisi
scegliendo HOSPICE e «Flusso completo (Full)».

Serve anche un archivio storico. La prima volta si crea in Storico, con la chiave di
protezione, e si chiama `storico-hospice`. Se il controllo riesce l'invio viene approvato e
aggiunto all'archivio, come per CAD, SIAR e SIOC. Da riga di comando si usa
`lintra history preview`; `validate-flow` rifiuta gli schemi con storico.

Il controllo su un solo tracciato verifica i campi, ma non le date, il periodo, lo storico e
la corrispondenza fra i due file.

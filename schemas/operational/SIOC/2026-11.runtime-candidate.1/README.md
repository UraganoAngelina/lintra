# SIOC 2026-11, candidato runtime 1

Tracciati 1, 2 e 3 del tracciato regionale SIOC di novembre 2026, con ICD-10-IM e CIPI,
per le dimissioni dal 1° gennaio 2027. È la versione predefinita di SIOC nel bundle
incorporato; per le dimissioni del 2026 si sceglie
[quella di aprile](../2026-04-20.cross-run-monthly.1/README.md).

`flow.json` è generato da `docs/verification/generate_sioc_schema.py`: non va modificato
a mano. Le tabelle in `data/` sono generate da `docs/verification/build_icd10_membership.py`.

Fonti delle tabelle, distribuite con licenza CC BY-NC-ND 4.0:

- Ministero della Salute e Regione Autonoma Friuli-Venezia Giulia, Tabella di transcodifica
  generale ICD-9-CM/ICD-10-IM, versione 2025 (Delta 1.0 - TR).
- Ministero della Salute, Elenco sistematico CIPI, versione 2025 (Delta 1.0 - 1° dicembre
  2026).

Decisioni, limiti e test sono in
[docs/normative/sioc/2026-11](../../../../docs/normative/sioc/2026-11/README.md).

Nell'app desktop usa l'archivio storico `storico-sioc-2026-11`, che nasce come quello di
aprile con l'approvazione di un gennaio vuoto. È un candidato, non è FROZEN.

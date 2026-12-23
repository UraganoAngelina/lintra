# COT 2026-11, candidato runtime 1

Tracciati A, B e C del flusso regionale COT di novembre 2026, con ICD-10-IM, per le
transizioni chiuse dal 1° gennaio 2027. È l'unica versione di COT nel bundle incorporato.

`flow.json` è generato da `docs/verification/generate_cot_schema.py`: non va modificato a
mano. La tabella in `data/` è generata da `docs/verification/build_icd10_membership.py`.

Fonte della tabella, distribuita con licenza CC BY-NC-ND 4.0: Ministero della Salute e
Regione Autonoma Friuli-Venezia Giulia, Tabella di transcodifica generale
ICD-9-CM/ICD-10-IM, versione 2025 (Delta 1.0 - TR).

Decisioni, limiti e test sono in [docs/normative/cot](../../../../docs/normative/cot/README.md).
È un candidato, non è FROZEN.

# CAD/ADI 2026-11, candidato runtime 1

Tracciato regionale ADI di novembre 2026 con i codici ICD-10, da usare dal primo
trimestre 2027. È la versione predefinita di CAD nel bundle incorporato.

`flow.json` è generato dal [candidato 2 del 2024-06](../2024-06.runtime-candidate.2/README.md)
con `docs/verification/generate_adi_schema.py`: non va modificato a mano. Le tabelle
in `data/` sono generate da `docs/verification/build_icd10_membership.py`.

Decisioni, differenze campo per campo e test sono in
[adi-2026-11.md](../../../../docs/normative/cad/adi-2026-11.md).

Nell'app desktop usa l'archivio storico `storico-cad-2026-11`, separato da quello
del formato 2024-06. È un candidato, non è FROZEN.

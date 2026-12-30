# CAD 2024-06, candidato runtime 2

È il formato CAD fino al quarto trimestre 2026 compreso. Uguale al
[candidato 1](../2024-06.runtime-candidate.1/README.md), tranne la versione e
queste decisioni dell'autore del 22 e 23 dicembre 2026:

- nel campo A 1.1 e nel parametro `sending_ulss` si aggiungono alle ULSS 501-509
  le aziende 901 (AOPD), 912 (AOUIVR) e 952 (IOV);
- nei tracciati C e D il progressivo record è univoco nel file (`unique_keys`,
  `E_CAD_DUPLICATE_PROGRESSIVE`). Più accessi dello stesso evento restano validi,
  ognuno con il proprio progressivo;
- B1 2.7 ammette il motivo di conclusione 96, per le chiusure al 31/12/2026 (ADI-07);
- se A 1.3, B1 2.3, B1 2.27 o C 4.5 è vuoto, l'errore riguarda il singolo record.
  Nel candidato 1 l'intera esecuzione si ferma con un errore tecnico (ADI-06).

Le decisioni ADI sono in
[adi-2026-11.md](../../../../docs/normative/cad/adi-2026-11.md). Il test
`candidate_2_changes_only_what_its_readme_lists` verifica che non ci siano altre
differenze.

È una versione nuova perché lo storico accetta solo invii con la stessa versione
e lo stesso hash dello schema. Gli archivi approvati con il candidato 1 si
continuano a usare con il candidato 1.

È nel bundle incorporato accanto al candidato 1. La versione predefinita è quella
di [novembre 2026](../2026-11.runtime-candidate.1/README.md): per un trimestre del
2026 questa va scelta a mano.

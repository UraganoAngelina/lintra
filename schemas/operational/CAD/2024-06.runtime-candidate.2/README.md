# CAD 2024-06, candidato runtime 2

Uguale al [candidato 1](../2024-06.runtime-candidate.1/README.md), tranne la
versione e due decisioni dell'autore del 22 dicembre 2026:

- nel campo A 1.1 e nel parametro `sending_ulss` si aggiungono alle ULSS 501-509
  le aziende 901 (AOPD), 912 (AOUIVR) e 952 (IOV);
- nei tracciati C e D il progressivo record è univoco nel file (`unique_keys`,
  `E_CAD_DUPLICATE_PROGRESSIVE`). Più accessi dello stesso evento restano validi,
  ognuno con il proprio progressivo.

Il test `candidate_2_changes_only_companies_and_access_progressives` verifica che
non ci siano altre differenze.

È una versione nuova perché lo storico accetta solo invii con la stessa versione
e lo stesso hash dello schema. Gli archivi approvati con il candidato 1 si
continuano a usare con il candidato 1.

È nel bundle incorporato accanto al candidato 1 ed è la versione predefinita.

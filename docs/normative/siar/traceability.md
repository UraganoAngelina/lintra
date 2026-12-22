# SIAR: matrice di tracciabilità

Generata da `docs/verification/generate_siar_schema.py`. Fonte: `SIAR_Tracciato_Regionale_ICD10_202611.pdf`, pagina e posizione iniziale.
Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO, GAP DSL. I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).
Posizioni come inizio/lunghezza; «→ schema» indica lo spostamento deciso in D-04.
I test sono casi di `tests/fixtures/SIAR/cases.json` o funzioni di `tests/siar_schema.rs`.

## Tracciato A: 77 campi, 257 byte

Chiave: 1.4, 1.5, 1.6, 1.7, 1.68. Primitiva `record_key`. Campi marcati nella fonte modificati per decisione dell'autore, D-02. Test: `chiavi`.

Univoco nel tracciato: 1.68, `E_SIAR_DUPLICATE_EVENT`. Primitiva `unique_keys`. Stato CONFERMATA, D-18. Test: `univocita_di_evento_e_progressivo`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 1.1 | p. 1, pos. 1/3, AN | Regione di residenza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | a_residente_estero, a_estero_comune_italiano, ogni_campo_obbligatorio_vuoto |
| 1.2 | p. 1, pos. 4/3, AN | Azienda sanitaria di residenza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | a_residente_estero, a_estero_comune_italiano, a_estero_solo_azienda, ogni_campo_obbligatorio_vuoto |
| 1.3 | p. 1, pos. 7/6, AN | Comune di residenza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | a_residente_estero, a_senza_fissa_dimora, a_comune_non_valido, ogni_campo_obbligatorio_vuoto |
| 1.4 | p. 1, pos. 13/3, AN | Regione di erogazione | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | ogni_campo_obbligatorio_vuoto |
| 1.5 | p. 1, pos. 16/3, AN | Azienda sanitaria di erogazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-17 | a_azienda_901, a_azienda_912, a_azienda_952, a_azienda_902, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.6 | p. 1, pos. 19/6, AN | Struttura erogatrice | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 1.7 | p. 1, pos. 25/8, D | Data apertura PIC | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | a_riapertura_prima_del_2027, a_pic_2026_icd9, a_pic_2026_senza_icd9, a_pic_2027_primo_giorno, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.8 | p. 1, pos. 33/3, N | Percentuale a carico del SSN | FAC → `optional` | CONFERMATA | `numeric_range` | CONFERMATA |  | a_percentuale_limiti_0, a_percentuale_limiti_100, a_percentuale_101, ogni_campo_numerico_o_data |
| 1.9 | p. 1, pos. 36/1, N | Pianificazione condivisa delle cure in cartella/fascicolo | FAC → `optional` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.10 | p. 1, pos. 37/8, D | Data valutazione iniziale | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.11 | p. 1, pos. 45/6, N | Patologia principale | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `regex` | CONFERMATA | D-06, D-09 | a_riapertura_prima_del_2027, a_pic_2026_icd9, a_pic_2027_con_icd9 |
| 1.12 | p. 1, pos. 51/6, N | Patologia concomitante | FAC → `optional` + `forbidden_if` | CONFERMATA | `regex` | CONFERMATA | D-06, D-09 | a_pic_2027_con_icd9 |
| 1.13 | p. 1, pos. 57/1, N | Presenza di un caregiver | FAC → `optional` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.14 | p. 1, pos. 58/1, N | Utilizzo di dispositivi/protesi/ ortesi | FAC → `optional` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.15 | p. 1, pos. 59/2, AN | Ambito di intervento previsto dal PRI - 1 | OBB → `required` | CONFERMATA | `regex` | DERIVATA | D-10 | ogni_campo_obbligatorio_vuoto |
| 1.16 | p. 1, pos. 61/2, AN | Ambito di intervento previsto dal PRI - 2 | FAC → `optional` | CONFERMATA | `regex` | DERIVATA | D-10 | a_ambito_icf_non_valido |
| 1.17 | p. 1, pos. 63/2, AN | Ambito di intervento previsto dal PRI - 3 | FAC → `optional` | CONFERMATA | `regex` | DERIVATA | D-10 | a_valido |
| 1.18 | p. 1, pos. 65/2, AN | Ambito di intervento previsto dal PRI - 4 | FAC → `optional` | CONFERMATA | `regex` | DERIVATA | D-10 | a_valido |
| 1.19 | p. 1, pos. 67/2, AN | Ambito di intervento previsto dal PRI - 5 | FAC → `optional` | CONFERMATA | `regex` | DERIVATA | D-10 | a_valido |
| 1.20 | p. 1, pos. 69/2, AN | Ambito di intervento previsto dal PRI - 6 | FAC → `optional` | CONFERMATA | `regex` | DERIVATA | D-10 | a_valido |
| 1.21 | p. 2, pos. 71/2, N | Scala utilizzata per classificazione disabilità - 1 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.22 | p. 2, pos. 73/5, AN | Esito rilevazione della disabilità in ingresso - 1 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_valido |
| 1.23 | p. 2, pos. 78/2, N | Scala utilizzata per classificazione disabilità - 2 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.24 | p. 2, pos. 80/5, AN | Esito rilevazione della disabilità in ingresso - 2 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_valido |
| 1.25 | p. 3, pos. 85/2, N | Scala utilizzata per classificazione disabilità - 3 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.26 | p. 3, pos. 87/5, AN | Esito rilevazione della disabilità in ingresso - 3 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_valido |
| 1.27 | p. 3, pos. 92/2, N | Scala utilizzata per classificazione disabilità - 4 | FAC → `optional` + `required_if` | DERIVATA | `allowed_values` | CONFERMATA | D-10 | a_esito_4_con_scala, full_uscita_4_con_scala, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.28 | p. 3, pos. 94/5, AN | Esito rilevazione della disabilità in ingresso - 4 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_esito_4_senza_scala, a_esito_4_con_scala |
| 1.29 | p. 4, pos. 99/2, N | Scala utilizzata per classificazione disabilità - 5 | FAC → `optional` + `required_if` | DERIVATA | `allowed_values` | CONFERMATA | D-10 | a_esito_5_con_scala, full_uscita_5_con_scala, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.30 | p. 4, pos. 101/5, AN | Esito rilevazione della disabilità in ingresso - 5 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_esito_5_senza_scala, a_esito_5_con_scala |
| 1.31 | p. 4, pos. 106/2, N | Scala utilizzata per classificazione disabilità - 6 | FAC → `optional` + `required_if` | DERIVATA | `allowed_values` | CONFERMATA | D-10 | a_esito_6_con_scala, full_uscita_6_con_scala, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.32 | p. 4, pos. 108/5, AN | Esito rilevazione della disabilità in ingresso - 6 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_esito_6_senza_scala, a_esito_6_con_scala |
| 1.33 | p. 4, pos. 113/3, N | Durata complessiva prevista dal PRI | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | a_durata_pri_365, a_durata_pri_366, a_durata_pri_0, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.34 | p. 4, pos. 116/4, N | Ore di trattamento totali previste dal PRI | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | a_ore_pri_0, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.35 | p. 4, pos. 120/20, AN | Identificativo dell'assistito | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_codice_provvisorio_11_cifre, a_codice_provvisorio_10_cifre, ogni_campo_obbligatorio_vuoto |
| 1.36 | p. 4, pos. 140/1, N | Tipologia dell'identificativo utente | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-12 | a_codice_provvisorio_11_cifre, a_codice_provvisorio_10_cifre, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.37 | p. 4, pos. 141/8, N | Data di nascita | OBB → `required` | CONFERMATA | `date` | DERIVATA |  | full_17_anni_senza_responsabilita, full_17_anni_con_responsabilita, full_18_anni, full_data_di_nascita_errata, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.38 | p. 5, pos. 149/1, N | Genere | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.39 | p. 5, pos. 150/2, A | Cittadinanza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | a_cittadinanza_mancante, a_cittadinanza_minuscola, ogni_campo_obbligatorio_vuoto |
| 1.40 | p. 5, pos. 152/2, N | Stato civile | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.41 | p. 5, pos. 154/1, N | Responsabilità genitoriale | NBB → `optional` | CONFERMATA | `allowed_values` | CONFERMATA |  | full_17_anni_con_responsabilita, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.42 | p. 5, pos. 155/1, N | Titolo di studio | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.43 | p. 5, pos. 156/1, N | Condizione Professionale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.44 | p. 6, pos. 157/1 → schema 157/2, N | Soggetto richiedente | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-04 | a_richiedente_10_due_cifre, a_richiedente_zero_a_sinistra, a_richiedente_spazio_a_sinistra, a_richiedente_spazio_a_destra, a_richiedente_11, a_richiedente_vuoto, a_riapertura_prima_del_2027, icd10_riapertura_categoria, icd10_riapertura_massimo_dettaglio, icd10_riapertura_inesistente, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.45 | p. 6, pos. 158/1 → schema 159/1, N | Setting assistenziale di erogazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.46 | p. 6, pos. 159/1 → schema 160/1, N | Livello di Autonomia | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | a_dipendente_si_sposta_da_solo, a_dipendente_assistito, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.47 | p. 6, pos. 160/1 → schema 161/1, N | Grado mobilità | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | a_dipendente_si_sposta_da_solo, a_dipendente_assistito, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.48 | p. 6, pos. 161/1 → schema 162/1, N | Disturbi cognitivi | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.49 | p. 6, pos. 162/1 → schema 163/1, N | Disturbi comportamentali | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.50 | p. 6, pos. 163/1 → schema 164/1, N | Comunicazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.51 | p. 6, pos. 164/1 → schema 165/1, N | Area sensoriale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.52 | p. 7, pos. 165/1 → schema 166/1, N | Bisogni internistico- assistenziali | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.53 | p. 7, pos. 166/1 → schema 167/1, N | Stabilità clinica | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.54 | p. 7, pos. 167/1 → schema 168/1, N | Supporto sociale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.55 | p. 7, pos. 168/1 → schema 169/1, N | Professionista coinvolto - MMG/PLS | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.56 | p. 7, pos. 169/1 → schema 170/1, N | Professionista coinvolto - Medico specialista | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.57 | p. 7, pos. 170/1 → schema 171/1, N | Professionista coinvolto - Infermiere | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.58 | p. 7, pos. 171/1 → schema 172/1, N | Professionista coinvolto - Operatore socio- sanitario | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.59 | p. 7, pos. 172/1 → schema 173/1, N | Professionista coinvolto - Fisioterapista | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.60 | p. 7, pos. 173/1 → schema 174/1, N | Professionista coinvolto - Logopedista | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.61 | p. 7, pos. 174/1 → schema 175/1, N | Professionista coinvolto - Terapista della neuro e psicomotricità dell'età evolutiva | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.62 | p. 7, pos. 175/1 → schema 176/1, N | Professionista coinvolto - Terapista occupazionale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.63 | p. 7, pos. 176/1 → schema 177/1, N | Professionista coinvolto - Psicologo/a | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.64 | p. 7, pos. 177/1 → schema 178/1, N | Professionista coinvolto - Assistente Sociale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.65 | p. 8, pos. 178/1 → schema 179/1, N | Professionista coinvolto - Educatore professionale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.66 | p. 8, pos. 179/1 → schema 180/1, N | Professionista coinvolto - Altri professionisti sanitari | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.67 | p. 8, pos. 180/30 → schema 181/30, AN | Professionista coinvolto - Altri professionisti sanitari | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_valido |
| 1.68 | p. 8, pos. 210/12 → schema 211/12, N | Identificativo dell'evento | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.69 | p. 8, pos. 222/2 → schema 223/2, AN | Contesto di provenienza | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.70 | p. 8, pos. 224/8 → schema 225/8, D | Data richiesta accoglimento | NBB → `optional` | LIMITE ACCETTATO | `date` | CONFERMATA | D-11 | ogni_campo_numerico_o_data |
| 1.71 | p. 8, pos. 232/2 → schema 233/2, N | Area funzionale (ADL) | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `numeric` | CONFERMATA | D-11 | ogni_campo_numerico_o_data |
| 1.72 | p. 8, pos. 234/2 → schema 235/2, N | Area mobilità | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `numeric` | CONFERMATA | D-11 | ogni_campo_numerico_o_data |
| 1.73 | p. 8, pos. 236/2 → schema 237/2, N | Area cognitiva | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `numeric` | CONFERMATA | D-11 | ogni_campo_numerico_o_data |
| 1.74 | p. 8, pos. 238/2 → schema 239/2, N | SUPPORTO DELLA RETE SOCIALE | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `allowed_values` | CONFERMATA | D-11 | ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.75 | p. 8, pos. 240/3 → schema 241/3, AN | Azienda ULSS pagante | NBB → `optional` | LIMITE ACCETTATO | `regex` | CONFERMATA | D-10, D-11 | a_valido |
| 1.76 | p. 9, pos. 243/7 → schema 244/7, N | Patologia principale ICD-10 | OBB → `optional` + `required_if` | CONFERMATA | `regex` | CONFERMATA | D-06, D-09 | a_riapertura_prima_del_2027, a_pic_2026_icd9, a_pic_2026_senza_icd9, a_pic_2027_senza_icd10, icd10_con_punto, icd10_inesistente, icd10_categoria_non_ammessa, icd10_riapertura_categoria, icd10_riapertura_massimo_dettaglio, icd10_riapertura_inesistente, icd10_senza_punto |
| 1.77 | p. 9, pos. 250/7 → schema 251/7, N | Patologia concomitante ICD-10 | FAC → `optional` | CONFERMATA | `regex` | CONFERMATA | D-09 | a_icd10_con_spazio_interno, icd10_con_punto, icd10_inesistente, icd10_categoria_non_ammessa, icd10_riapertura_categoria, icd10_riapertura_massimo_dettaglio, icd10_riapertura_inesistente, icd10_senza_punto |

| Regola | Fonte | Primitive | Stato | Rif. | Test |
|---|---|---|---|---|---|
| SIAR-A-AUTONOMY-MOBILITY | A pos. 159, Note di compilazione, p. 6 | `condition_true` | CONFERMATA |  | a_dipendente_si_sposta_da_solo, a_dipendente_assistito |
| SIAR-A-PROVISIONAL-TAX-CODE | A pos. 140, Informazioni di dominio, p. 4 | `constraint` | CONFERMATA |  | a_codice_provvisorio_11_cifre, a_codice_provvisorio_10_cifre |
| SIAR-A-ABROAD-REGION | A pos. 1, 4 e 7, Informazioni di dominio, p. 1 | `condition_true`, `constraint` | DERIVATA | D-10 | a_residente_estero, a_estero_comune_italiano |
| SIAR-A-ABROAD-UNIT | A pos. 1 e 4, Informazioni di dominio, p. 1 | `condition_true` | DERIVATA | D-10 | a_residente_estero, a_estero_solo_azienda |
| SIAR-A-MINOR-GUARDIAN | A pos. 154, Note di compilazione, p. 5 | `field_present` | CONFERMATA |  | full_17_anni_senza_responsabilita, full_17_anni_con_responsabilita, full_18_anni, full_data_di_nascita_errata |
| SIAR-A-REOPENING-DATE | A pos. 157, Note di compilazione, p. 6 | `condition_true` | DERIVATA | D-04 | a_richiedente_10_due_cifre, a_riapertura_prima_del_2027 |
| SIAR-A-ICD10-MAIN | A pos. 243, Informazioni di dominio e Note di compilazione, p. 9 | `constraint` | CONFERMATA | D-09 | icd10_con_punto, icd10_inesistente, icd10_categoria_non_ammessa, icd10_senza_punto |
| SIAR-A-ICD10-MAIN-REOPENED | A pos. 243, Informazioni di dominio e Note di compilazione, p. 9 | `constraint` | DERIVATA | D-09 | icd10_riapertura_categoria, icd10_riapertura_massimo_dettaglio, icd10_riapertura_inesistente |
| SIAR-A-ICD10-SECONDARY | A pos. 250, Informazioni di dominio e Note di compilazione, p. 9 | `constraint` | CONFERMATA | D-09 | icd10_con_punto, icd10_inesistente, icd10_categoria_non_ammessa, icd10_senza_punto |
| SIAR-A-ICD10-SECONDARY-REOPENED | A pos. 250, Informazioni di dominio e Note di compilazione, p. 9 | `constraint` | DERIVATA | D-09 | icd10_riapertura_categoria, icd10_riapertura_massimo_dettaglio, icd10_riapertura_inesistente |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIAR-A-REOPENING-LINK | 1.44 | PIC riaperta e PIC precedente chiusa con 96: nessun campo le collega. | LIMITE ACCETTATO, D-14 |
| SIAR-A-EVENT-PATIENT | 1.68, 1.35 | Evento già approvato che passa a un altro assistito: non distinguibile da una correzione dell'identificativo. | LIMITE ACCETTATO, D-18 |
| SIAR-A-CONDITIONAL-WITHOUT-CONDITION | 1.70, 1.75 | NBB senza un campo che renda valutabile la condizione. | LIMITE ACCETTATO, D-11 |
| SIAR-A-CODE-TABLES | 1.1, 1.2, 1.3, 1.4, 1.6, 1.11, 1.12, 1.15, 1.16, 1.17, 1.18, 1.19, 1.20, 1.39, 1.75 | Solo controllo sintattico, per decisione dell'autore. | LIMITE ACCETTATO, D-10 |

## Tracciato B: 46 campi, 189 byte

Chiave: 2.1, 2.2, 2.3, 2.4, 2.5, 2.10, 2.32, 2.36, 2.38. Primitiva `record_key`. Campi marcati nella fonte modificati per decisione dell'autore, D-02. Test: `chiavi`.

Univoco nel tracciato: 2.39, `E_SIAR_DUPLICATE_PROGRESSIVE`. Primitiva `unique_keys`. Stato CONFERMATA, D-18. Test: `univocita_di_evento_e_progressivo`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 2.1 | p. 10, pos. 1/3, AN | Regione di erogazione | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | ogni_campo_obbligatorio_vuoto |
| 2.2 | p. 10, pos. 4/3, AN | Azienda sanitaria di erogazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-17 | b_azienda_901, b_azienda_912, b_azienda_952, b_azienda_902, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.3 | p. 10, pos. 7/6, AN | Struttura erogatrice | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | full_pic_diversa, ogni_campo_obbligatorio_vuoto |
| 2.4 | p. 10, pos. 13/8, D | Data apertura PIC | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.5 | p. 10, pos. 21/8, D | Data inizio trattamento | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.6 | p. 10, pos. 29/8, D | Data fine trattamento | FAC → `optional` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_numerico_o_data |
| 2.7 | p. 10, pos. 37/3, N | Durata complessiva del trattamento | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | b_durata_999, b_durata_0, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.8 | p. 10, pos. 40/4, N | Durata media giornaliera del trattamento | FAC → `optional` | CONFERMATA | `allowed_values` | DERIVATA | D-13 | b_durata_media_minima, b_durata_media_massima, b_durata_media_oltre, b_durata_media_quarto_ora, b_durata_media_zero, ogni_dominio_chiuso |
| 2.9 | p. 10, pos. 44/1, N | Eventuali trattamenti socio-riabilitativi | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | b_supporto_senza_trattamenti, b_nessun_supporto_senza_trattamenti, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.10 | p. 10, pos. 45/8, D | Data rivalutazione / valutazione finale | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.11 | p. 10, pos. 53/1, N | Motivo della valutazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.12 | p. 10, pos. 54/1, N | Conferma valutazione precedente | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | b_conferma_senza_rivalutazione, b_conferma_con_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.13 | p. 10, pos. 55/6, N | Patologia principale | NBB → `optional` + `forbidden_if` | CONFERMATA | `regex` | CONFERMATA | D-06, D-07, D-09 | b_pic_2027_con_icd9 |
| 2.14 | p. 10, pos. 61/6, N | Patologia concomitante | NBB → `optional` + `forbidden_if` | CONFERMATA | `regex` | CONFERMATA | D-06, D-07, D-09 | b_pic_2027_con_icd9 |
| 2.15 | p. 11, pos. 67/1, N | Livello di Autonomia | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_non_conferma_senza_autonomia, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.16 | p. 11, pos. 68/1, N | Grado mobilità | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.17 | p. 11, pos. 69/1, N | Disturbi cognitivi | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.18 | p. 11, pos. 70/1, N | Disturbi comportamentali | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.19 | p. 11, pos. 71/1, N | Comunicazione | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.20 | p. 11, pos. 72/1, N | Area sensoriale | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.21 | p. 11, pos. 73/1, N | Bisogni internistico- assistenziali | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.22 | p. 12, pos. 74/1, N | Stabilità clinica | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.23 | p. 12, pos. 75/1, N | Presenza di un caregiver | FAC → `optional` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.24 | p. 12, pos. 76/1, N | Supporto sociale | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | b_conferma_senza_rivalutazione, b_conferma_con_icd10, b_nessun_supporto_senza_trattamenti, b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.25 | p. 12, pos. 77/1, N | Utilizzo di dispositivi/protesi/ ortesi | FAC → `optional` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.26 | p. 12, pos. 78/5, AN | Esito rilevazione della disabilità in uscita - 1 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | b_conferma_con_esiti_e_svama |
| 2.27 | p. 12, pos. 83/5, AN | Esito rilevazione della disabilità in uscita - 2 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | b_valido |
| 2.28 | p. 12, pos. 88/5, AN | Esito rilevazione della disabilità in uscita - 3 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | b_valido |
| 2.29 | p. 12, pos. 93/5, AN | Esito rilevazione della disabilità in uscita - 4 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | full_uscita_4_senza_scala, full_uscita_4_con_scala |
| 2.30 | p. 12, pos. 98/5, AN | Esito rilevazione della disabilità in uscita - 5 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | full_uscita_5_senza_scala, full_uscita_5_con_scala |
| 2.31 | p. 12, pos. 103/5, AN | Esito rilevazione della disabilità in uscita - 6 | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | full_uscita_6_senza_scala, full_uscita_6_con_scala |
| 2.32 | p. 12, pos. 108/8, D | Data di inizio sospensione | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | b_senza_sospensione, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.33 | p. 12, pos. 116/8, D | Data di fine sospensione | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | b_senza_sospensione, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.34 | p. 13, pos. 124/1, N | Motivazione della sospensione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | b_senza_sospensione, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.35 | p. 13, pos. 125/8, D | Data riunione finale di equipe | OBB → `optional` | CONFERMATA | `date` | CONFERMATA | D-08 | b_riunione_dato_mancante, b_riunione_vuota, ogni_campo_numerico_o_data |
| 2.36 | p. 13, pos. 133/8, D | Data di conclusione | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | b_chiusura_96_al_31122026, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.37 | p. 13, pos. 141/2, N | Modalità di conclusione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | b_chiusura_96_al_31122026, b_chiusura_96_altra_data, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.38 | p. 13, pos. 143/12, N | Identificativo dell'evento | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | full_evento_assente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.39 | p. 13, pos. 155/12, N | Chiave progressivo record | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.40 | p. 13, pos. 167/2, N | Area funzionale (ADL) | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `numeric` | CONFERMATA | D-11 | b_conferma_con_esiti_e_svama, ogni_campo_numerico_o_data |
| 2.41 | p. 13, pos. 169/2, N | Area mobilità | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `numeric` | CONFERMATA | D-11 | b_conferma_con_esiti_e_svama, ogni_campo_numerico_o_data |
| 2.42 | p. 14, pos. 171/2, N | Area cognitiva | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `numeric` | CONFERMATA | D-11 | b_conferma_con_esiti_e_svama, ogni_campo_numerico_o_data |
| 2.43 | p. 14, pos. 173/2, N | SUPPORTO DELLA RETE SOCIALE | NBB (in presenza di SVAMA) → `optional` | CONFERMATA | `allowed_values` | CONFERMATA | D-11 | b_conferma_con_esiti_e_svama, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.44 | p. 14, pos. 175/1, N | Esiti funzionali al congedo "Ef" | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-03 | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.45 | p. 14, pos. 176/7, N | Patologia principale ICD-10 | NBB → `optional` + `forbidden_if` | CONFERMATA | `regex`, `reference_data` | CONFERMATA | D-07, D-09 | b_conferma_con_icd10, icd10_con_punto, icd10_inesistente, icd10_categoria_non_ammessa, icd10_senza_punto |
| 2.46 | p. 14, pos. 183/7, N | Patologia concomitante ICD-10 | NBB → `optional` + `forbidden_if` | CONFERMATA | `regex`, `reference_data` | CONFERMATA | D-07, D-09 | b_conferma_con_icd10, icd10_con_punto, icd10_inesistente, icd10_categoria_non_ammessa, icd10_senza_punto |

| Regola | Fonte | Primitive | Stato | Rif. | Test |
|---|---|---|---|---|---|
| SIAR-B-SOCIAL-SUPPORT | B pos. 44, Note di compilazione, p. 10 | `condition_true` | CONFERMATA |  | b_supporto_senza_trattamenti, b_nessun_supporto_senza_trattamenti |
| SIAR-B-CODING-CLOSURE-DATE | B pos. 141, Note di compilazione, p. 13 | `condition_true` | DERIVATA | D-04 | b_chiusura_96_al_31122026, b_chiusura_96_altra_data |
| SIAR-B-PARENT-EVENT | A pos. 210 e B pos. 143, Informazioni di dominio, p. 8 e 13 | `record_exists` | CONFERMATA | D-05 | full_evento_presente, full_evento_assente |
| SIAR-B-SAME-PIC | Campi chiave comuni, A pos. 13-25 e B pos. 1-13 | `field_compare` | DERIVATA | D-05 | full_evento_presente, full_pic_diversa |
| SIAR-B-EXIT-SCALE-4 | B pos. 93, Informazioni di dominio, p. 12 | `field_present` | DERIVATA | D-10 | full_uscita_4_senza_scala, full_uscita_4_con_scala |
| SIAR-B-EXIT-SCALE-5 | B pos. 98, Informazioni di dominio, p. 12 | `field_present` | DERIVATA | D-10 | full_uscita_5_senza_scala, full_uscita_5_con_scala |
| SIAR-B-EXIT-SCALE-6 | B pos. 103, Informazioni di dominio, p. 12 | `field_present` | DERIVATA | D-10 | full_uscita_6_senza_scala, full_uscita_6_con_scala |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIAR-B-RENUMBERED-RECORD | 2.39 | Stesso record rinviato con un altro progressivo: non distinguibile da un record nuovo. | LIMITE ACCETTATO, D-18 |
| SIAR-B-CODE-TABLES | 2.1, 2.3, 2.13, 2.14 | Solo controllo sintattico, per decisione dell'autore. | LIMITE ACCETTATO, D-10 |

## Tracciato C: 17 campi, 94 byte

Chiave: 3.1, 3.2, 3.3, 3.4. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 3.1 | p. 15, pos. 1/4, N | Anno di erogazione | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.2 | p. 15, pos. 5/3, AN | Regione di erogazione | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-10 | ogni_campo_obbligatorio_vuoto |
| 3.3 | p. 15, pos. 8/3, AN | Azienda sanitaria di erogazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-17 | c_azienda_901, c_azienda_912, c_azienda_952, c_azienda_902, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.4 | p. 15, pos. 11/6, AN | Struttura erogatrice | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 3.5 | p. 15, pos. 17/6, N | Ore totali erogate - MMG/PLS | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | c_ore_dato_mancante, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.6 | p. 15, pos. 23/6, N | Ore totali erogate - Medici specialistici | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | c_ore_zero, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.7 | p. 15, pos. 29/6, N | Ore totali erogate - Infermieri | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.8 | p. 15, pos. 35/6, N | Ore totali erogate - Operatori socio-sanitari | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.9 | p. 15, pos. 41/6, N | Ore totali erogate - Fisioterapisti | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.10 | p. 15, pos. 47/6, N | Ore totali erogate - Logopedisti | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.11 | p. 16, pos. 53/6, N | Ore totali erogate - Terapisti della neuro e psicomotricità dell'età evolutiva | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.12 | p. 16, pos. 59/6, N | Ore totali erogate - Tecnici della riabilitazione psichiatrica | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.13 | p. 16, pos. 65/6, N | Ore totali erogate - Terapisti occupazionali | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.14 | p. 16, pos. 71/6, N | Ore totali erogate - Psicologi | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.15 | p. 16, pos. 77/6, N | Ore totali erogate - Assistenti Sociali | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.16 | p. 16, pos. 83/6, N | Ore totali erogate - Educatori professionali | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.17 | p. 16, pos. 89/6, N | Ore totali erogate - Altri professionisti sanitari | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIAR-C-CODE-TABLES | 3.2, 3.4 | Solo controllo sintattico, per decisione dell'autore. | LIMITE ACCETTATO, D-10 |

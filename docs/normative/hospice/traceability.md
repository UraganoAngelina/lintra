# HOSPICE novembre 2026: matrice di tracciabilità

Generata da `docs/verification/generate_hospice_schema.py`. Fonte: `Hospice_Tracciato_regionale_ICD10_202611.pdf`, pagina e posizione iniziale.
Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO. I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).
I test sono casi di `tests/fixtures/HOSPICE/cases.json` o funzioni di `tests/hospice_schema.rs`.

## Regole generali, p. 3, e allegati

| Requisito | Fonte | Primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|
| Alfanumerici a sinistra con spazi; vuoti a spazi | regola 1 | `right_pad`, `missing_value: spaces` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| Numerici a destra con zeri; vuoti a spazi | regola 2 | `left_pad`, `missing_value: spaces` | CONFERMATA |  | ogni_campo_numerico_o_data, punteggi_vuoti, karnofsky_zero |
| Importi con due decimali e punto | regola 3 | `decimal` in 25 | CONFERMATA | D-10 | tariffa_con_virgola, tariffa_senza_decimali |
| ICD-10-IM per le dimissioni dal 1° gennaio 2027 | regola 4 | `reference_data` in 29, 31-34 e 38-41 | CONFERMATA | D-05, D-06 | patologia_icd9 |
| Segni e sintomi più frequenti | tabelle 1 e 2, p. 10-12 | `reference_data` con `fallback_values` | CONFERMATA | D-05 | codici_delle_tabelle_allegate |
| Una chiave sola fra i trimestri di un’azienda | decisione dell’autore | `cross_run_validation` con `quarter_parameter`, `E_HOSPICE_KEY_ALREADY_SENT` | DERIVATA | D-01 | unicita_fra_trimestri |
| Una sola azienda per invio | decisione dell’autore | `namespace_bindings` su 17, `E_NAMESPACE_VALUE_MISMATCH` | DERIVATA | D-01 | una_azienda_per_invio |
| OBB, FAC, NBB | legenda | `required`, `optional`, `required_if` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |

## Tracciato 1: 23 campi, 263 byte

Chiave: 1, 18, 23, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|
| 1 | p. 4, pos. 1/20, AN | Identificativo univoco assistito per episodio di presa in carico | OBB → `required` | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 2 | p. 4, pos. 21/20, AN | Codice fiscale o altro codice identificativo utente | OBB → `required` | `alphanumeric` | CONFERMATA |  | tipo_9_senza_identificativo, ogni_campo_obbligatorio_vuoto |
| 3 | p. 4, pos. 41/1, AN | Tipo identificativo utente | OBB → `required` | `allowed_values` | CONFERMATA | D-07 | team_senza_istituzione, team_completa, tipo_9_senza_identificativo, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 4 | p. 4, pos. 42/28, AN | Codice istituzione pagatrice TEAM (tessera europea) | NBB obbligatorio se Tipo identificativo utente=4 → `optional` + `required_if` | `alphanumeric` | CONFERMATA | D-07 | team_completa, istituzione_senza_team |
| 5 | p. 4, pos. 70/28, AN | MPI | FAC → `optional` | `alphanumeric` | CONFERMATA |  | valido |
| 6 | p. 4, pos. 98/9, AN | Codice sanitario | FAC → `optional` | `alphanumeric` | CONFERMATA |  | valido |
| 7 | p. 5, pos. 107/30, AN | Cognome | OBB → `required` | `regex` | CONFERMATA | D-08 | cognome_minuscolo, cognome_accento_minuscolo, cognome_accentato, cognome_con_spazio, ogni_campo_obbligatorio_vuoto |
| 8 | p. 5, pos. 137/30, AN | Nome | OBB → `required` | `regex` | CONFERMATA | D-08 | nome_con_trattino, nome_con_cifra, ogni_campo_obbligatorio_vuoto |
| 9 | p. 5, pos. 167/8, D | Data di nascita | OBB → `required` | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 10 | p. 5, pos. 175/1, N | Genere | OBB → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 11 | p. 5, pos. 176/3, AN | Cittadinanza | OBB → `required` | `regex` | CONFERMATA | D-09 | apolide, ogni_campo_obbligatorio_vuoto |
| 12 | p. 5, pos. 179/1, N | Titolo studio | OBB → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 13 | p. 5, pos. 180/3, AN | Regione di Residenza | OBB → `required` | `regex` | CONFERMATA | D-09 | residenza_estera, residenza_estera_solo_regione, residenza_estera_comune_italiano, ogni_campo_obbligatorio_vuoto |
| 14 | p. 5, pos. 183/3, AN | Azienda Sanitaria di Residenza | OBB → `required` | `regex` | CONFERMATA | D-09 | residenza_estera, residenza_estera_comune_italiano, residenza_estera_solo_azienda, ogni_campo_obbligatorio_vuoto |
| 15 | p. 5, pos. 186/6, AN | Comune/Stato estero di Residenza | OBB → `required` | `regex` | CONFERMATA | D-09 | residenza_estera, residenza_estera_solo_comune, comune_di_cinque_cifre, ogni_campo_obbligatorio_vuoto |
| 16 | p. 5, pos. 192/3, AN | Regione di Erogazione | OBB → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 17 | p. 6, pos. 195/6, AN | Azienda Sanitaria erogatrice | OBB → `required` | `allowed_values` | CONFERMATA | D-09 | azienda_fuori_regione, azienda_fuori_elenco, azienda_ospedaliera_in_elenco, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 18 | p. 6, pos. 201/8, AN | Struttura erogatrice. Codice STS11 | OBB → `required` | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 19 | p. 6, pos. 209/15, AN | Struttura erogatrice. Codice MRA | FAC → `optional` | `alphanumeric` | CONFERMATA |  | valido |
| 20 | p. 6, pos. 224/8, D | Data di ricovero | OBB → `required` | `date` | CONFERMATA |  | ricovero_anno_precedente, dimissione_anno_precedente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 21 | p. 6, pos. 232/20, AN | Numero identificativo della TESSERA TEAM | FAC → `optional` | `alphanumeric` | CONFERMATA |  | team_completa |
| 22 | p. 6, pos. 252/8, D | Data scadenza tessera TEAM | FAC → `optional` | `date` | CONFERMATA |  | team_completa, ogni_campo_numerico_o_data |
| 23 | p. 6, pos. 260/4, N | Anno ricovero | OBB → `required` | `numeric` | CONFERMATA |  | anno_ricovero_diverso, ricovero_anno_precedente, dimissione_anno_precedente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| HOSPICE-1-ABROAD-REGION | 13, 14, 15, p. 5 | `condition_true`, `regex` | `E_HOSPICE_ABROAD_RESIDENCE` | CONFERMATA | D-04 | residenza_estera, residenza_estera_solo_regione, residenza_estera_comune_italiano |
| HOSPICE-1-ABROAD-UNIT | 13, 14, p. 5 | `allowed_values` | `E_HOSPICE_ABROAD_RESIDENCE` | CONFERMATA | D-04 | residenza_estera, residenza_estera_solo_azienda |
| HOSPICE-1-ABROAD-TOWN | 13, 15, p. 5 | `allowed_values` | `E_HOSPICE_ABROAD_RESIDENCE` | CONFERMATA | D-04 | residenza_estera, residenza_estera_solo_comune |
| HOSPICE-1-ADMISSION-YEAR | 23, 20, p. 6 | `substring_equals_derived_year` | `E_HOSPICE_ADMISSION_YEAR` | CONFERMATA | D-12 | anno_ricovero_diverso, ricovero_anno_precedente |
| HOSPICE-1-CARE | 1, 18, 23, p. 4 | `record_exists` | `E_RELATED_RECORD_MISSING` | DERIVATA | D-03 | presa_in_carico_senza_anagrafica, struttura_diversa |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| HOSPICE-1-CODE-TABLES | 11, 13, 14, 15, 18, 19 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| HOSPICE-1-IDENTIFIER | 2 | La fonte non descrive la forma dei codici né che cosa scrivere con tipo 9. | LIMITE ACCETTATO, D-07 |
| HOSPICE-1-RESIDENTS | 5, 6 | Previsti per i residenti in Veneto: la fonte non li vieta agli altri. | LIMITE ACCETTATO, D-07 |

## Tracciato 2: 23 campi, 156 byte

Chiave: 24, 45, 46, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|
| 24 | p. 7, pos. 1/20, AN | Identificativo univoco assistito per episodio di presa in carico | OBB → `required` | `alphanumeric` | CONFERMATA |  | presa_in_carico_senza_anagrafica, ogni_campo_obbligatorio_vuoto |
| 25 | p. 7, pos. 21/8, N | Tariffa giornaliera | OBB → `required` | `regex` | CONFERMATA | D-10 | tariffa_minima, tariffa_massima, tariffa_zero, tariffa_con_virgola, tariffa_senza_decimali, ogni_campo_obbligatorio_vuoto |
| 26 | p. 7, pos. 29/1, AN | Tipo struttura di provenienza | OBB → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 27 | p. 7, pos. 30/8, D | Data richiesta ricovero | OBB → `required` | `date` | CONFERMATA |  | ricovero_anno_precedente, richiesta_dopo_ricezione, date_tutte_uguali, dimissione_anno_precedente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 28 | p. 7, pos. 38/8, D | Data ricezione richiesta ricovero | OBB → `required` | `date` | CONFERMATA |  | ricovero_anno_precedente, ricezione_dopo_ricovero, date_tutte_uguali, dimissione_anno_precedente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 29 | p. 7, pos. 46/7, AN | Patologia responsabile | OBB → `required` | `reference_data` | CONFERMATA | D-05 | patologia_icd9, patologia_senza_punto, patologia_assente, patologia_generica_della_tabella_1, ogni_campo_obbligatorio_vuoto |
| 30 | p. 7, pos. 53/1, N | Motivo prevalente Ricovero | OBB → `required` | `allowed_values` | CONFERMATA |  | ss1_assente, motivi_non_clinici, motivo_non_clinico_assente, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 31 | p. 7, pos. 54/7, AN | Segno/Sintomo clinico non diversamente controllabile - SS1 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | ss1_assente, ss1_generico_della_tabella_1, ss1_fuori_tabella_1, ogni_campo_obbligatorio_vuoto |
| 32 | p. 7, pos. 61/7, AN | Segno/Sintomo clinico non diversamente controllabile - SS2 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | ss2_presente, ogni_campo_obbligatorio_vuoto |
| 33 | p. 8, pos. 68/7, AN | Motivo non clinico - MNC1 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | ss1_assente, motivi_non_clinici, motivo_non_clinico_inesistente, ogni_campo_obbligatorio_vuoto |
| 34 | p. 8, pos. 75/7, AN | Motivo non clinico - MNC2 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | motivi_non_clinici, ogni_campo_obbligatorio_vuoto |
| 35 | p. 8, pos. 82/2, N | Punteggio Karnofsky | FAC → `optional` | `allowed_values` | CONFERMATA |  | punteggi_vuoti, karnofsky_zero, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 36 | p. 8, pos. 84/2, N | Totale punteggio di priorita UVMD | FAC → `optional` | `numeric_range` | CONFERMATA |  | punteggi_vuoti, priorita_minima, priorita_massima, priorita_fuori_intervallo, priorita_zero, ogni_campo_numerico_o_data |
| 37 | p. 8, pos. 86/2, N | Totale punteggio STAS | FAC → `optional` | `numeric_range` | CONFERMATA |  | punteggi_vuoti, priorita_minima, priorita_massima, priorita_fuori_intervallo, priorita_zero, ogni_campo_numerico_o_data |
| 38 | p. 8, pos. 88/7, AN | Segno/sintomo clinico primario - SSP1 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | segno_primario_assente, ogni_campo_obbligatorio_vuoto |
| 39 | p. 8, pos. 95/7, AN | Segno/sintomo clinico primario - SSP2 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | segno_primario_assente, ogni_campo_obbligatorio_vuoto |
| 40 | p. 8, pos. 102/7, AN | Segno/sintomo clinico secondario - SSS1 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | segni_secondari_presenti, ogni_campo_obbligatorio_vuoto |
| 41 | p. 8, pos. 109/7, AN | Segno/sintomo clinico secondario- SSS2 | OBB → `required` | `reference_data` | CONFERMATA | D-02, D-05 | segni_secondari_presenti, ogni_campo_obbligatorio_vuoto |
| 42 | p. 9, pos. 116/20, AN | Macroprestazioni | OBB → `required` | `regex` | CONFERMATA | D-11 | macroprestazioni_nove, macroprestazioni_undici, macroprestazioni_con_zero, ogni_campo_obbligatorio_vuoto |
| 43 | p. 9, pos. 136/8, D | Data di dimissione | OBB → `required` | `date` | CONFERMATA |  | dimissione_prima_del_ricovero, date_tutte_uguali, dimissione_ultimo_giorno_del_trimestre, dimissione_trimestre_successivo, dimissione_quarto_trimestre, dimissione_anno_successivo, dimissione_anno_precedente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 44 | p. 9, pos. 144/1, AN | Modalità di dimissione | OBB → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 45 | p. 9, pos. 145/8, AN | Struttura erogatrice Codice STS11 | OBB → `required` | `alphanumeric` | CONFERMATA |  | struttura_diversa, ogni_campo_obbligatorio_vuoto |
| 46 | p. 9, pos. 153/4, N | Anno ricovero | OBB → `required` | `numeric` | CONFERMATA |  | anno_ricovero_diverso, ricovero_anno_precedente, dimissione_anno_precedente, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| HOSPICE-2-PATIENT | 24, 45, 46, p. 7 | `record_exists` | `E_RELATED_RECORD_MISSING` | CONFERMATA | D-12 | presa_in_carico_senza_anagrafica, struttura_diversa |
| HOSPICE-2-REQUEST-DATE | 27, p. 7; 28, p. 7 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-03 | richiesta_dopo_ricezione, date_tutte_uguali |
| HOSPICE-2-RECEPTION-DATE | 28, p. 7; 20, p. 6 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-03 | ricezione_dopo_ricovero, date_tutte_uguali |
| HOSPICE-2-DISCHARGE-DATE | 43, p. 9; 20, p. 6 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-03 | dimissione_prima_del_ricovero, date_tutte_uguali |
| HOSPICE-2-PERIOD | 43, p. 9 | `derived_compare` | `E_HOSPICE_REPORTING_PERIOD` | DERIVATA | D-01, G-01 | dimissione_ultimo_giorno_del_trimestre, dimissione_trimestre_successivo, dimissione_quarto_trimestre, dimissione_anno_successivo, dimissione_anno_precedente |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| HOSPICE-2-HISTORY | 24, 45, 46 | Altri controlli sullo storico, oltre all’unicità delle chiavi: per ora l’autore non li prevede. | LIMITE ACCETTATO, D-01 |
| HOSPICE-2-NON-CLINICAL | 30, 33, 34 | Coerenza fra motivo prevalente e motivi non clinici: l’autore non l’ha attivata. | LIMITE ACCETTATO, D-03 |
| HOSPICE-2-TARIFF-DATE | 25 | Tariffa vigente alla dimissione: tariffario non fornito. | LIMITE ACCETTATO, D-10 |

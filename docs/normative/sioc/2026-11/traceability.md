# SIOC novembre 2026: matrice di tracciabilità

Generata da `docs/verification/generate_sioc_schema.py`. Fonte: `SIOC_tracciato_regionale_ICD10_202611.pdf`, pagina e posizione iniziale.
Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO, GAP DSL. I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).
I test sono casi di `tests/fixtures/SIOC/2026-11/cases.json` o funzioni di `tests/sioc_2026_11_schema.rs`.

## Regole generali, p. 9

| Requisito | Fonte | Primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|
| Alfanumerici a sinistra con spazi; vuoti a spazi | punto 1 | `right_pad`, `missing_value: spaces` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| Numerici a destra con zeri; **vuoti a spazi** (prima zeri) | punto 2, in rosso | `left_pad`, `missing_value: spaces` | CONFERMATA | D-07 | ogni_campo_numerico_o_data, v_ricovero_infezioni_a_zero |
| Importi con due decimali e punto | punto 3 | nessun campo SIOC è un importo | CONFERMATA |  | - |
| OBB, FAC, NBB | legenda | `required`, `optional`, `required_if` / `forbidden_if` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| ICD-10-IM e CIPI dal 1° gennaio 2027 | nuova codifica | scelta della versione dello schema | DERIVATA | D-10 | dimissione_anno_precedente |
| Invio mensile dei tracciati 1-3 dopo la dimissione | periodicità | `persistence_policy`, anno e mese | CONFERMATA | D-02 | storico_mensile_a_ricopertura |
| Ricopertura dall’inizio dell’anno | periodicità | `cross_run_validation: cumulative_identical` | CONFERMATA | D-02 | storico_mensile_a_ricopertura |
| 4.1 e 4.2 a cura di Azienda Zero | periodicità | schema completo, fuori dal profilo operativo | CONFERMATA | D-01 | profilo_operativo_e_completo |

## Tracciato 1: 18 campi, 206 byte

Chiave: 1.1, 1.17, 1.18, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 1.1 | p. 2, pos. 1/20, AN | Numero della scheda di ricovero (ex Identificativo univoco assistito per episodio di accoglimento) | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-04 | a_numero_tutti_zeri, a_numero_2025_alfanumerico, numero_anno_diverso_dal_ricovero, ricovero_senza_anagrafica, dimissione_anno_precedente, dimissione_primo_giorno_dell_anno, ogni_campo_obbligatorio_vuoto |
| 1.2 | p. 2, pos. 21/20, AN | Codice fiscale o altro codice identificativo utente | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_tipo_09_senza_identificativo, a_anonimo_valido, a_anonimo_identificativo_19_lettere, a_anonimo_nomi_non_anonimi, a_anonimo_nomi_vuoti, a_anonimo_campi_vietati, …, ogni_campo_obbligatorio_vuoto |
| 1.3 | p. 2, pos. 41/2, AN | Tipo identificativo utente | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | a_tipo_09_senza_identificativo, a_tipo_09_con_identificativo, a_tipo_06_non_previsto, a_team_senza_istituzione, a_team_con_istituzione, a_anonimo_valido, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.4 | p. 2, pos. 43/28, AN | Codice istituzione pagatrice TEAM (tessera europea) | NBB → `optional` + `required_if` + `forbidden_if` | DERIVATA | `alphanumeric` | CONFERMATA | D-14 | a_team_con_istituzione, a_istituzione_senza_team, a_anonimo_campi_vietati |
| 1.5 | p. 2, pos. 71/28, AN | MPI | FAC → `optional` + `forbidden_if` | CONFERMATA | `alphanumeric` | CONFERMATA |  | a_anonimo_campi_vietati |
| 1.6 | p. 2, pos. 99/9, AN | Codice sanitario | FAC → `optional` + `forbidden_if` | CONFERMATA | `alphanumeric` | CONFERMATA | D-14 | a_anonimo_campi_vietati |
| 1.7 | p. 2, pos. 108/30, AN | Cognome | FAC → `optional` + `required_if` | CONFERMATA | `regex` | CONFERMATA | D-13 | a_anonimo_valido, a_anonimo_identificativo_19_lettere, a_anonimo_nomi_non_anonimi, a_anonimo_nomi_vuoti, a_anonimo_campi_vietati, a_cognome_minuscolo, … |
| 1.8 | p. 2, pos. 138/30, AN | Nome | FAC → `optional` + `required_if` | CONFERMATA | `regex` | CONFERMATA | D-13 | a_anonimo_valido, a_anonimo_identificativo_19_lettere, a_anonimo_nomi_non_anonimi, a_anonimo_nomi_vuoti, a_anonimo_campi_vietati, a_cognome_minuscolo, … |
| 1.9 | p. 2, pos. 168/8, Data | Data di nascita | OBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `date` | CONFERMATA |  | a_anonimo_valido, a_anonimo_identificativo_19_lettere, a_anonimo_nomi_non_anonimi, a_anonimo_nomi_vuoti, a_anonimo_campi_vietati, a_nascita_assente, …, ogni_campo_numerico_o_data |
| 1.10 | p. 2, pos. 176/1, AN | Genere | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.11 | p. 2, pos. 177/3, AN | Cittadinanza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-09 | ogni_campo_obbligatorio_vuoto |
| 1.12 | p. 2, pos. 180/1, AN | Titolo di studio | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.13 | p. 2, pos. 181/3, AN | Regione di Residenza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-09 | a_estero_valido, a_senza_fissa_dimora, a_regione_estera_azienda_italiana, a_regione_estera_comune_italiano, ogni_campo_obbligatorio_vuoto |
| 1.14 | p. 2, pos. 184/3, AN | Azienda ULSS di Residenza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-09 | a_estero_valido, a_senza_fissa_dimora, a_regione_estera_comune_italiano, a_azienda_estera_regione_italiana, ogni_campo_obbligatorio_vuoto |
| 1.15 | p. 2, pos. 187/6, AN | Comune/Stato estero di Residenza | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-09 | a_estero_valido, a_senza_fissa_dimora, a_regione_estera_azienda_italiana, a_comune_estero_regione_italiana, a_comune_con_lettera, ogni_campo_obbligatorio_vuoto |
| 1.16 | p. 2, pos. 193/2, AN | Stato civile | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | a_stato_civile_10, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.17 | p. 3, pos. 195/6, AN | Codice Azienda | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-08 | a_azienda_inesistente, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.18 | p. 3, pos. 201/6, AN | Codice Struttura | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| SIOC-1-ANONYMOUS-ID | 1.2, p. 2 | `allowed_values` | `E_SIOC_ANONYMOUS` | CONFERMATA |  | a_anonimo_valido, a_anonimo_identificativo_19_lettere |
| SIOC-1-ANONYMOUS-SURNAME | 1.7, p. 2 | `allowed_values` | `E_SIOC_ANONYMOUS` | CONFERMATA |  | a_anonimo_valido, a_anonimo_nomi_non_anonimi |
| SIOC-1-ANONYMOUS-NAME | 1.8, p. 2 | `allowed_values` | `E_SIOC_ANONYMOUS` | CONFERMATA |  | a_anonimo_valido, a_anonimo_nomi_non_anonimi |
| SIOC-1-ABROAD-REGION | 1.13, 1.14 e 1.15, p. 2 | `condition_true`, `regex` | `E_SIOC_ABROAD_RESIDENCE` | DERIVATA | D-09 | a_estero_valido, a_senza_fissa_dimora, a_regione_estera_azienda_italiana, a_regione_estera_comune_italiano |
| SIOC-1-ABROAD-UNIT | 1.13 e 1.14, p. 2 | `allowed_values` | `E_SIOC_ABROAD_RESIDENCE` | DERIVATA | D-09 | a_estero_valido, a_senza_fissa_dimora, a_azienda_estera_regione_italiana |
| SIOC-1-ABROAD-TOWN | 1.13 e 1.15, p. 2 | `allowed_values` | `E_SIOC_ABROAD_RESIDENCE` | DERIVATA | D-09 | a_estero_valido, a_senza_fissa_dimora, a_comune_estero_regione_italiana |
| SIOC-1-EPISODE | campi chiave comuni | `record_exists` | `E_RELATED_RECORD_MISSING` | DERIVATA | D-02 | tutto_valido_ricovero |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIOC-1-CODE-TABLES | 1.11, 1.13, 1.14, 1.15, 1.18 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| SIOC-1-IDENTIFIER | 1.2 | Quale codice usare per ogni assistito non si ricava dal file; la fonte non chiede il controllo del codice fiscale. | LIMITE ACCETTATO, D-14 |
| SIOC-1-HEALTH-CODE | 1.6 | Facoltativo per i soli residenti in Veneto: la fonte non lo vieta agli altri. | LIMITE ACCETTATO, D-14 |

## Tracciato 2: 50 campi, 271 byte

Chiave: 2.1, 2.49, 2.50, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 2.1 | p. 3, pos. 1/20, AN | Numero della scheda di ricovero (ex Identificativo univoco assistito per episodio di accoglimento) | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-04 | r_numero_anno_diverso_solo_seconda_passata, r_numero_progressivo_zero, r_numero_9_cifre, r_ricovero_2025_numero_libero, r_ricovero_2026_numero_libero, numero_anno_diverso_dal_ricovero, …, ogni_campo_obbligatorio_vuoto |
| 2.2 | p. 3, pos. 21/2, AN | Provenienza del Paziente | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | r_provenienza_14, r_provenienza_struttura_senza_regione, r_provenienza_veneto_completa, r_provenienza_veneto_incompleta, r_provenienza_sociale_senza_struttura, r_provenienza_altra_regione, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.3 | p. 3, pos. 23/1, AN | Tipologia di ricovero | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.4 | p. 3, pos. 24/8, Data | Data richiesta accoglimento | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | r_ricovero_2025_numero_libero, r_ricovero_2026_numero_libero, richiesta_dopo_il_ricovero, richiesta_lo_stesso_giorno, dimissione_anno_precedente, dimissione_primo_giorno_dell_anno, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.5 | p. 3, pos. 32/8, Data | Data di ricovero | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | r_ricovero_2025_numero_libero, r_ricovero_2026_numero_libero, data_di_ricovero_errata, dimissione_anno_precedente, dimissione_primo_giorno_dell_anno, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.6 | p. 3, pos. 40/8, Data | Data di dimissione o di decesso | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | dimissione_prima_del_ricovero, dimissione_lo_stesso_giorno, dimissione_anno_precedente, dimissione_primo_giorno_dell_anno, dimissione_ultimo_giorno_del_mese, dimissione_mese_successivo, …, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.7 | p. 3, pos. 48/1, AN | Modalità di dimissione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | r_dimissione_0, decubiti_99_ricovero_di_paziente_deceduto, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.8 | p. 3, pos. 49/6, AN | Struttura erogatrice. Codice regionale dell'UDO | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 2.9 | p. 3, pos. 55/15, AN | Struttura erogatrice. Codice MRA | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | profilo_operativo_e_completo |
| 2.10 | p. 3, pos. 70/6, AN | Azienda ULSS pagante | NBB → `optional` + `required_if` | DERIVATA | `regex` | CONFERMATA | D-06, D-09 | r_ssr_senza_pagante, r_solvente_valido, r_solvente_senza_quota_alberghiera, pagante_diverso_dalla_residenza, pagante_solvente_non_confrontato |
| 2.11 | p. 3, pos. 76/1, AN | Soggetto pagante la quota alberghiera | NBB → `optional` + `required_if` + `forbidden_if` | DERIVATA | `allowed_values` | CONFERMATA | D-14 | r_solvente_valido, r_ssr_con_quota_alberghiera, pagante_solvente_non_confrontato, ogni_dominio_chiuso |
| 2.12 | p. 3, pos. 77/1, AN | Emissione quote | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | r_solvente_valido, r_solvente_senza_quota_alberghiera, pagante_solvente_non_confrontato, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.13 | p. 3, pos. 78/2, AN | Problemi socio - familiari 1 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.14 | p. 3, pos. 80/2, AN | Problemi socio - familiari 2 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.15 | p. 3, pos. 82/2, AN | Problemi socio - familiari 3 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.16 | p. 4, pos. 84/2, AN | Problemi socio - familiari 4 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.17 | p. 4, pos. 86/2, AN | Problemi socio - familiari 5 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.18 | p. 4, pos. 88/2, AN | Problemi socio - familiari 6 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.19 | p. 4, pos. 90/2, AN | Problemi socio - familiari 7 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.20 | p. 4, pos. 92/2, AN | Problemi socio - familiari 8 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.21 | p. 4, pos. 94/2, AN | Problemi socio - familiari 9 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.22 | p. 4, pos. 96/2, AN | Problemi socio - familiari 10 | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.23 | p. 4, pos. 98/1, AN | Soggetto proponente il ricovero | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.24 | p. 4, pos. 99/1, AN | Soggetto segnalante al medico la possibilità di ricovero | FAC → `optional` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_dominio_chiuso |
| 2.25 | p. 4, pos. 100/1, AN | Indicare se il ricovero sia stato mediato attraverso le attività delle centrali operative territoriali (COT) | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | r_cot_con_codice, r_cot_senza_codice, r_codice_cot_11_caratteri, r_codice_cot_azienda_con_lettera, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.26 | p. 4, pos. 101/12, AN | Codice COT | FAC → `optional` + `forbidden_if` | DERIVATA | `regex` | CONFERMATA | D-09, D-14 | r_cot_con_codice, r_codice_senza_cot, r_codice_cot_11_caratteri, r_codice_cot_azienda_con_lettera |
| 2.27 | p. 4, pos. 113/3, N | Giornate di assenza temporanea | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | r_assenza_999_giorni, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.28 | p. 4, pos. 116/2, AN | Motivo principale del ricovero | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.29 | p. 4, pos. 118/3, AN | Codice Regione struttura di provenienza | NBB → `optional` + `required_if` | CONFERMATA | `regex` | CONFERMATA | D-09, D-14 | r_provenienza_14, r_provenienza_veneto_completa, r_provenienza_veneto_incompleta, r_provenienza_sociale_senza_struttura, r_provenienza_altra_regione, r_provenienza_estero, … |
| 2.30 | p. 4, pos. 121/3, AN | Codice ASL struttura di provenienza del paziente | NBB → `optional` + `required_if` | CONFERMATA | `regex` | CONFERMATA | D-09, D-14 | r_provenienza_veneto_completa, r_provenienza_sociale_senza_struttura, covid_senza_r83, covid_con_r83, covid_alla_dimissione_libero |
| 2.31 | p. 4, pos. 124/6, AN | Codice struttura di provenienza del paziente | NBB → `optional` + `required_if` | CONFERMATA | `alphanumeric` | CONFERMATA | D-14 | r_provenienza_veneto_completa, covid_senza_r83, covid_con_r83, covid_alla_dimissione_libero |
| 2.32 | p. 4, pos. 130/7, AN | Codice diagnosi 1 | OBB → `required` | CONFERMATA | `reference_data` | CONFERMATA | D-10 | r_diagnosi_mancante, diagnosi_non_in_tabella, diagnosi_senza_punto, diagnosi_icd9, ogni_campo_obbligatorio_vuoto |
| 2.33 | p. 4, pos. 137/7, AN | Codice diagnosi 2 | NBB → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-10, D-12 | r_diagnosi_ripetuta, r_diagnosi_distinte, diagnosi_testo_revisionato, diagnosi_corretta_dal_testo_revisionato |
| 2.34 | p. 4, pos. 144/7, AN | Codice diagnosi 3 | NBB → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-10, D-12 | r_diagnosi_distinte |
| 2.35 | p. 4, pos. 151/7, AN | Codice diagnosi 4 | NBB → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-10, D-12 | r_diagnosi_ripetuta |
| 2.36 | p. 4, pos. 158/7, AN | Codice diagnosi 5 | NBB → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-10, D-12 | profilo_operativo_e_completo |
| 2.37 | p. 4, pos. 165/7, AN | Codice diagnosi 6 | NBB → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-10, D-12 | profilo_operativo_e_completo |
| 2.38 | p. 4, pos. 172/8, AN | Codice procedura 1 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | procedure_in_tabella, procedura_non_in_tabella, procedura_senza_punti, procedura_minuscola |
| 2.39 | p. 4, pos. 180/8, AN | Codice procedura 2 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.40 | p. 4, pos. 188/8, AN | Codice procedura 3 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.41 | p. 4, pos. 196/8, AN | Codice procedura 4 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.42 | p. 5, pos. 204/8, AN | Codice procedura 5 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.43 | p. 5, pos. 212/8, AN | Codice procedura 6 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.44 | p. 5, pos. 220/8, AN | Codice procedura 7 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.45 | p. 5, pos. 228/8, AN | Codice procedura 8 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.46 | p. 5, pos. 236/8, AN | Codice procedura 9 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.47 | p. 5, pos. 244/8, AN | Codice procedura 10 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | profilo_operativo_e_completo |
| 2.48 | p. 5, pos. 252/8, AN | Codice procedura 11 | FAC → `optional` | CONFERMATA | `reference_data` | CONFERMATA | D-11 | procedure_in_tabella, procedura_icd9 |
| 2.49 | p. 5, pos. 260/6, AN | Codice Azienda | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-08 | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.50 | p. 5, pos. 266/6, AN | Codice Struttura | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| SIOC-2-ID-FORMAT | 2.1, p. 3 | `regex` | `E_SIOC_RECORD_NUMBER` | CONFERMATA | D-04 | r_numero_progressivo_zero, r_numero_9_cifre, r_ricovero_2025_numero_libero, r_ricovero_2026_numero_libero |
| SIOC-2-ID-YEAR | 2.1, p. 3 | `substring_equals_derived_year` | `E_SIOC_RECORD_NUMBER` | CONFERMATA | D-04 | numero_anno_diverso_dal_ricovero |
| SIOC-2-DISCHARGE-DATE | 2.5, p. 3 | `field_compare` | `E_TEMPORAL_ORDER` | CONFERMATA |  | dimissione_prima_del_ricovero, dimissione_lo_stesso_giorno |
| SIOC-2-REQUEST-DATE | 2.4, p. 3 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-06 | richiesta_dopo_il_ricovero, richiesta_lo_stesso_giorno |
| SIOC-2-PAYER | 2.10, p. 3 | `equals_concat` | `E_SIOC_PAYER_MISMATCH` | DERIVATA | D-06 | pagante_diverso_dalla_residenza, pagante_solvente_non_confrontato |
| SIOC-2-DUPLICATE-DIAGNOSIS-1-2 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-1-3 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-1-4 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | r_diagnosi_ripetuta |
| SIOC-2-DUPLICATE-DIAGNOSIS-1-5 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-1-6 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-2-3 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-2-4 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-2-5 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-2-6 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-3-4 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-3-5 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-3-6 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-4-5 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-4-6 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-DUPLICATE-DIAGNOSIS-5-6 | 2.32, p. 4 | `field_compare` | `E_SIOC_DUPLICATE_DIAGNOSIS` | CONFERMATA | D-12 | ogni_coppia_di_diagnosi |
| SIOC-2-PERIOD | periodicità di trasmissione, p. 9 | `derived_compare` | `E_SIOC_REPORTING_PERIOD` | CONFERMATA | G-02 | dimissione_anno_precedente, dimissione_primo_giorno_dell_anno, dimissione_ultimo_giorno_del_mese, dimissione_mese_successivo, dimissione_anno_successivo |
| REL-trace2_to_trace1 | campi chiave comuni | `record_exists` | `E_MISSING_PARENT_RECORD` | CONFERMATA | D-02 | tutto_valido_ricovero, ricovero_senza_anagrafica |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIOC-2-CODE-TABLES | 2.8, 2.9, 2.10, 2.26, 2.29, 2.30, 2.31, 2.50 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| SIOC-2-DIAGNOSIS-SEX-AGE | 2.32, 2.33, 2.34, 2.35, 2.36, 2.37 | Coerenza con sesso ed età: mancano i dati per codice e il compiler rifiuta metadata_bindings. | GAP DSL, G-01 |
| SIOC-2-ABSENCES | 2.27 | Assenze sotto le 24 ore e chiusura del ricovero: fatti non presenti nel file. | LIMITE ACCETTATO, D-15 |

## Tracciato 3: 36 campi, 135 byte

Chiave: 3.1, 3.2, 3.35, 3.36, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

Univoco nel tracciato: 3.2, 3.35, `E_SIOC_DUPLICATE_EVALUATION`. Primitiva `unique_keys`. Stato DERIVATA, D-06. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 3.1 | p. 5, pos. 1/20, AN | Numero della scheda di ricovero (ex Identificativo univoco assistito per episodio di accoglimento) | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-04 | numero_anno_diverso_dal_ricovero, valutazione_senza_ricovero, dimissione_anno_precedente, dimissione_primo_giorno_dell_anno, ogni_campo_obbligatorio_vuoto |
| 3.2 | p. 5, pos. 21/20, AN | Numero di valutazione | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 3.3 | p. 5, pos. 41/1, AN | Momento valutazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.4 | p. 5, pos. 42/8, Data | Data valutazione | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.5 | p. 5, pos. 50/3, AN | SVAMA Patologia prevalente | OBB → `required` | CONFERMATA | `reference_data` | DERIVATA | D-10 | patologia_non_in_icpc, covid_con_r83, ogni_campo_obbligatorio_vuoto |
| 3.6 | p. 5, pos. 53/3, AN | SVAMA Patologia concomitante | FAC → `optional` | CONFERMATA | `reference_data` | DERIVATA | D-10 | patologia_concomitante_non_in_icpc |
| 3.7 | p. 5, pos. 56/3, AN | SVAMA Patologia concomitante 2 | FAC → `optional` | CONFERMATA | `reference_data` | DERIVATA | D-10 | profilo_operativo_e_completo |
| 3.8 | p. 5, pos. 59/2, N | SVAMA Barthel - alimentazione | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | v_barthel_alimentazione_03, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.9 | p. 5, pos. 61/1, N | SVAMA Barthel ADL - bagno/doccia | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.10 | p. 5, pos. 62/1, N | SVAMA Barthel ADL - igiene personale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.11 | p. 5, pos. 63/2, N | SVAMA Barthel ADL - abbigliamento | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.12 | p. 5, pos. 65/2, N | SVAMA Barthel ADL - continenza intestinale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.13 | p. 5, pos. 67/2, N | SVAMA Barthel ADL - continenza urinaria | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.14 | p. 5, pos. 69/2, N | SVAMA Barthel ADL - uso del gabinetto | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.15 | p. 5, pos. 71/2, N | SVAMA Barthel MOB - letto/sedia/carrozzina | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.16 | p. 5, pos. 73/2, N | SVAMA Barthel MOB - deambul./carrozzina | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.17 | p. 5, pos. 75/1, N | SVAMA Barthel MOB - uso carrozzina | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-15 | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.18 | p. 5, pos. 76/2, N | SVAMA Barthel MOB - scale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.19 | p. 6, pos. 78/20, N | SVAMA Assistenza Infermieristica | OBB → `optional` + `required_if` + regola | CONFERMATA | `regex` | CONFERMATA | D-03 | v_ricovero_assistenza_vuota, v_ricovero_assistenza_zeri, v_assistenza_esempio_della_fonte, v_assistenza_posizione_17, v_assistenza_cifra_2, decesso_valido_assistenza_vuota, …, ogni_campo_numerico_o_data |
| 3.20 | p. 6, pos. 98/2, N | SVAMA Assistenza Infermieristica (VIP) | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | v_vip_85, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.21 | p. 6, pos. 100/2, N | SVAMA Rischio decubiti (VPIA) | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decubiti_99_ricovero_di_paziente_deceduto, decubiti_99_ricovero_di_paziente_vivo, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.22 | p. 6, pos. 102/2, N | SVAMA Area Cognitiva (VCOG) | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.23 | p. 6, pos. 104/1, N | SVAMA Supporto rete sociale (PSOC) | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, decesso_barthel_050, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.24 | p. 6, pos. 105/2, N | Punteggio Karnofsky | OBB → `required` | CONFERMATA | `numeric_range` | CONFERMATA |  | v_karnofsky_90, v_karnofsky_91, v_karnofsky_senza_zero, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, …, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.25 | p. 6, pos. 107/1, N | Traiettoria prognostica "Tp" | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | v_ricovero_senza_traiettoria, v_dimissione_traiettoria_compilata, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.26 | p. 6, pos. 108/1, N | Esiti funzionali alla dimissione "Ef" | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | v_ricovero_esito_compilato, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, …, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.27 | p. 6, pos. 109/2, N | Numero di infezioni urinarie | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `numeric` | CONFERMATA | D-07 | v_ricovero_infezioni_a_zero, v_dimissione_infezioni_99, ogni_campo_numerico_o_data |
| 3.28 | p. 6, pos. 111/2, N | Numero di infezioni non urinarie | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `numeric` | CONFERMATA | D-07 | ogni_campo_numerico_o_data |
| 3.29 | p. 6, pos. 113/2, N | Numero di cadute lievi | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `numeric` | CONFERMATA | D-07 | v_dimissione_senza_cadute_e_contenzione, ogni_campo_numerico_o_data |
| 3.30 | p. 6, pos. 115/2, N | Numero di cadute moderate | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `numeric` | CONFERMATA | D-07 | ogni_campo_numerico_o_data |
| 3.31 | p. 6, pos. 117/2, N | Numero di cadute gravi | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `numeric` | CONFERMATA | D-07 | ogni_campo_numerico_o_data |
| 3.32 | p. 6, pos. 119/1, N | Contenzione | NBB → `optional` + `required_if` + `forbidden_if` | CONFERMATA | `allowed_values` | CONFERMATA | D-07 | v_dimissione_senza_cadute_e_contenzione, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.33 | p. 7, pos. 120/1, AN | SVAMA Presenza disturbi del comportamento (PCOMP) | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | v_disturbi_4, decesso_valido_assistenza_zeri, decesso_valido_assistenza_vuota, decesso_con_prestazioni, decesso_karnofsky_50, decesso_esito_1, …, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.34 | p. 7, pos. 121/3, N | Valutazione ADL con scala di Barthel | NBB → `optional` + regola | CONFERMATA | `regex` | CONFERMATA | D-05 | v_barthel_100, v_barthel_101, eta_19_barthel_assente, eta_18_barthel_assente, anonimo_senza_eta, decesso_valido_assistenza_zeri, …, ogni_campo_numerico_o_data |
| 3.35 | p. 7, pos. 124/6, AN | Codice Azienda | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-08 | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.36 | p. 7, pos. 130/6, AN | Codice Struttura | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| SIOC-3-8-DECEASED | 3.8, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-8-NOT-DECEASED | 3.8, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-9-DECEASED | 3.9, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-9-NOT-DECEASED | 3.9, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-10-DECEASED | 3.10, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-10-NOT-DECEASED | 3.10, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-11-DECEASED | 3.11, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-11-NOT-DECEASED | 3.11, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-12-DECEASED | 3.12, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-12-NOT-DECEASED | 3.12, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-13-DECEASED | 3.13, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-13-NOT-DECEASED | 3.13, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-14-DECEASED | 3.14, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-14-NOT-DECEASED | 3.14, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-18-DECEASED | 3.18, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-18-NOT-DECEASED | 3.18, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-15-DECEASED | 3.15, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-15-NOT-DECEASED | 3.15, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-16-DECEASED | 3.16, p. 5 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-16-NOT-DECEASED | 3.16, p. 5 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-20-DECEASED | 3.20, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-20-NOT-DECEASED | 3.20, p. 6 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-21-DECEASED | 3.21, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-21-NOT-DECEASED | 3.21, p. 6 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-15 | decubiti_99_ricovero_di_paziente_deceduto, decubiti_99_ricovero_di_paziente_vivo |
| SIOC-3-22-DECEASED | 3.22, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-22-NOT-DECEASED | 3.22, p. 6 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-23-DECEASED | 3.23, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-23-NOT-DECEASED | 3.23, p. 6 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-33-DECEASED | 3.33, p. 7 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-33-NOT-DECEASED | 3.33, p. 7 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | valori_del_decesso |
| SIOC-3-19-DECEASED | 3.19, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-03 | decesso_valido_assistenza_zeri, decesso_con_prestazioni |
| SIOC-3-19-REQUIRED | 3.19, p. 6 | `field_present` | `E_CONDITIONAL_REQUIRED` | CONFERMATA | D-03 | decesso_valido_assistenza_vuota, dimissione_assistenza_vuota, dimissione_assistenza_zeri |
| SIOC-3-24-DECEASED | 3.24, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | DERIVATA | D-16 | decesso_valido_assistenza_zeri, decesso_karnofsky_50 |
| SIOC-3-24-NOT-DECEASED | 3.24, p. 6 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-16 | karnofsky_00_senza_decesso, karnofsky_00_al_ricovero |
| SIOC-3-26-DECEASED | 3.26, p. 6 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | DERIVATA | D-16 | decesso_valido_assistenza_zeri, decesso_esito_1 |
| SIOC-3-26-NOT-DECEASED | 3.26, p. 6 | `regex` | `E_SIOC_DECEASED_VALUE` | DERIVATA | D-16 | esito_4_senza_decesso |
| SIOC-3-34-DECEASED | 3.34, p. 7 | `allowed_values` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-05 | decesso_valido_assistenza_zeri, decesso_barthel_050 |
| SIOC-3-34-NOT-DECEASED | 3.34, p. 7 | `regex` | `E_SIOC_DECEASED_VALUE` | CONFERMATA | D-05 | barthel_999_senza_decesso |
| SIOC-3-34-AGE | 3.34, p. 7 | `field_present` | `E_CONDITIONAL_REQUIRED` | CONFERMATA | D-05 | eta_19_barthel_assente, eta_18_barthel_assente, eta_18_barthel_presente, anonimo_senza_eta, data_di_nascita_errata |
| SIOC-3-5-COVID | 3.5, p. 5 | `allowed_values` | `E_SIOC_COVID_PATHOLOGY` | DERIVATA | D-06 | covid_senza_r83, covid_con_r83, covid_alla_dimissione_libero |
| REL-trace3_to_trace2 | campi chiave comuni | `record_exists` | `E_MISSING_PARENT_RECORD` | CONFERMATA | D-02 | tutto_valido_ricovero, valutazione_senza_ricovero |
| REL-trace3_to_trace1 | campi chiave comuni | `record_exists` | `E_MISSING_PARENT_RECORD` | CONFERMATA | D-02 | tutto_valido_ricovero, ricovero_senza_anagrafica, valutazione_senza_ricovero |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIOC-3-CODE-TABLES | 3.36 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| SIOC-3-COVID-OTHER | 3.5 | Pazienti COVID con provenienza diversa da 07 e 08: il file non li identifica. | LIMITE ACCETTATO, D-06 |
| SIOC-3-VCOG | 3.22 | La fonte non elenca i valori del punteggio. | LIMITE ACCETTATO, D-15 |

## Tracciato 4.1: 20 campi, 394 byte (solo nello schema completo)

Chiave: 4.1, 4.7, 4.8, 4.19.1, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 4.1 | p. 7, pos. 1/6, AN | Struttura erogatrice. Codice regionale dell'UDO | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.2 | p. 7, pos. 7/15, AN | Struttura erogatrice. Codice regionale MRA | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.3 | p. 7, pos. 22/1, N | Tipologia di UDO | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.4 | p. 7, pos. 23/1, N | Modello assistenziale | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.5 | p. 7, pos. 24/1, N | Responsabile sanitario | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.6 | p. 7, pos. 25/120, A | Denominazione dell'UDO | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.7 | p. 7, pos. 145/3, AN | Regione sede UDO | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-08 | u_regione_non_veneta, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 4.8 | p. 7, pos. 148/3, AN | ULSS sede UDO | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA | D-08 | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 4.9 | p. 7, pos. 151/6, AN | Comune sede UDO | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-09 | ogni_campo_obbligatorio_vuoto |
| 4.10 | p. 7, pos. 157/30, A | Indirizzo UDO | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.11 | p. 7, pos. 187/6, AN | Codice regionale dell'Ente gestore | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.12 | p. 7, pos. 193/120, AN | Denominazione dell'Ente gestore | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.13 | p. 7, pos. 313/2, N | Ragione giuridica dell'Ente gestore | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | u_ragione_giuridica_11, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.14 | p. 7, pos. 315/6, AN | Comune sede EG | OBB → `required` | CONFERMATA | `regex` | CONFERMATA | D-09 | ogni_campo_obbligatorio_vuoto |
| 4.15 | p. 7, pos. 321/30, AN | Indirizzo EG | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.16 | p. 7, pos. 351/11, N | Partita IVA EG | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.17 | p. 7, pos. 362/11, N | Codice fiscale EG | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.18 | p. 7, pos. 373/8, Data | Data inizio validità | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | struttura_validita_invertita, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.19 | p. 7, pos. 381/8, Data | Data fine validità | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.19.1 | p. 7, pos. 389/6, AN | COD_STRUT_EROG_STS | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| SIOC-41-VALIDITY | 4.18 e 4.19, p. 7 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-17 | struttura_validita_invertita |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIOC-41-CODE-TABLES | 4.1, 4.2, 4.9, 4.11, 4.14, 4.19.1 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |

## Tracciato 4.2: 11 campi, 67 byte (solo nello schema completo)

Chiave: 4.20, 4.22, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|---|
| 4.20 | p. 8, pos. 1/6, AN | Struttura erogatrice. Codice regionale dell'UDO | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | atto_di_altra_struttura, ogni_campo_obbligatorio_vuoto |
| 4.21 | p. 8, pos. 7/15, AN | Struttura erogatrice. Codice regionale MRA | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.22 | p. 8, pos. 22/10, AN | ID atto | OBB → `required` | CONFERMATA | `alphanumeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto |
| 4.23 | p. 8, pos. 32/1, N | Oggetto dell'atto | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.24 | p. 8, pos. 33/1, N | Tipologia dell'Atto | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.25 | p. 8, pos. 34/4, N | Numero dell'atto | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.26 | p. 8, pos. 38/8, Data | Data dell'atto | OBB → `required` | CONFERMATA | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.27 | p. 8, pos. 46/3, N | Numero di posti | OBB → `required` | CONFERMATA | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 4.28 | p. 8, pos. 49/1, N | Caratteristiche dell'atto | OBB → `required` | CONFERMATA | `allowed_values` | CONFERMATA |  | t_caratteristica_6, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 4.29 | p. 8, pos. 50/8, Data | Data fine validità atto | FAC → `optional` | CONFERMATA | `date` | CONFERMATA |  | atto_revocante_assente, atto_revocante_presente, ogni_campo_numerico_o_data |
| 4.30 | p. 8, pos. 58/10, AN | ID atto revocante | FAC → `optional` | CONFERMATA | `alphanumeric` | CONFERMATA |  | t_revocato_senza_fine, atto_revocante_assente, atto_revocante_presente |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| REL-trace42_to_trace41 | campi chiave comuni | `record_exists` | `E_MISSING_PARENT_RECORD` | CONFERMATA | D-02 | completo_valido, atto_di_altra_struttura |
| SIOC-42-REVOKED-END | 4.29 e 4.30, p. 8 | `field_present` | `E_CONDITIONAL_REQUIRED` | DERIVATA | D-17 | t_revocato_senza_fine |
| SIOC-42-REVOKING-ACT | 4.30, p. 8 | `record_exists` | `E_RELATED_RECORD_MISSING` | DERIVATA | D-17 | atto_revocante_assente, atto_revocante_presente |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| SIOC-42-CODE-TABLES | 4.20, 4.21 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| SIOC-42-PREVIOUS-ACT | 4.28 | Nessun campo indica l’atto precedente. | LIMITE ACCETTATO, D-17 |

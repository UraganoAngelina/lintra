# COT novembre 2026: matrice di tracciabilità

Generata da `docs/verification/generate_cot_schema.py`. Fonte: `COT_Tracciato_regionale_ICD10_202611.pdf`, pagina e posizione iniziale.
"Decreto 58/2025, allegato B" è `schemas/xlsx/Flusso COT.pdf`. Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO.
I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).
I test sono casi di `tests/fixtures/COT/cases.json` o funzioni di `tests/cot_schema.rs`.

## Regole generali

| Requisito | Fonte | Primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|
| Invio trimestrale e incrementale, cumulativo nell’anno | Decreto 58/2025, allegato B, p. 5; decisione dell’autore | `snapshot` con `anno` e `trimestre`, `cross_run_audit` | CONFERMATA | D-01 | storico_cumulativo |
| Una sola azienda per invio | decisione dell’autore | `namespace_bindings` su 1.1, 2.1 e 3.1, `E_NAMESPACE_VALUE_MISMATCH` | DERIVATA | D-13 | una_azienda_per_invio |
| Un solo setting definitivo per transizione | Decreto 58/2025, allegato B, p. 3; decisione dell’autore | `unique_keys` con `when`, `E_COT_DUPLICATE_DEFINITIVE` | DERIVATA | D-04, G-01 | un_solo_definitivo |
| ICD-10-IM per le transizioni chiuse dal 2027 | 2.12 e 2.13, p. 5; decisione dell’autore | `reference_data`; `anno` parte da 2027 | DERIVATA | D-05 | diagnosi_icd9, segnalazione_del_2026 |
| SI, NO | colonna Obbligatorio | `required`, `optional`; `required_if` per i SI con una condizione | CONFERMATA | D-08 | ogni_campo_obbligatorio_vuoto |

## Tracciato A: 17 campi, 163 byte

Chiave: 1.1, 1.2, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|
| 1.1 | p. 1, pos. 1/3, AN | Azienda ULSS erogatrice | SI → `required` | `allowed_values` | CONFERMATA | D-13 | azienda_fuori_elenco, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.2 | p. 1, pos. 4/12, N | Identificativo transizione | SI → `required` | `numeric` | CONFERMATA |  | segnalazione_del_2026, anno_della_transizione_diverso, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.3 | p. 1, pos. 16/20, AN | Codice fiscale o altro Identificativo Utente | SI → `required` | `alphanumeric` | CONFERMATA |  | anonimo, anonimo_diciannove_lettere, ogni_campo_obbligatorio_vuoto |
| 1.4 | p. 1, pos. 36/1, AN | Tipo identificativo utente | SI → `required` | `allowed_values` | CONFERMATA | D-06 | anonimo, anonimo_con_identificativo, anonimo_diciannove_lettere, tipo_9_non_previsto, eni_senza_cognome, stp_senza_nome, team_con_cognome_e_nome, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 1.5 | p. 1, pos. 37/9, N | Codice sanitario | NO → `optional` | `numeric` | CONFERMATA |  | codice_sanitario, ogni_campo_numerico_o_data |
| 1.6 | p. 1, pos. 46/30, AN | Cognome | NO → `optional` + `required_if` | `alphanumeric` | CONFERMATA | D-06 | anonimo, anonimo_con_identificativo, anonimo_diciannove_lettere, tipo_9_non_previsto, stp_senza_nome, team_con_cognome_e_nome |
| 1.7 | p. 2, pos. 76/20, AN | Nome | NO → `optional` + `required_if` | `alphanumeric` | CONFERMATA | D-06 | anonimo, anonimo_con_identificativo, anonimo_diciannove_lettere, tipo_9_non_previsto, eni_senza_cognome, team_con_cognome_e_nome |
| 1.8 | p. 2, pos. 96/1, N | Genere | SI → `required` | `allowed_values` | CONFERMATA |  | genere_non_noto, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 1.9 | p. 2, pos. 97/8, D | Data di nascita | SI → `required` | `date` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 1.10 | p. 2, pos. 105/6, AN | Comune o Stato Estero di nascita | SI → `required` | `regex` | CONFERMATA | D-09 | nascita_estera, nascita_comune_non_numerico, ogni_campo_obbligatorio_vuoto |
| 1.11 | p. 2, pos. 111/3, AN | Cittadinanza | SI → `required` | `regex` | CONFERMATA | D-09 | cittadinanza_due_caratteri, apolide, ogni_campo_obbligatorio_vuoto |
| 1.12 | p. 2, pos. 114/6, AN | Comune o Stato Estero di residenza | SI → `required` | `regex` | CONFERMATA | D-07, D-09 | residenza_estera, residenza_estera_azienda_veneta, ogni_campo_obbligatorio_vuoto |
| 1.13 | p. 2, pos. 120/6, AN | Azienda ULSS di residenza | SI → `required` | `regex` | CONFERMATA | D-07, D-09 | residenza_estera, azienda_estera_comune_italiano, azienda_residenza_tre_cifre, ogni_campo_obbligatorio_vuoto |
| 1.14 | p. 2, pos. 126/6, AN | Comune di domicilio | NO → `optional` | `regex` | CONFERMATA | D-09 | domicilio_e_distretto, domicilio_senza_zero |
| 1.15 | p. 2, pos. 132/6, AN | DSS di domicilio | NO → `optional` | `regex` | CONFERMATA | D-09 | domicilio_e_distretto, distretto_incompleto |
| 1.16 | p. 2, pos. 138/16, AN | Codice MMG/PLS | NO → `optional` | `alphanumeric` | CONFERMATA |  | domicilio_e_distretto |
| 1.17 | p. 3, pos. 154/10, N | Persone conviventi | Sì → `required` | `regex` | CONFERMATA |  | vive_solo, convivente_valore_2, convivente_posizione_riservata, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| COT-A-ANONYMOUS-ID | 1.3, p. 1 | `allowed_values` | `E_COT_ANONYMOUS` | CONFERMATA | D-06 | anonimo, anonimo_con_identificativo, anonimo_diciannove_lettere |
| COT-A-ABROAD-UNIT | 1.13, 1.12, p. 2 | `allowed_values` | `E_COT_ABROAD_RESIDENCE` | CONFERMATA | D-07 | residenza_estera, residenza_estera_azienda_veneta |
| COT-A-ABROAD-TOWN | 1.13, 1.12, p. 2 | `regex` | `E_COT_ABROAD_RESIDENCE` | CONFERMATA | D-07 | residenza_estera, azienda_estera_comune_italiano |
| COT-A-REPORT | Decreto 58/2025, allegato B, p. 1 | `record_exists` | `E_RELATED_RECORD_MISSING` | CONFERMATA | D-03 | valido, senza_segnalazione |
| COT-A-PROPOSALS | Decreto 58/2025, allegato B, p. 1 | `record_exists` | `E_RELATED_RECORD_MISSING` | CONFERMATA | D-03 | valido, senza_proposte |
| COT-A-DEFINITIVE | Decreto 58/2025, allegato B, p. 5 | `set_exists` | `E_COT_DEFINITIVE_MISSING` | DERIVATA | D-03 | valido, senza_definitivo |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| COT-A-CODE-TABLES | 1.10, 1.11, 1.12, 1.13, 1.14, 1.15 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| COT-A-IDENTIFIER | 1.3, 1.5, 1.11, 1.16 | La fonte non descrive la forma dei codici; cittadini italiani e codice fiscale, codice sanitario e residenza in Veneto non sono confrontati. | LIMITE ACCETTATO, D-06 |
| COT-A-SAME-PATIENT | 1.2, 1.3 | Un identificativo già inviato può passare a un altro assistito in un invio successivo: serve per le correzioni. | LIMITE ACCETTATO, D-01 |

## Tracciato B: 15 campi, 85 byte

Chiave: 2.1, 2.2, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|
| 2.1 | p. 4, pos. 1/3, AN | Azienda ULSS erogatrice | SI → `required` | `allowed_values` | CONFERMATA | D-13 | azienda_fuori_elenco, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 2.2 | p. 4, pos. 4/12, N | Identificativo transizione | SI → `required` | `numeric` | CONFERMATA |  | segnalazione_del_2026, anno_della_transizione_diverso, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.3 | p. 4, pos. 16/6, AN | COT che gestisce la richiesta | SI → `required` | `regex` | CONFERMATA | D-09 | cot_cinque_caratteri, ogni_campo_obbligatorio_vuoto |
| 2.4 | p. 4, pos. 22/1, N | Tipologia segnalazione | SI → `required` | `allowed_values` | CONFERMATA |  | dal_territorio, ammissione_richiesta_da_reparto, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_dal_territorio, territorio_con_campi_del_reparto, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.5 | p. 4, pos. 23/2, N | Soggetto richiedente | SI → `required` | `allowed_values` | CONFERMATA |  | dal_territorio, dimissione_richiesta_da_territorio, dimissione_da_pronto_soccorso, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_dal_territorio, pronto_soccorso_con_campi_del_reparto, territorio_con_campi_del_reparto, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 2.6 | p. 5, pos. 25/8, AN | Struttura inviante (Codice istituto di cura di dimissione) | SI → `optional` + `required_if` | `regex` | CONFERMATA | D-08, D-09 | dal_territorio, dimissione_da_pronto_soccorso, reparto_senza_struttura, struttura_senza_progressivo, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_dal_territorio |
| 2.7 | p. 5, pos. 33/2, AN | Reparto inviante | SI → `optional` + `required_if` | `regex` | CONFERMATA | D-08, D-09 | dal_territorio, dimissione_da_pronto_soccorso, reparto_senza_specialita, specialita_un_carattere, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_dal_territorio |
| 2.8 | p. 5, pos. 35/8, D | Data segnalazione | SI → `required` | `date` | CONFERMATA |  | segnalazione_del_2026, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 2.9 | p. 5, pos. 43/4, AN | Ora segnalazione | SI → `required` | `regex` | CONFERMATA |  | ora_24, ora_con_60_minuti, ora_con_due_punti, ogni_campo_obbligatorio_vuoto |
| 2.10 | p. 5, pos. 47/8, D | Prima data dimissione prevista | SI → `optional` + `required_if` | `date` | CONFERMATA | D-08 | dal_territorio, dimissione_da_pronto_soccorso, reparto_senza_data_prevista, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_dal_territorio, ogni_campo_numerico_o_data |
| 2.11 | p. 5, pos. 55/8, AN | Numero scheda Nosologica (SDO) | SI → `optional` + `required_if` | `alphanumeric` | CONFERMATA | D-08 | dal_territorio, dimissione_da_pronto_soccorso, reparto_senza_sdo, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_dal_territorio |
| 2.12 | p. 5, pos. 63/7, AN | Diagnosi di accettazione | NO → `optional` | `reference_data` | CONFERMATA | D-05 | dal_territorio, dimissione_da_pronto_soccorso, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_assenti, diagnosi_icd9, diagnosi_dal_territorio |
| 2.13 | p. 5, pos. 70/7, AN | Patologia Concomitante Rilevante | NO → `optional` | `reference_data` | CONFERMATA | D-05 | dal_territorio, dimissione_da_pronto_soccorso, richiedente_14_senza_data_prevista, richiedente_15_senza_data_prevista, richiedente_16_senza_data_prevista, richiedente_17_senza_data_prevista, hospice_con_data_prevista, diagnosi_assenti, diagnosi_senza_punto, diagnosi_dal_territorio |
| 2.14 | p. 5, pos. 77/8, D | Data ultima UVMD | NO → `optional` | `date` | CONFERMATA |  | uvmd_assente, ogni_campo_numerico_o_data |
| 2.15 | p. 5, pos. 85/1, N | Numero UVMD | NO → `optional` | `numeric` | CONFERMATA |  | uvmd_assente, ogni_campo_numerico_o_data |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| COT-B-PATIENT | Decreto 58/2025, allegato B, p. 1 | `record_exists` | `E_RELATED_RECORD_MISSING` | CONFERMATA | D-03 | valido, senza_anagrafica |
| COT-B-REQUESTER-HOSPITAL | 2.5, 2.4, p. 4 | `allowed_values` | `E_COT_REQUESTER_MISMATCH` | CONFERMATA |  | dimissione_richiesta_da_territorio, dimissione_da_pronto_soccorso, pronto_soccorso_con_campi_del_reparto |
| COT-B-REQUESTER-TERRITORY | 2.5, 2.4, p. 4 | `allowed_values` | `E_COT_REQUESTER_MISMATCH` | CONFERMATA |  | dal_territorio, ammissione_richiesta_da_reparto, territorio_con_campi_del_reparto |
| COT-B-TRANSITION-YEAR | 1.2, p. 1 | `substring_equals_derived_year` | `E_COT_TRANSITION_YEAR` | DERIVATA | D-12 | segnalazione_del_2026, anno_della_transizione_diverso |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| COT-B-CODE-TABLES | 2.3, 2.6, 2.7 | Tabella non fornita: solo controllo della forma. | LIMITE ACCETTATO, D-09 |
| COT-B-CONDITIONED | 2.6, 2.7, 2.10, 2.11, 2.12, 2.13 | Con un altro soggetto richiedente i campi sono facoltativi: se compilati si controlla solo il valore. | LIMITE ACCETTATO, D-08 |

## Tracciato C: 27 campi, 83 byte

Chiave: 3.1, 3.2, 3.3, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.

| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |
|---|---|---|---|---|---|---|---|
| 3.1 | p. 6, pos. 1/3, AN | Azienda ULSS erogatrice | SI → `required` | `allowed_values` | CONFERMATA | D-13 | azienda_fuori_elenco, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.2 | p. 6, pos. 4/12, N | Identificativo transizione | SI → `required` | `numeric` | CONFERMATA |  | segnalazione_del_2026, anno_della_transizione_diverso, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.3 | p. 6, pos. 16/6, N | ID proposta | Sì → `required` | `numeric` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.4 | p. 6, pos. 22/1, AN | Tipologia di setting | Sì → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.5 | p. 7, pos. 23/2, AN | Setting proposto o definitivo PRINCIPALE | SI → `required` | `allowed_values` | CONFERMATA |  | proposta_domicilio_non_assistito, proposta_decesso, definitivo_domicilio_non_assistito, definitivo_decesso, decesso_senza_data_di_ingresso, cure_palliative_senza_riattivazione, riattivazione_vuota_in_struttura, riattivazione_compilata_in_struttura, definitivo_in_struttura_con_primo_accesso_precedente, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso |
| 3.6 | p. 7, pos. 25/1, N | ADI INF (sola attivazione dell’infermiere) | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.7 | p. 7, pos. 26/1, N | ADIMED | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.8 | p. 7, pos. 27/1, N | ADP (Assistenza domiciliare programmata ex ACN MMG) | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.9 | p. 7, pos. 28/1, N | Domicilio con FKT | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.10 | p. 8, pos. 29/1, N | Assistenza Farmaceutica Territoriale | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.11 | p. 8, pos. 30/1, N | Servizio Protesi/Ausili | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.12 | p. 8, pos. 31/1, N | Nutrizione Artificiale Domiciliare (prescrizione e fornitura) | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.13 | p. 8, pos. 32/1, N | SAD (Servizio Assistenza Domiciliare) | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.14 | p. 8, pos. 33/1, N | Servizi Sociali | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.15 | p. 8, pos. 34/1, N | Servizi Salute Mentale | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.16 | p. 8, pos. 35/1, N | Servizi Dipendenze | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.17 | p. 8, pos. 36/1, N | Servizi Disabilità | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.18 | p. 8, pos. 37/1, N | IAF e Consultori | SI → `required` | `allowed_values` | CONFERMATA |  | ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.19 | p. 8, pos. 38/1, N | Riattivazione ADI | SI → `optional` + `required_if` | `allowed_values` | CONFERMATA | D-10 | proposta_domicilio_non_assistito, proposta_decesso, definitivo_domicilio_non_assistito, definitivo_decesso, decesso_senza_data_di_ingresso, adi_senza_riattivazione, cure_palliative_senza_riattivazione, riattivazione_vuota_in_struttura, riattivazione_compilata_in_struttura, riattivazione_non_pertinente_con_adi, definitivo_in_struttura_con_primo_accesso_precedente, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.20 | p. 8, pos. 39/1, N | Esito valutazione | SI → `required` | `allowed_values` | CONFERMATA |  | definitivo_dopo_proposta_non_idonea, ogni_campo_obbligatorio_vuoto, ogni_dominio_chiuso, ogni_campo_numerico_o_data |
| 3.21 | p. 8, pos. 40/8, D | Data chiusura/approvazione | SI → `required` | `date` | CONFERMATA |  | valutazione_prima_della_segnalazione, chiusura_prima_della_valutazione, date_tutte_uguali, ogni_campo_obbligatorio_vuoto, ogni_campo_numerico_o_data |
| 3.22 | p. 8, pos. 48/4, AN | Ora chiusura/approvazione | SI → `required` | `regex` | CONFERMATA |  | proposta_ora_errata, ogni_campo_obbligatorio_vuoto |
| 3.23 | p. 8, pos. 52/8, D | Data chiusura asset/servizio (data effettiva dimissione dal servizio proponente) | SI → `optional` + `required_if` | `date` | CONFERMATA | D-11 | definitivo_senza_data_chiusura, proposta_con_data_chiusura, proposta_con_tutti_i_dati_di_chiusura, proposta_con_date_di_chiusura_non_in_ordine, date_tutte_uguali, chiusura_ultimo_giorno_del_trimestre, chiusura_nel_trimestre_successivo, chiusura_nell_anno_successivo, ogni_campo_numerico_o_data |
| 3.24 | p. 8, pos. 60/4, AN | Ora chiusura asset/servizio (ora effettiva dimissione dal servizio proponente) | SI → `optional` + `required_if` | `regex` | CONFERMATA | D-11 | definitivo_senza_ora_chiusura, proposta_con_tutti_i_dati_di_chiusura, proposta_con_date_di_chiusura_non_in_ordine, ora_chiusura_errata |
| 3.25 | p. 8, pos. 64/8, D | Data ingresso in asset definitivo | SI → `optional` + `required_if` | `date` | CONFERMATA | D-11 | decesso_senza_data_di_ingresso, definitivo_senza_data_ingresso, proposta_con_tutti_i_dati_di_chiusura, proposta_con_date_di_chiusura_non_in_ordine, proposta_con_data_di_ingresso_inesistente, ingresso_prima_della_chiusura, date_tutte_uguali, chiusura_ultimo_giorno_del_trimestre, chiusura_nel_trimestre_successivo, chiusura_nell_anno_successivo, ogni_campo_numerico_o_data |
| 3.26 | p. 8, pos. 72/4, AN | Ora ingresso in asset definitivo | NO → `optional` | `regex` | CONFERMATA |  | definitivo_senza_ora_ingresso_e_primo_accesso, proposta_con_tutti_i_dati_di_chiusura, proposta_con_date_di_chiusura_non_in_ordine, ora_ingresso_errata |
| 3.27 | p. 8, pos. 76/8, D | Data primo accesso ADI / CP | NO → `optional` | `date` | CONFERMATA |  | definitivo_domicilio_non_assistito, definitivo_decesso, decesso_senza_data_di_ingresso, riattivazione_vuota_in_struttura, riattivazione_compilata_in_struttura, definitivo_senza_ora_ingresso_e_primo_accesso, proposta_con_tutti_i_dati_di_chiusura, proposta_con_date_di_chiusura_non_in_ordine, definitivo_in_struttura_con_primo_accesso_precedente, primo_accesso_prima_dell_ingresso, date_tutte_uguali, chiusura_ultimo_giorno_del_trimestre, chiusura_nel_trimestre_successivo, chiusura_nell_anno_successivo, ogni_campo_numerico_o_data |

| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |
|---|---|---|---|---|---|---|
| COT-C-PATIENT | Decreto 58/2025, allegato B, p. 1 | `record_exists` | `E_RELATED_RECORD_MISSING` | CONFERMATA | D-03 | valido, senza_anagrafica |
| COT-C-ONLY-DEFINITIVE | 3.5, p. 7 | `regex` | `E_COT_SETTING_ONLY_DEFINITIVE` | CONFERMATA |  | proposta_domicilio_non_assistito, proposta_decesso, definitivo_domicilio_non_assistito, definitivo_decesso |
| COT-C-SUITABLE-PROPOSAL | Decreto 58/2025, allegato B, p. 4 | `set_exists` | `E_COT_PROPOSAL_MISSING` | DERIVATA | D-03 | valido, definitivo_senza_proposta, definitivo_dopo_proposta_non_idonea |
| COT-C-EVALUATION-DATE | 2.8, p. 5; 3.21, p. 8 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-12 | valutazione_prima_della_segnalazione, date_tutte_uguali |
| COT-C-CLOSING-DATE | 3.21, p. 8; 3.23, p. 8 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-12 | proposta_con_date_di_chiusura_non_in_ordine, chiusura_prima_della_valutazione, date_tutte_uguali |
| COT-C-ENTRY-DATE | 3.23, p. 8; 3.25, p. 8 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-12 | proposta_con_date_di_chiusura_non_in_ordine, ingresso_prima_della_chiusura, date_tutte_uguali |
| COT-C-FIRST-ACCESS-DATE | 3.25, p. 8; 3.27, p. 8 | `field_compare` | `E_TEMPORAL_ORDER` | DERIVATA | D-12 | proposta_con_date_di_chiusura_non_in_ordine, definitivo_in_struttura_con_primo_accesso_precedente, primo_accesso_prima_dell_ingresso, date_tutte_uguali |
| COT-C-PERIOD | 3.23, p. 8; Decreto 58/2025, allegato B, p. 5 | `derived_compare` | `E_COT_REPORTING_PERIOD` | DERIVATA | D-01, D-02 | chiusura_ultimo_giorno_del_trimestre, chiusura_nel_trimestre_successivo, chiusura_nel_trimestre_precedente, chiusura_nell_anno_precedente, chiusura_nell_anno_successivo |

| Requisito non eseguito | Campi | Motivo | Stato |
|---|---|---|---|
| COT-C-CONDITIONED | 3.19, 3.23, 3.24, 3.25, 3.26, 3.27 | Fuori dalla loro condizione i campi sono facoltativi: se compilati si controlla solo il valore. | LIMITE ACCETTATO, D-08, D-10 |
| COT-C-PRIORITY | 3.5 | Priorità fra setting multipli: il tracciato riporta solo il setting principale. | LIMITE ACCETTATO, D-14 |
| COT-C-OUTCOME | 3.20 | La fonte non dice quale esito deve avere un setting definitivo né quante proposte idonee sono ammesse. | LIMITE ACCETTATO, D-14 |

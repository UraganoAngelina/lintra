# Schema authoring Lintra — contratto di formato 1

Stato: **APPROVATO / T-P0-07 DONE**, 2026-10-19.
L’autore ha approvato il contratto completo del commit 72f9f5e: formato 1,
JSON Schema, esempi, mapping, policy persistenti ed estensioni compiled.
I riferimenti a «proposta» nel seguito descrivono il testo ora approvato.
Nessun compiler Rust, storage o validatore normativo è implementato qui.

## Fonti, autorità e perimetro

Riferimenti: [ARCH](ARCHITECTURE.md) §7–12, §21–22, §39C.2, §45;
[DET](DETAILED_DESIGN.md) §8–21, §35–37, §66–72, §91, §106, §155,
Addendum A.1 e §166–174; [Piano](MASTER_IMPLEMENTATION_PLAN.md) §4,
§9/P0, §14; [persistenza core](PERSISTENCE_CORE_SPEC.md).
T-P0-03/04/05 sono stati verificati contro le fonti con i checker documentali.
Le [decisioni umane](normative/DECISIONS.md) e i dossier
[SIOC](normative/sioc/rules-and-joins.md) / [CAD](normative/cad/rules-and-joins.md)
restano la fonte delle regole dei rispettivi profili.

**CNF-LINTRA-DSL-01 risolta dall’autore:** approvata la proposta A limitata
alle operazioni richieste: substring, età compiuta, differenza fra anni.
Il rinvio Piano §13.5/DET §135 è derogato solo per queste necessità.
Nessuna funzione arbitraria o implementazione anticipata; le task future
mantengono prerequisiti, quality gate e test. I documenti sorgente restano
inalterati; la decisione e il necessario allineamento delle task sono nel
registro, non una modifica silenziosa al piano.

Gli artefatti normativi ricevuti sono materiale di import, non esempi già
conformi a questo nuovo formato. Il flow aggregato SIOC è autorevole per
quel profilo; la discrepanza 2026-04-20 del flow e 2025-12-16 dei trace si
conserva nella provenienza. Non si sceglie implicitamente una versione.

## Artefatti e grammatica autoritativa della proposta

- [flow.schema.json](schema-authoring/flow.schema.json): JSON Schema 2020-12,
  oggetti operativi chiusi e operatori enumerati; `$defs` contiene ogni nodo.
- [manifest.schema.json](schema-authoring/manifest.schema.json): manifest di bundle.
- [lowering.json](schema-authoring/lowering.json): mapping raw→compiled e import legacy.
- [Indice ed esempi completi](schema-authoring/README.md): tre flow sintetici,
  dataset dimostrativo e manifest con hash reali.

Per dettagli di proprietà obbligatorie, union e tipi fa fede il JSON Schema
collegato. Campi sconosciuti e operatori arbitrari sono invalidi. Solo
`source` e `regulatory_metadata` sono oggetti metadata aperti: il runtime
non esegue né interpreta come istruzioni il loro contenuto.
JSON Schema controlla la grammatica; riferimenti, byte codificati,
compatibilità e semantica richiedono i controlli del compiler elencati sotto.

## Identità del flow e versioni

Ogni flow dichiara obbligatoriamente schema_format_version, flow_id,
schema_version, regulatory_version, source, encoding, required_capabilities,
parameters, reference_data, traces e persistence_policy (null se non attiva).

| Valore | Significato |
|---|---|
| schema_format_version = 1 | Intero u32: versione del contratto dati motore |
| schema_version | Revisione operativa del profilo; mappata a SchemaKey.version |
| regulatory_version | Versione della fonte normativa; non sostituisce la revisione operativa |
| bundle_version | Revisione dell’insieme di file distribuito |
| canonical_schema_version legacy | Metadato DSL della fonte ricevuta, da conservare nella provenienza |

DEC-AUTHORING-FORMAT-01 propone il primo formato numerico 1: nessuna
conversione implicita da "1.0.0", nessun default se manca il formato.
La selezione usa flow_id + schema_version, poi trace id; niente latest.
Qualsiasi cambiamento semantico produce una nuova revisione del profilo.
Un formato strutturale incompatibile richiede un nuovo numero di formato;
un operatore nuovo richiede una capability versionata riconosciuta.
La prima release compatibile definirà la versione minima del binario;
non si inventa oggi un numero di release non implementata.

### Mappa formato / eseguibile CNF-FORMAT-01 — approvata

L’autore ha approvato «Approvo la mappa con baseline di sviluppo 0.1.0».
La [mappa ufficiale](schema-authoring/FORMAT_COMPATIBILITY.md) assegna al
formato 1 la baseline minima di sviluppo 0.1.0, compiler verificato b658e05;
non la presenta come release pubblicata. Formato 0 e numeri 2..=u32::MAX
non hanno una specifica o un eseguibile compatibile dichiarato: la versione
minima non è applicabile a un formato non definito. Input assenti/non conformi
sono errori di caricamento senza default. Ogni futuro formato avrà un’entry
con versione minima concreta quando viene definito, senza deduzioni da semver.
Questa mappa non dichiara implementata local.v1 completa e non modifica i JSON.

## Import, mapping e preservazione della fonte

L’import è esplicito e revisionato, mai un fallback durante la validazione:

1. Conservare artefatto originale/hash e metadati di fonte, incluso source_id.
2. Produrre una nuova revisione con formato numerico, binding e policy esplicite.
3. Normalizzare gli alias confermati: AN e A SIOC→alphanumeric; N→numeric;
   D/Data→date; T CAD→alphanumeric con constraint posizionale. Gli altri
   alias richiedono mapping dichiarato, non un’euristica sul nome.
4. Trasformare i costrutti secondo lowering.json; conservare le clausole
   non eseguibili deliberate con decision_reference e motivazione.
5. Trasferire le decisioni umane correnti senza cambiare gli originali.
6. Lint, revisione del diff e fixture normative nelle task successive.

La rinomina trace_id→id/trace_name→name è un mapping esplicito, non una
lettura ambigua di due proprietà concorrenti. Nessuna equivalenza automatica
fra regole di versioni diverse o fra PK diverse. T-P0-08 produrrà i profili
canonici solo dopo l’accettazione di questo contratto e i propri prerequisiti.

Le fonti legacy hanno 19 kind di constraint e 14 kind di assertion: tutti
sono tracciati in lowering.json. `structure_only` significa controlli fisici
senza ulteriore semantica: si conserva in metadata, non si crea un executor
fittizio. `_if_present` passa dallo stage comune missing/presence, senza
saltare il controllo di obbligatorietà. Le formule named sono risolte e
inlined con rilevamento dei cicli. Ogni uso ne copia il contenuto: oltre
65.536 nodi copiati in una sola espressione il compiler rifiuta lo schema con
`UnsupportedConstruct`, prima di esaurire la memoria (T-UR-017).

## Trace, campi e range fisici

Un trace contiene id, name, record_length, fields ordinati, record_key,
joins, identity, named_conditions, derived_values, repeated_groups, rules
ordinate e documented_non_executable_rules. Una lista vuota è esplicita.
Identificativi non vuoti, unici nel rispettivo scope, case-sensitive;
il compiler rifiuta spazi esterni e identificativi ambigui, non li corregge.

Ogni campo ha id, name, physical, missing_value, presence e constraints;
regulatory_metadata è opzionale. Posizioni start one-based e length in byte,
interi positivi entro u32. Conversione unica in [start-1, start-1+length),
con overflow, gap, overlap e record_length verificati prima dell’esecuzione.
L’ordine dei campi non è derivato da HashMap.

Tipi ammessi in formato 1:

| Tipo | Lessico e significato |
|---|---|
| numeric | Cifre ASCII 0–9 del logical value, almeno una; range e confronti numerici su interi decimali senza floating point. Nessun segno o separatore implicito |
| alphanumeric | Testo compatibile con encoding/profilo esplicito; nessun dominio automatico A–Z/0–9 dedotto dal nome AN |
| date | Esattamente 8 byte ASCII DDMMYYYY; giorno/mese/anno calendario validi, anni 0001–9999; niente timezone o ordinamento lessicografico delle date |

Alphabetic e Decimal esistono nel design concettuale ma non sono richiesti
dai campi ricevuti: non sono ammessi da questo formato e non si inventano
separatore decimale, segno, scala o repertorio alfabetico. La loro introduzione
richiederà evidenza, aggiornamento del contratto ed esempi dedicati.

### Formato 2 — Decimal per importi, ratifica 2026-10-22

L'autore ha approvato l'estensione [Decimal importi](proposals/decimal-amount-contract.md).
Il [meta-schema formato 2](schema-authoring/flow-v2.schema.json) aggiunge soltanto
il physical Decimal; [quello formato 1](schema-authoring/flow.schema.json) resta
invariato. Numeric/AN/Date e i loro vincoli conservano la semantica precedente.
La selezione del formato resta obbligatoria e non abilita capability assenti.

Il nuovo nodo è esplicito, senza default:

```json
{"type":"decimal","start":1,"length":7,"scale":2,"decimal_separator":".","sign_policy":"unsigned","alignment":{"kind":"exact"}}
```

Il profilo importi richiede almeno quattro byte: una o più cifre ASCII intere,
punto al terzultimo byte, esattamente due cifre ASCII frazionarie. Segni +/-,
separatori delle migliaia, esponenti, spazi interni e cifre Unicode non ammessi.
Zero ammesso; 0.00 non è automaticamente assenza. Presenza/MissingValuePolicy
restano esplicite e precedono il datatype. Exact mantiene la larghezza fisica:
nessuna estrazione logical può spostare il punto o eliminare cifre frazionarie.

Per sette byte: 0012.34 e 0000.00 validi; 0012,34, 0012.3 seguito da spazio,
012.340, -012.34 e 1,23.45 invalidi. Il formato 1 rifiuta Decimal anche se
l'AST raw superset è deserializzabile: linter/compiler impediscono di renderlo
eseguibile fuori dal formato ratificato.

Decimal si dichiara soltanto per importi monetari diretti. Nomi come
compartecipazione o quota non determinano il tipo: i codici/categorie con range
o domini ricevuti restano Numeric/AN con tutti i vincoli precedenti, senza
migrazioni automatiche delle baseline. L'esempio
[amount-flow.json](schema-authoring/examples/format2/amount-flow.json) è solo
sintetico: mostra importo Decimal e codice Numeric con range 1–4 indipendenti.
Non fa parte del vecchio manifest dimostrativo formato 1, che resta invariato.

Il motore riceve DecimalSpec verificata e legge i parametri dello schema; nessuna
condizione SIOC/CAD o riconoscimento di ID/nome. Nessun floating point, rounding,
troncamento o conversione implicita di NumericRange in centesimi/parte intera:
NumericRange resta ammesso su Numeric e viene rifiutato su Decimal.
La mappa [compatibilità](schema-authoring/FORMAT_COMPATIBILITY.md) distingue
le consegne di sviluppo con lo stesso package version tramite commit verificati.

`encoding.mode = runtime_required`, posizione byte. Nessuna code page di
sistema. Prima di compile, il servizio lega il profilo di encoding esplicito
fornito dall’adapter al RawEncodingSpec in memoria, conservando configurazione
originale/hash e scelta nei metadati del run. SchemaCompiler::compile(raw)
non cambia signature: deve ricevere encoding risolto per verificare literal
e range e costruire CompiledFlowSchema immutabile. Se manca il binding, il
preflight fallisce; nessun compiled schema fidato con literal non verificati.
DEC-13 resta aperta sui profili concreti dei dati regionali, non sulla scelta
di usare un encoding esplicito. Nessun default viene dedotto da questi esempi.

`lexical.kind = encoded_text` verifica rappresentazione valida nell’encoding
selezionato. `byte_set` dichiara allowed_bytes e lowercase_bytes: insiemi di
byte 0–255, senza locale; lowercase_bytes dev’essere sottoinsieme dei byte
ammessi. La codifica resta comunque da verificare. `no_lowercase` richiede
una classe di minuscole esplicita; encoded_text da solo non la fornisce e
non autorizza un case-folding scelto dal motore.

## Raw, logical, padding e assenza

Raw è lo slice esatto. Il logical si ricava soltanto dall’allineamento
esplicito. Decisione successiva dell'autore per T-P6-03 / DET §44: il controllo
fisico del padding è fuori ambito per il formato 1, senza residuo aperto e
senza E_ALIGNMENT; gli errori sui valori emergono dagli stage successivi.
Larghezza record, presenza e chiavi rimangono controlli distinti. Uno spazio
iniziale nel testo libero resta contenuto lecito, non padding implicito.
Le policy di estrazione sono:

- right_pad: fill_byte e content_policy strip_trailing_fill o preserve_width;
- left_pad: fill_byte e content_policy strip_leading_fill o preserve_width;
- exact: nessuna rimozione di padding.

Nessun trim globale, rimozione di zeri o inferenza dal tipo. Se gli zeri
sono significativi nei codici numerici, preserve_width conserva "01";
un confronto numerico può leggere 01 come intero 1 senza riscrivere i byte
usati dai confronti di dominio. Se stripping produce valore vuoto, non si
reinventa uno zero. L’import deve scegliere la policy dal significato
confermato del campo; non basta applicare una rimozione indiscriminata.

Missing si valuta sul raw prima delle constraint:

| kind | Semantica |
|---|---|
| spaces | Esattamente width spazi ASCII |
| exact | Byte codificati del raw literal, di larghezza esatta |
| any_of | Una delle rappresentazioni raw esplicite, tutte di larghezza esatta |
| never_missing | Nessuna rappresentazione è fisicamente mancante |

Un literal JSON si codifica nel profilo risolto, non si misura in code point.
I literal raw devono avere la larghezza del campo; domini logical non vengono
paddati di nascosto. Nessun default AllZeros: `000` CAD è semantico valido
per B1.2.12, mentre tre spazi sono mancanti come deciso dall’autore.

## Presenza e DSL delle condizioni

Presenza normalizzata: base required/optional, required_if[], forbidden_if[].
Le condizioni si valutano su contesto disponibile indipendentemente
all’ordine dei campi. OBB→required e FAC→optional sono import dichiarati;
NBB conserva la base e le condizioni approvate del campo, non diventa
un required globale. Conflitti richiesto/vietato sono visibili; Unknown
propaga secondo DET §19–22, non false e non validazione superata.

Expr è la union chiusa di eq, ne, in, not_in, is_present, is_missing, and,
or, not, condition, const, derived_eq, derived_compare. and/or sono liste non vuote; const
rappresenta true/false senza sfruttare una convenzione implicita sulle liste
vuote. Eq/Ne/In/NotIn confrontano literal string su byte logical codificati.
Non si trasforma un campo mancante in stringa vuota per farlo confrontare.

Ref locale: `{ "field": "ID" }`; esterna: trace + field + join, come negli
esempi completi. Le esterne risolvono tramite join dichiarato; un set non
ridotto non può essere usato arbitrariamente come singolo record.
DerivedCompare confronta un derivato con un literal tipizzato, necessario
per soglie di presenza o rami per anno. DerivedEq confronta con il tipo del piano derivato: byte oppure intero
(parsing numerico del campo quando il piano produce intero).

Il compiler risolve campi, condizioni e dipendenze, rileva cicli, valida
compatibilità dei tipi e produce field_index/JoinId. L’evaluator non esegue
nomi di funzioni o codice proveniente da stringhe. FALSE AND UNKNOWN=FALSE,
TRUE AND UNKNOWN=UNKNOWN, TRUE OR UNKNOWN=TRUE, FALSE OR UNKNOWN=UNKNOWN,
NOT UNKNOWN=UNKNOWN; le altre combinazioni sono quelle Boolean ordinarie.

## Valori derivati approvati e casi limite

| kind | Parametri e risultato |
|---|---|
| substring | source_ref, target raw/logical, start one-based e length in byte; risultato byte string, range controllato, niente slice fuori limite |
| age_in_completed_years | birth_date_ref, reference_date_ref, DDMMYYYY, leap_day_anniversary esplicita feb28 oppure mar01; intero di anni compiuti |
| calendar_year_delta | Stessi riferimenti data e formato; year(reference)−year(birth), senza confronto del compleanno |
| calendar_quarter | Formato 3: source_ref data dello stesso tracciato, DDMMYYYY; trimestre solare, intero da 1 a 4 |

Nessun piano muta i campi sorgente. Input mancante/invalido o join ambiguo
produce Unknown con motivo; mai data fittizia. La scelta per il compleanno
29 febbraio nei non bisestili è un parametro obbligatorio, senza default
normativo: l’esempio usa mar01 soltanto a titolo sintetico; il profilo reale
richiede conferma prima del freeze. La data resta gregoriana valida.
Età negativa non fa wrap di un unsigned; le constraint del profilo decidono
il suo significato. SIOC usa anni compiuti, CAD differenza degli anni.

La deroga ID legacy si esprime con condizioni sui derivati substring
dell’anno di inizio e fine, confrontati con "2025"/"2026"; l’esempio
legacy_example mostra la forma del guard, senza assegnare norme al flow
sintetico. Nell’import reale i vincoli otto cifre/prefisso/progressivo
devono diventare assertion condizionali nel ramo pertinente, lasciando
comuni presenza, caratteri ammessi, non-tutti-zeri e padding. Un contesto
ignoto non sceglie automaticamente il ramo più restrittivo.

## Constraint e assertion

Ogni constraint è tipizzata; il compiler rifiuta applicazioni incompatibili.
I nodi sono esemplificati nel flow local e definiti in $defs/constraint:

| kind | Controllo |
|---|---|
| allowed_values | Appartenenza a valori raw oppure logical espliciti |
| numeric_range | Limiti interi inclusivi, min≤max |
| regex | Pattern regolare su raw/logical, match required/forbidden; niente backreference, lookaround o scripting; pattern non supportato è SchemaIssue |
| reference_data | Dataset versionati dichiarati, fallback_values espliciti, eventuali metadata_bindings tipizzati |
| logical_length | Numero esatto di byte logical |
| substring_not_equals | Slice byte valido e target esplicito, confronto con literal |
| no_lowercase | Nessun byte della classe minuscole esplicita del profilo |
| date | DDMMYYYY e validità calendario; nessuna disattivazione implicita |
| composite_segments | Segmenti one-based con equals o lookup dichiarato |
| positional_bitset | Posizioni start/length e valori di un byte; when/otherwise espliciti, inclusi spazi inutilizzati o fissi |
| non_empty | Logical non vuoto dopo padding esplicito |

Positional_bitset lavora sulle posizioni raw, non su una stringa con coda
rimossa. Il compiler richiede copertura/non sovrapposizione entro il campo
per la struttura posizionale dichiarata; le classi di valori sono encodeable
in un byte. Il T70 CAD resta un constraint, non un tipo nuovo.

Le rule hanno id, when, assertions ordinate, error_code simbolico e
message_template. Le assertion chiuse sono constraint su Ref, field_present,
field_compare, equals_concat, condition_true, derived_compare, record_exists,
set_exists, substring_equals_derived_year. Operandi dei confronti sono ref
o literal, con value_type bytes/integer/date esplicito. Confronti data
usano date valide; concat preserva l’ordine; year_digits ammette 2 o 4.
SetExists applica il predicate a ciascun record del target del join:
i ref locali del predicate appartengono al trace target, non al sorgente.

Gli esempi legacy raw_equals/logical_equals diventano allowed_values singleton
col target corretto; composite diventa composite_segments; not_allowed_values
diventa condition_true con not(in(...)). Nessuna regex costruita interpolando
valori normativi. Le formule non supportate sono errori di schema.

## Identità, PK, gruppi e diagnostica

Record_key dichiara fields ordinati, uniqueness_scope trace ed error_code;
non è l’identità diagnostica o il solo progressivo. Identity è una lista di
binding target/field: sioc_record_id, fiscal_code, episode_id o technical;
solo technical richiede technical_name. Estrarre dopo controllo lunghezza,
senza dedurre che un campo CF/altro identificativo contenga sempre un CF.
I dati persistenti non coincidono con il contenuto diagnostico in chiaro.

Repeated_groups dichiara fields, required_slots/optional_slots, contiguity,
unique_non_missing e opzionale unused_slot_value. I ref sono locali;
non si crea una join fra slot. Nessuna contiguità/unicità implicita.

Errori simbolici stabili E_* (DET §51), mai E010/E003/E012 in output.
Le numerazioni ricevute restano metadata; mapping versionato e centralizzato
in T-P2-02/T-P5: ad esempio assenza correlata→E_RELATED_RECORD_MISSING,
constraint cross-field→E_CROSS_FIELD. Non si cambia la condizione che causa
la violazione per rinominare un codice. I codici specifici approvati del
profilo sono registrati come RegulatoryRule. Gli E_EXAMPLE_* degli esempi
non sono codici normativi assegnati a SIOC/CAD.

I template sono testo con placeholder consentiti e verificati dal compiler,
non espressioni. Ordine errori trace→riga→campo→stage→regola secondo il
compiled plan; no PHI in log, path o file di fixture.

## Join scalari, insiemi e policy

Join dichiara id, target_trace, source_fields e target_fields ordinate,
cardinality, scope, namespace_parameters, on_missing_record e on_missing_trace.
Tuple collision-safe, non concat con separatore ambiguo. Scope esplicito
current_submission, history_including_current oppure history_unless_current;
parametri di namespace
richiesti e verificati prima di qualsiasi join/storico.

| cardinality | Insieme di riscontri ammesso |
|---|---|
| zero_or_one | 0 o 1 |
| exactly_one | 1 |
| one_or_many | Almeno 1, nessun first() |
| zero_or_many | Anche insieme vuoto lecito: estensione contrattuale richiesta da CAD |

Le cardinalità minime e le missing policy devono essere coerenti: min=1
con nessun record disponibile richiede violation, oppure unknown se universo
non disponibile. zero_or_one può dichiarare not_applicable. Il massimo è
verificato prima di accedere a un valore scalare. Duplicati non sono eliminati
silenziosamente per far rispettare la cardinalità.

Ogni policy contiene policy, diagnostic.code e message_template; error_code
è obbligatorio solo per violation e vietato negli altri casi. Policy ammesse:
violation (violazione accertata), not_applicable (regola fuori ambito,
spiegazione esplicita), unknown (non valutabile, motivo conservato).
Un input non fornito è distinto da un insieme verificato senza riscontri.

**Decisione SIOC vincolante:** anagrafica presente ma ricovero correlato
assente → NotApplicable, senza errore di parent mancante, con testo esplicito
«Anagrafica presente; dati del ricovero correlato assenti». Non diventa
Satisfied e non si applica a target multiplo o data invalida di target presente.
L’esito deve conservare uno stato di non applicabilità con motivo e JoinId:
il futuro RuleValidationResult/diagnostic outcome va allineato a questa
semantica senza riusare Satisfied o Unknown per nasconderla.

Riduzione facoltativa consensus: include_if sul target, fields come tupla,
una sola tupla distinta→proiezione scalare; più tuple→Unknown con diagnostica;
nessuna tupla→policy esplicita del join. Non prendere una data da un record e
il motivo da un altro. Questo chiude la proposta DEC-05-CAD-EVENT-CONTEXT
nel contratto da revisionare, senza assegnare nuove violazioni normative.

## Reference bindings e capability

Ogni reference binding ha id locale, dataset_id/version, SHA-256 dei byte,
path relativo al bundle e metadata_attributes dichiarati. Tutte le dependency
usate devono esistere; mancanza/corruzione/incompatibilità è errore di
preparazione, non valore paziente fuori dominio. Lookup su chiave codificata
senza rimozione di punti/zeri non dichiarata. MetadataBindings specifica
attributo, operand (record ref oppure derivato locale), operatore e tipo.
Il valore del record/derivato è l’operando sinistro; l’attributo del dataset
è il destro. lt/le/gt/ge esprimono soglie, in/not_in richiedono un insieme
compatibile; tipi o attributi incompatibili sono errori di preparazione. Un generico sex:true/age:true legacy
non basta: occorrono binding e semantica della tabella, senza inventarli.
Il formato dei provider e le versioni reali restano in REFERENCE_DATA_SPEC
quando i dati saranno disponibili; il dataset d’esempio non è quel contratto.

Le capability sono identificatori di operazioni chiuse, non plugin di codice:

| Capability | Piano richiesto |
|---|---|
| local.v1 | Tipi fisici, padding/missing, scalar constraint e chiavi locali |
| expressions.v1 | DSL/presenza/rule e assertion locali |
| joins.v1 | Join espliciti, cardinalità e missing policy |
| joins.sets.v1 / joins.consensus.v1 | Insiemi / riduzione deterministica |
| derived.substring.v1 | Sottostringa byte |
| derived.age_in_completed_years.v1 | Età compiuta |
| derived.calendar_year_delta.v1 | Differenza anni |
| derived.calendar_quarter.v1 | Trimestre solare di una data, formato 3 |
| parameters.compare.v1 | Confronto di un valore derivato con un parametro dell’invio |
| reference_metadata.v1 | Lookup con binding metadata |
| persistence.audit.v1 / persistence.snapshot.v1 | Audit / snapshot e invarianti storici |
| history.existence.v1 | Esistenza nell’insieme storico incluso invio corrente |
| temporal.intervals.v1 / temporal.after_date.v1 / temporal.inactivity.v1 | Piani temporali definiti sotto |

Il compiler inferisce anche le capability dall’AST e verifica che siano
dichiarate. Capability sconosciuta, mancante o non implementata blocca la
compilazione; un motore non pubblicizza una capability implementata solo
parzialmente. Non è sufficiente che il numero di formato sia riconosciuto.
Nessuna di queste capability è dichiarata implementata nello scaffold attuale.

#### Ingresso snapshot storico implementato in T-CAD-12

Nel percorso esplicito `SchemaCompiler::compile_historical_snapshot` e
`HistoricalValidationService::validate_snapshot`, formato3 ammette
`history_including_current` / `set_exists` / Eq fra un campo locale target e
un literal. Richiede policy snapshot, compatibilità esatta di schema/hash,
namespace dichiarato, zero_or_many senza consensus e dipendenze when locali
risolte. Una join identifica un solo predicato semantico; AST differenti,
riduzioni scalari o temporali storiche non implementate sono rifiutate.
`history_unless_current` pone la stessa domanda da un altro tracciato, soltanto
per le entità senza un record target nell'invio corrente: un requisito
dell'evento vale così anche quando il suo file è vuoto, e non è segnalato due
volte quando il record c'è: lì la regola risulta non applicabile
(`I_HISTORY_ASKED_ON_TARGET`), mai soddisfatta, perché risponde l'altro tracciato. Due join con stesso target, stessa correlazione e
stesso predicato condividono fatti e origini (T-UR-078).
I percorsi ordinario e audit-only conservano il rifiuto di questo profilo.

PASS1 produce fatti minimi dalla stessa riga e validità dei singoli operandi;
PASS2 usa il lifecycle qualificato L1. True richiede witness valido, False
richiede origine C1 e copertura completa, altrimenti Unknown. Il primo snapshot
non prova un'origine. Input mancante richiede consenso esatto ma resta una
lacuna. Run non definitivo/invalid/cancelled/truncated è ValidationOnly.
La preview impegna fatti e origini; soltanto l'approvazione esplicita li pubblica
atomicamente. Vedere [contratto adottato](verification/ADR-HISTORY-EXISTENCE-001-implementation-contract.md)
e [implementazione e matrice](verification/T-CAD-12-runtime-implementation.md).

### Deroga di sviluppo CNF-COMPILER-01 — approvata

L’autore ha approvato la proposta A del [dossier T-P3-05](verification/T-P3-05-preflight.md):
«Approvo A: compiler incrementale con rifiuto esplicito dei costrutti esclusi».
Durante la consegna incrementale, il compiler può accettare local.v1 solo
per schemi i cui costrutti presenti siano tutti supportati e verificati;
la dichiarazione local.v1 rimane obbligatoria. Ogni costrutto escluso e ogni
altra capability non supportata causa Error, senza no-op o cancellazioni.
Questa deroga riguarda il gate del compiler, non autorizza il motore a
pubblicizzare local.v1 completa. Non cambia formato JSON, baseline normative,
encoding regionale o la signature compile(raw). Il binding di encoding
previsto sopra è una proprietà solo Rust in memoria, esclusa dal JSON.
Lo scope esatto di ogni consegna rimane nel relativo report di verifica.

## Persistenza e piani temporali

Persistence_policy null significa nessuna policy persistente attiva; non
attivarne una perché un backend è disponibile. Altrimenti contiene:

- namespace_parameters, tutti obbligatori; version_compatibility same_schema_version
  oppure declared_group con elenco di versioni e id gruppo espliciti;
- run_uniqueness e cross_run_audit, ciascuna con trace e record_key;
- history_identity_invariants con progressive_fields/event_fields e policy
  di riattivazione/errore di riassegnazione;
- snapshot null oppure scope, parametri anno/trimestre, approvazione immutabile,
  require_explicit_approval, commit atomic_idempotent e missing_trace_policy;
- temporal_rules esplicite e storage_protection external_secure_configuration_required.

Una compatibility group non converte automaticamente PK diverse: il compiler
verifica compatibilità delle proiezioni e blocca equivalenze non dichiarabili.
Nessuna versione condivisa dedotta dalla sola identità flow_id. Scope ULSS,
tracciato e chiavi pseudonimizzate restano separati; chiavi/credenziali/driver
si configurano fuori dallo schema. Minime proiezioni protette, niente CF o
righe originali in chiaro nello storage default.

Snapshot: trace assente conserva lo storico; trace presente è una vista
completa dichiarata, anche se vuota, e richiede il percorso di consenso
previsto. Warning più PROCEED/ABORT prima della revisione storica quando
mancano trace. Preview non mutante, approvazione esplicita, commit atomico
idempotente con controllo generazione; sessione approvata immutabile. Non si
implementano qui storage, cifratura o recovery.

Tre piani temporali tipizzati, tutti esemplificati in history-flow:

| kind | Semantica |
|---|---|
| interval_exclusion | owner point_field contro intervalli dal join target; inizio/fine aperti, fine mancante estesa all’orizzonte; when locale, input assente con policy esplicita |
| after_date_restriction | Data del record strettamente successiva alla conclusione risolta; target_when sul target, forbidden_values sul campo sorgente; confini stessa data tollerati |
| inactivity_with_pauses | Quattro insiemi dichiarati (valutazioni, sospensioni, accessi, prestazioni), correlazione access_fields/provision_fields senza progressivi, ultima attività abbinata o inizio evento, tre mesi/parametro calendar_months, unione pause e proroga a punto fisso |

Per inattività: addition mesi con clamp al fine mese, giorni strettamente
interni dell’unione delle sospensioni, sospensione aperta fino a fine trimestre,
valutazione a fine trimestre. Evento già concluso legittimamente non richiede
una seconda chiusura; input indispensabile assente→Unknown. I mapping CAD
sono configurazione esterna; nessun nome campo o codice CAD nel core.
Le tuple di inizio/conclusione confliggenti generano indeterminatezza con
diagnostica, non selezione first(); il compiler richiede il piano di consenso
necessario, anche quando più valutazioni sono disponibili.

L’iniziale CAD è set_exists su B1 nello storico dell’evento incluso corrente:
almeno una 2.8=1; non esattamente una né una per trimestre. Zero input non
è zero record accertati. Le PK C/D mantengono i progressivi; la correlazione
tra accesso e prestazione li esclude. Le sette estensioni runtime CAD ricevute
restano requisiti da compilare/testare, non policy disabilitate. La frase
legacy «outside generic core» è superata da ADR-PERSIST-001.

## Controlli richiesti al futuro compiler

JSON Schema non prova da solo la compilabilità. Il compiler deve:

1. Verificare formato, versioni, id, capability e binding di encoding/parametri.
2. Verificare layout byte, overflow, gap/overlap, literal e tipo/constraint.
3. Risolvere ogni ref locale/esterna, dataset, condizione, derivato, PK e identity;
   controllare unicità, cicli, enum chiusi e tipi degli operatori.
4. Verificare chiavi source/target di pari arità, namespace/scope, cardinalità,
   missing policy coerenti e compatibilità di ogni riduzione/scalar ref.
5. Verificare min≤max, pattern supportati, substring e bitset nei range,
   classi lessicali, width raw e lunghezze codificate dei valori posizionali.
6. Verificare parametri storici, gruppi di compatibilità e tutti i field role
   dei piani temporali; nessun piano obbligatorio non supportato viene ignorato.
7. Classificare regole locali/cross-record, risolvere i piani compiled tipizzati,
   derivare proiezioni minime ed ordine deterministico, congelare il risultato.

La verifica di questi casi appartiene a P3/P10/P13/PERSIST/CAD; il checker
Python documentale non è un compiler alternativo. Esempi: cicli, ref inesistenti,
regex non valida, PK diverse in gruppo, valore raw non codificabile, B1
confliggenti e target scalare da set non ridotto restano test runtime futuri.

## MANIFEST.json, hash e bundle

Formato proposto: bundle_version, schema_format_version numerico e mappa
files da path relativo portabile a SHA-256 dei byte esatti. Niente assoluti,
drive/UNC, backslash, caratteri di controllo, segmenti . o .. o componenti
vuote. Il preflight verifica anche l’ammissibilità del path sul filesystem
target e non effettua espansioni di home o variabili d’ambiente. Duplicate chiavi
JSON, anche se un parser ordinario le sovrascriverebbe, devono essere rifiutate
in lettura. Hash file distinti dal futuro schema_hash canonico T-P14-03.
Il manifest non include se stesso; SHA256SUMS/archivio/release sono P15.

Cartella esterna selezionata usa esclusivamente quel bundle: schemi,
reference-data e dipendenze devono essere presenti e verificati; niente
fallback a singolo file. Embedded usa lo stesso manifest. Runtime registra
bundle_source, bundle_version, schema_hash e dataset/versioni; non usa path
della macchina di build o della cwd come default.
L’esempio contiene hash reali dei file sintetici ma non è una release né
uno snapshot normativo approvato per la produzione.

## Adeguamenti delle task e accettazione

Proposta di allineamento per le task future, senza cambiare i documenti sorgente:
P3 raw/compiled/capabilities e piani tipizzati; P10 i tre derivati approvati e
lowering di const/derived_eq/derived_compare; P13 cardinalità ZeroOrMany, consenso e policy
NotApplicable con diagnostica; PERSIST core generico e profili CAD dopo i gate.
Riferimenti e payload richiesti sono in lowering.json/compiled_contracts.
Sono estensioni esplicite dei placeholder DET §16–18/§72, ratificate nella
revisione umana di T-P0-07; non executor Builtin con payload arbitrario.

Verifica: [check_authoring.py](verification/check_authoring.py) usa un validatore
JSON Schema reale per meta-schemi, esempi e casi strutturali negativi; controlla
hash, copertura di ogni famiglia, mapping delle fonti e riferimenti degli esempi.
[Report T-P0-07](verification/T-P0-07.md) registra comandi e limiti.
Non dimostra che i profili normativi legacy siano compilati o validi in Rust.

- [x] Deroga circoscritta ai derivati approvata e registrata.
- [x] JSON Schema flow/manifest, tre flow completi e manifest dimostrativo.
- [x] DSL/constraint, identità, presence, join, reference, versioning e persistenza definiti.
- [x] Mapping delle fonti e piani raw→compiled, scope delle task future esplicito.
- [x] Revisione umana finale ricevuta: «Approvo il contratto T-P0-07».

T-P0-07 è DONE dopo la revisione umana del contratto completo. È autorizzata
la verifica della task successiva; G0 e l’eseguibilità dei profili restano
gate separati. Le boundary normative indicate non sono colmate per deduzione.

### Risoluzione dichiarativa dei profili persistenti (T-CAD-01)

`SchemaRegistry::resolve_persistence_profile(&SchemaKey)` risolve una versione
esplicita dal repository selezionato e restituisce `CompiledPersistenceProfile`.
Usa il medesimo contratto raw/manifest dei percorsi ordinari; non aggiunge un
formato CAD separato. L’identità flow/version del file e degli eventuali membri
di `declared_group` deve coincidere con le chiavi richieste. Il namespace non
si deduce dal nome del flusso e una policy nulla rimane disattivata.

Questo accesso espone i piani dichiarativi già supportati, compreso snapshot,
senza produrre uno schema eseguibile. `resolve` continua a richiedere tutte le
capability di validazione; `resolve_historical_audit` continua a escludere
snapshot, identità storiche e regole temporali. Un requisito non supportato
viene rifiutato anche dalla risoluzione dichiarativa: non viene eliminato per
registrare una versione apparentemente compatibile. I piani di identità e
quelli temporali CAD restano alle task successive del profilo.

La registrazione è generica per qualsiasi flow. I test CAD-labelled di
registration usano un layout sintetico esplicito; non sono il profilo CAD
normativo di83campi, né una nuova revisione approvata del candidato ricevuto.
La definizione di PK/ULSS/sessioni e il lowering del candidato sono verificati
nelle task del profilo, separatamente dalla disponibilità di questo accesso.

## Formato 3 — chiavi univoche aggiuntive, 22 dicembre 2026

Un tracciato può dichiarare `unique_keys`, facoltativo, accanto a `record_key`.
Ogni voce ha la stessa forma della chiave:

```json
"unique_keys": [{
  "fields": ["2.39"], "uniqueness_scope": "trace",
  "error_code": "E_SIAR_DUPLICATE_PROGRESSIVE"
}]
```

- Vale dentro un solo file, in LocalOnly e in Full. L'errore è sulla riga
  successiva alla prima e ne indica il numero.
- Un record senza uno dei valori della chiave non viene confrontato. Se il valore
  è necessario, il campo va dichiarato obbligatorio.
- Un record con lunghezza errata o di un'altra azienda non viene confrontato. Se lo
  schema lega un campo all'azienda dell'invio, LocalOnly senza quel parametro non
  confronta nessun record.
- Non cambia identità, join e storico, che usano ancora `record_key`.
- La memoria cresce con il numero di record solo se la proprietà è dichiarata.
- I formati 1 e 2 la rifiutano. Gli schemi che non la usano restano identici.

Una voce può avere una condizione facoltativa `when`: sono confrontati solo i record che la
soddisfano. Così COT ammette un solo setting definitivo e più proposte per transizione:

```json
"unique_keys": [{
  "fields": ["3.1", "3.2"], "uniqueness_scope": "trace",
  "error_code": "E_COT_DUPLICATE_DEFINITIVE",
  "when": {"eq": {"ref": {"field": "3.4"}, "value": "D"}}
}]
```

- La condizione legge solo campi e valori derivati dello stesso record. Un riferimento a un
  altro tracciato è un errore di schema.
- Un record su cui la condizione non è valutabile non viene confrontato.
- Il messaggio di errore riporta la condizione.
- `record_key` non la ammette, perché identifica ogni record.

## Formato 3 — confronto con un parametro dell’invio, 23 dicembre 2026

L’asserzione `derived_compare` accetta, al posto del valore scritto nello schema, un
parametro intero dichiarato in `parameters`. Serve la capability `parameters.compare.v1`:

```json
{"kind": "derived_compare", "derived_value": "discharge_month",
 "operator": "<=", "value": {"parameter": "reporting_month"}}
```

- Il confronto è fra numeri interi. Una `substring` vale come numero solo se è fatta di
  sole cifre (`03` è 3); altrimenti l’esito è indeterminato.
- La regola passa alla seconda passata anche senza join. LocalOnly non riceve i
  parametri dell’invio e la conta fra le regole non eseguite.
- Un parametro mancante ferma l’esecuzione prima di leggere i file.
- Nelle condizioni (`when`, obbligatorietà, condizioni con nome) l’operando non è
  ammesso: sono valutate anche nella prima passata.
- I formati 1 e 2 lo rifiutano. Gli schemi che non lo usano restano identici.

Il trimestre dell’invio si controlla con il valore derivato `calendar_quarter`, che richiede
anche `derived.calendar_quarter.v1`:

```json
"discharge_quarter": {"kind": "calendar_quarter", "source_ref": {"field": "43"},
                      "date_format": "DDMMYYYY"}
```

Da gennaio a marzo vale 1, da ottobre a dicembre 4. Una data mancante o non valida rende il
confronto indeterminato. L’anno non fa parte del valore: va confrontato a parte.

## Formato 3 — confronto fra invii trimestrali, 23 dicembre 2026

`persistence_policy.cross_run_validation` dichiara il periodo con `month_parameter` oppure,
in alternativa, con `quarter_parameter`, un parametro intero da 1 a 4. Lo schema ne deve
indicare uno solo. Con il trimestre:

- ogni tracciato usa `reject_previously_seen`. `cumulative_identical` è rifiutato, perché
  parte da un gennaio vuoto;
- una chiave presente nell’ultimo invio approvato di un altro trimestre, di qualsiasi anno,
  produce `reuse_error`;
- lo stesso trimestre si può inviare di nuovo, in qualsiasi ordine, e sostituisce il
  precedente;
- il primo invio non richiede una baseline vuota;
- il riepilogo riporta `reporting_quarter` al posto di `reporting_month`.

Gli schemi mensili conservano impronta, periodo salvato in archivio e risultati.

## Formato 3 — namespace binding, ratifica 5 novembre 2026

Estensione CNF-CAD-NAMESPACE-BINDING-01 A estesa, consegna T-CAD-02. Grammatica:
[schema formato 3](schema-authoring/flow-v3.schema.json). Formati1/2 e FROZEN
restano invariati, nessuna migrazione implicita. Capability esplicita
`persistence.namespace_binding.v1`, richiesta insieme a una lista non vuota:

```json
"namespace_bindings": [{
  "trace": "A", "field": "1.1", "parameter": "sending_ulss",
  "comparison": "logical_text_exact",
  "error_code": "E_NAMESPACE_VALUE_MISMATCH",
  "message_template": "Il codice dell’organizzazione non coincide con quello dell’invio."
}]
```

La proprietà appartiene a persistence_policy; il controllo non richiede un DB.
Il parametro deve essere stringa dichiarata nel namespace, il campo compatibile
con testo logico; riferimenti/duplicati/tipi/codici/template/proprietà sconosciuti
sono rifiutati. Il messaggio è letterale, senza interpolazioni. Binding incluso
nel fingerprint/compatibilità; valore della request escluso. I formati1/2
rifiutano la proprietà, anche se vuota, e la capability.

Dopo la validità locale del campo, prima della proiezione, confronto byte-esatto
del testo logico secondo encoding/padding/missing compilati; nessun trim/cast o
confronto con placeholder. Campo invalido: violazione primaria senza cascade;
campo opzionale assente: skipped, nessuna prova positiva. Mismatch: diagnostica
normativa nel sink/summary/JSONL ordinari, con max_errors e cancellazione invariati.
Full richiede il parametro valido in preflight; LocalOnly senza parametro resta
diagnostico Partial, binding skipped. Parametro presente invalido è errore tecnico.
Gli stessi valori verificati servono binding/join/storico/approvazione/audit.

Formato3 consente un target di join assente con on_missing_trace Unknown, se non
richiesto anche come sorgente; è preservata la distinzione target assente/vuoto.
I formati1/2 conservano il contratto di presenza precedente. Snapshot/temporali
non diventano eseguibili per il solo numero di formato o per il binding.
Baseline di sviluppo e gate in [compatibilità](schema-authoring/FORMAT_COMPATIBILITY.md);
implementazione e limiti in [T-CAD-02](verification/T-CAD-02-implementation.md).

Un record con appartenenza non verificata non entra nel ContextStore del
namespace dichiarato né nell'observer storico: errori locali conservati, PK e
proiezione inconcludenti/unprojectable, completezza Partial. Questo impedisce
che un parent fuori namespace soddisfi una join anche in un run già Invalid.
Gli invalidi per altre cause mantengono le evidenze indipendenti quando il
binding di appartenenza è verificato; nessun cambiamento per schemi senza binding.

Il contesto applica anche il contratto strutturale di PersistenceNamespace, con
lo stesso costruttore di dominio usato dallo storico: etichette vuote/solo spazi
o con controlli sono rifiutate senza alterarne il testo. Full richiede tutti i
componenti del namespace dichiarato; LocalOnly verifica quelli presenti. Questa
validazione tecnica non modifica domini clinici o formati di storage.

## Attuazione calendar_year_delta cross-trace — T-CAD-09

Il lowering tipizzato accetta le Refdate esterne già previste dal contratto per
calendar_year_delta nelle regolecross della seconda passata. ReferenceBindings
verifica trace/field/join e consente solo cardinalità scalare o un campo nella
tupla consenso; entrambi i campi devono essereDate. Source/target sono inclusi
nella chiusura delle proiezioni. Substring/age_in_completed_years restano locali.
Nessuna nuova proprietàJSON, formato, capability o APIpubblica. Le forme1/2/3 e
le baselineFROZEN non sono riscritte. Questa nota descrive l'implementazione; il
gate di consegna09 è tracciato separatamente nel report di verifica.

Un obbligo di presenza che usa questo derivato deve essere una regola di passata2
con assertionFieldPresent. Usarlo direttamente nella presence locale o in un
predicato setlocale produce schema error, anche sotto guardie costanti. LocalOnly
conta i controlli crosssaltati e conservaPartial; non valuta join o età simulate.
Unknown da refesterna conserva la joincausale deterministica per le missing policy,
senza convertire date invalide in un parentmancante o in un'etàzero.
Componente esplicitoCAD: schemas/cad/components/2024-06.calendar-age.1.

### Invarianti storiche del progressivo — perimetro T-CAD-04

Il compiler di `CompiledPersistenceProfile` risolve `history_identity_invariants`
con tuple non vuote di `progressive_fields` ed `event_fields`, codice simbolico
`on_reassignment_error` e `reactivate_same_event: true`. Il perimetro qualificabile
corrente richiede una sola invariante per trace, `same_schema_version` e la
capability `persistence.audit.v1`. Gli altri casi restano schema error prima
dell'input. Non si modifica la PK normativa né la sua dichiarazione di unicità.

I riferimenti producono metadati tipizzati di estrazione, non un artefatto di
validazione clinica. `ProjectedHistoricalRecord::project` usa i range, le missing
policy e gli allineamenti compilati per estrarre PK, progressivo ed evento dalla
stessa riga. Conserva i token protetti e l'origine diagnostica in memoria; lo
storage riceve soltanto identità/fingerprint opachi nel protocollo esistente.
I conteggi fisici del file restano distinti dal numero di token degli indici.

Il percorso `ApprovalDraft::validated_with_identity_records` richiede queste
proiezioni indivisibili e l'outcome della validazione. Le proiezioni non attestano
una validazione clinica. La preview qualifica chiave, fonti, versione/hash e
completezza degli indici sulla generazione osservata; una riassegnazione produce
il codice dichiarato dallo schema e l'origine fornita dal produttore. Il CAS
esistente impedisce il commit se la base cambia. Il percorso precedente che
accetta liste di token rifiuta i profili con invarianti.

`HistoricalAuditService::for_identity_invariants` seleziona esplicitamente il
confronto sui progressivi. `HistoricalAuditService::new` continua a rispettare
`cross_run_audit` e `record_key`. Per C/D una modifica ad altri campi della PK
può quindi risultare un aggiornamento del progressivo nel primo confronto,
mentre il confronto sulla PK completa mantiene la propria semantica.

L'integrazione Full con snapshot/temporali è qualificata da T-CAD-12 attraverso
`compile_historical_snapshot` e `HistoricalValidationService::validate_snapshot`.
I compiler ordinario e storico audit-only mantengono i propri rifiuti espliciti.
Il componente resta parziale; il profilo83campi è in
`schemas/operational/CAD/2024-06.runtime-candidate.1`, senza promozione FROZEN.

Il binding viene controllato anche fra righe dello stesso candidato, dopo la
verifica delle evidenze e prima della creazione dello snapshot. Due eventi
diversi per lo stesso progressivo producono il codice dichiarato sulla seconda
riga. Una duplicazione secondaria sullo stesso evento resta strutturalmente
ambigua e viene rifiutata. I token vengono autenticati prima del confronto;
errori di evidenza o protezione non diventano riassegnazioni normative.


## T-CAD-06 — interval_exclusion di sola lettura sui file correnti

La capability esistente temporal.intervals.v1 abilita il piano raw già
formalizzato, senza nuovo nodo DSL o formato. Il profilo eseguibile ordinario
non può contenere snapshot, cross_run_audit o history_identity_invariants:
questi obblighi rimangono rifiutati e non vengono cancellati dal compiler.
Il servizio storico audit-only continua a rifiutare le policy temporali.

Il compiler verifica owner, riferimenti fisici Date, join dello stesso owner
con cardinalità zero_or_many senza riduzione e when esclusivamente locale.
Il piano e il join devono dichiarare la stessa on_missing_trace Unknown;
altre policy non implementate sono rifiutate. Join/history resta unsupported in questo ingresso; per after-date e
inattività vedere i sottoinsiemi successivi07/08. La ricerca vuota su file presente completo
prova l'assenza di intervalli; on_missing_record del join non impone sospensioni
a tutti gli eventi. Un file assente rimane Unknown, distinto dal file vuoto.

Il lowering crea il controllo compilato temporal.interval_exclusion.<indice>,
con indice nella lista temporal_rules e codice errore dichiarato. Un ID regola
omonimo è rifiutato. L'ordine nella seconda passata è trace/linea/regole ordinarie
poi piani temporali nell'ordine dichiarato. Il raccoglitore delle dipendenze
include point/start/end e tutti i campi di when, senza proiettare l'intera riga.

Per ogni record che soddisfa when si verificano tutti gli intervalli correlati:
start < point < end. End Missing apre l'intervallo sulle date selezionate per
questa validazione; non si consulta l'orologio host né si costruisce uno storico.
Date invalide, start successivo a end o start mancante danno Unknown. Un
controesempio certo prevale sulle altre incertezze; per provare l'assenza di
violazioni occorrono tutti gli intervalli interpretabili e coverage completa.
Confini uguali non bloccano; nessun intervallo o motivo viene scelto con first().

Sono riusati sink, observer, summary, budget e cancellazione fra record della
seconda passata. Nessuna nuova API applicativa/CLI/UI, apertura storage o chiave.
Il componente CAD sospensioni è una configurazione parziale dichiarata; lo
storico cumulativo e la conformità CAD completa rimangono al gate T-CAD-12.


## T-CAD-07 — after_date_restriction di sola lettura

La capability già formalizzata temporal.after_date.v1 abilita il piano raw
after_date_restriction sui soli input correnti. Si estende il sottoinsieme06;
snapshot/audit/invarianti restano rifiutati dall’ingresso ordinario; per
inactivity_with_pauses vedere la qualifica interna08 seguente. Nessun nuovo formato, nodo raw, APIapplicativa o storage.

Owner/date/conclusion_date/restricted_field e join sono risolti dal compiler.
Le due date devono essere fisicheDate. when e target_when restano locali ai
rispettivi contesti anche attraverso derivati; il secondo legge la tupla
qualificata del join, non una riga arbitraria. I join scalari richiedono
cardinalità zero_or_one/exactly_one; i join a insieme richiedono consensus
esplicito contenente la data e ogni dipendenza diretta/derivata di target_when.
Anche include_if del consenso deve essere locale. Il piano e il join devono
concordare sulla policyUnknown per file assente. forbidden_values è una lista
non vuota e unica di byte logici UTF8 esatti, senza trim o conversioni implicite.

Il controllo compilato è temporal.after_date_restriction.<indice>, mantenendo
l'ordine dichiarato. Nessuna conclusione può essere selezionata con first().
Conflitto di tupla -> Unknown/AmbiguousJoin e diagnostico del consenso; coverage
Partial -> Unknown prima di fidarsi della tupla. Filetargetassente e assenza di
righe correlate sono Unknown secondo policyjoin. Evidenza correlata completa
ma senza data di conclusione qualificata significa evento aperto, non file
assente. Date non interpretabili rimangono Unknown; non diventano Missing.

Solo i valori sorgente dichiarati forbidden sono soggetti alla restrizione.
Point <= conclusion è ammesso; per Point > conclusion si applica target_when
alla tupla qualificata. Gli operandi target dei derivati sono riassociati al
join verificato dal resolver privato, conservando separazione raw/logical.
L'errore riporta il campo restricted_field e le sue vere coordinate sorgente,
con lo stesso sink/observer/budget/cancellazione della seconda passata.

Il componenteCAD2024-06.conclusions.1 usa consenso su2.6/2.7 con include_if
data presente; sede1vietata dopo ogni conclusione, sedi2/4/5/6aggiunte per
03/04/07/82. Sede3ammessa; il primo piano già copre1, evitando duplicati nel
secondo. Codice normativo E_CAD_ACCESS_AFTER_CONCLUSION già esistente, nessun
nuovo codice decesso inventato. Il componente resta parziale; integrazione
clinica e storico cumulativo restano a CAD12.


## T-CAD-08 — inactivity_with_pauses e periodo esplicito

La capability esistente temporal.inactivity.v1 compila il piano già previsto
nel raw DSL. L’orizzonte session_quarter_end riusa esclusivamente il binding
snapshot.period.year_parameter/quarter_parameter, risolto a indici Integer
distinti: nessun parametro implicito per nome, default o orologio host.

Il compilatore dei profili restituisce metadati, non un flusso eseguibile o
un token di approvazione. Ora qualifica anche questi piani con snapshot,
conservando integralmente gli obblighi. SchemaCompiler.compile e
compile_historical_audit rimangono fail-closed sui profili snapshot combinati.
La qualifica08 usa compile_scoped privato e il vero motore a due passate con
fixture di componente: il produttore storico integrato e il collaudo CAD
completo sono ora qualificati da CAD12 nel percorso snapshot esplicito.
Non rimuovere snapshot per simulare eseguibilità.

Quattro join distinti zero_or_many, owner comune, input corrente e policy
Unknown concorde. Valutazioni con consenso esplicito sulla tupla start/end/code,
include_if const true per non nascondere date iniziali confliggenti; gli altri
insiemi non hanno riduzioni. Correlazione access_fields/provision_fields
non vuota, stessa arità, campi unici e tipi compatibili. Date fisiche, mesi
positivi e limitati, codice conclusione dichiarato. Nessun identificativo CAD
è riconosciuto dal core.

Anno1..9999 e trimestre1..4 obbligatori in Full anche senza record e prima di
I/O/cancellazione; LocalOnly non richiede i parametri temporali. Il contesto
proiettato conserva solo l’orizzonte risolto. Un input assente/parziale o una
data/correlazione indispensabile inutilizzabile produce Unknown. Un insieme
completo vuoto dimostra invece assenza di attività/pausa; B1 vuoto Unknown.
Date invalide nei campi di correlazione non provano assenza di prestazioni.

Ultima data accesso entro l’orizzonte con almeno una prestazione corrispondente
alla tupla dichiarata, altrimenti start B1. Nel componente CAD le tuple usano
evento/data/tipo/figura, mai i progressivi. Conclusione valida entro l’orizzonte
evita una seconda chiusura; data/motivo discordanti o date confliggenti Unknown.
Conclusione futura non chiude retroattivamente la sessione. Nessuna norma
aggiuntiva sulla precocità di una chiusura amministrativa viene inventata.

Aggiunta mesi calendario con clamp al fine mese. Ogni pausa viene convertita
nei giorni interni inclusivi; estremi dichiarati esclusi, fine mancante copre
anche l’orizzonte. Unione dei giorni, non doppio conteggio delle sovrapposizioni;
un punto condiviso fra due intervalli aperti resta escluso da entrambi. Giorni
precedenti/uguali alla base non prorogano l’inattività. Scansione ordinata delle
pause disgiunte equivale alla proroga a punto fisso, senza reset e senza loop
per ogni giorno. Soglia <= fine trimestre e nessuna conclusione: violazione
con il codice dello schema.

Dipendenze esplicite di tutti i campi/insiemi, controllo
temporal.inactivity_with_pauses.<indice> nella seconda passata esistente,
stessi sink/observer/summary/budget/cancellazione tra record. Nessuna scrittura
storica, formato storage/HMAC o nuova API applicativa/CLI/UI. Componente
2024-06.inactivity.1 parziale dichiarato, non nuovo freeze normativo.

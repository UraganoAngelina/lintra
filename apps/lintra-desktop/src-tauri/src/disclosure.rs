//! Capability disclosure of this build (U-CAD-09, gate G-CADUI3; the whole
//! internal release since U-REL-01).
//!
//! Informazioni shows, for every function of the internal release, whether
//! this build offers it and the limits the verification left open. The statements are
//! fixed here, in the backend, so the renderer only displays them: it never
//! decides what is available (DEC-MIG-07, `MIGRATION_SCOPE_PARITY.md`). Each
//! limit is taken from a verification dossier (T-MIG-P9-01 and T-MIG-P9-08
//! for validation, U-OPS-04 for the export destinations, U-OPS-06 and
//! U-OPS-08 for backup and restore, U-CAD-03…08, G-CADUI3.md,
//! U-OPS-03 for the per-account folder, U-NORM-04 and DEC-SIOC-SCOPE-01 for
//! the SIOC monthly run);
//! changing a qualification means changing this table and its gate document
//! together.
//!
//! Invariant: no entry claims a certification, and a function a build does
//! not have is listed as unavailable instead of being left out.

use serde_json::{Value, json};

/// Whether this build lets the operator use the function at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Readiness {
    /// Usable for internal work, within the limits listed with it.
    Available,
    /// Not offered by this build; the limits say where it arrives. No entry
    /// uses it since U-NORM-04, but the wire contract and the client keep it.
    #[allow(dead_code)]
    Unavailable,
}

impl Readiness {
    /// Wire spelling, decoded by `readCapabilities` in `src/ipc.ts`.
    fn wire(self) -> &'static str {
        match self {
            Readiness::Available => "available",
            Readiness::Unavailable => "unavailable",
        }
    }
}

/// One line of the disclosure: a function, as the operator meets it in the
/// app, with its readiness and the open limits in plain words.
struct Capability {
    id: &'static str,
    function: &'static str,
    readiness: Readiness,
    limits: &'static [&'static str],
}

// Limits shared by more than one function.
const CAD83: &str = "Il profilo CAD83 è un candidato di runtime, non un profilo FROZEN. È incorporato con i suoi dataset di riferimento; un bundle esterno con lo stesso flusso e la stessa versione ha la precedenza.";
const SYNTHETIC: &str = "Provato solo con dati sintetici: nessuna certificazione normativa.";
// U-OPS-06 and U-OPS-08: both run in the IPC command (`shortcut:` there).
const BLOCKS_WINDOW: &str = "La finestra resta ferma finché la copia non è verificata: con un archivio molto grande può volerci del tempo.";
const NO_ROTATION: &str =
    "Backup e ripristini non vengono mai ruotati né cancellati dall'app: si gestiscono a mano.";
const WINDOWS_CI_ONLY: &str =
    "Su Windows è provato dalla CI su Windows Server, non a mano su Windows 11.";

const CAPABILITIES: &[Capability] = &[
    Capability {
        id: "validation_local_only",
        function: "Validazione di un singolo tracciato (LocalOnly)",
        readiness: Readiness::Available,
        limits: &[
            "Esegue solo i controlli del singolo tracciato: non dichiara la conformità dell'intero invio né i controlli fra tracciati.",
            SYNTHETIC,
            "Una sola validazione alla volta: la successiva parte quando la precedente è finita e letta.",
        ],
    },
    Capability {
        id: "validation_full",
        function: "Validazione di un invio con più tracciati (Full)",
        readiness: Readiness::Available,
        limits: &[
            "Ogni tracciato si sceglie a mano: l'app non lo deduce dal nome del file.",
            SYNTHETIC,
            // T-MIG-P7-09 (VM, 14/14) and T-MIG-P9-08 (not retried on the signed SHA).
            "Su Windows 11 è stata provata in una macchina virtuale con una versione precedente; questa versione solo dalla CI su Windows Server.",
        ],
    },
    Capability {
        id: "report_export",
        function: "Esportazione dei report in JSONL, CSV o XLSX",
        readiness: Readiness::Available,
        limits: &[
            "Una cartella di rete o non riconosciuta chiede il consenso esplicito; sovrascrivere un file chiede una conferma a parte.",
            "Ogni file esportato è pubblicato da solo: più file della stessa esportazione non sono scritti in un'unica operazione.",
            "Le cartelle di rete sono state provate solo nella CI Windows (condivisione SMB e unità mappata), non su una rete aziendale.",
        ],
    },
    Capability {
        id: "history_archive",
        function: "Archivio, chiave e linea dello storico",
        readiness: Readiness::Available,
        limits: &[
            "Un archivio nuovo si crea solo nella cartella dati dell'account; uno esistente, anche creato dall'app, si apre scegliendo la sua cartella nel dialogo di sistema.",
            "La chiave resta nella cartella scelta dall'operatore: l'app non ne fa copie.",
        ],
    },
    Capability {
        id: "history_origins",
        function: "Origini degli eventi e consenso alle omissioni",
        readiness: Readiness::Available,
        limits: &["Un'origine attestata e non ancora approvata si perde alla chiusura dell'app."],
    },
    Capability {
        id: "history_run",
        function: "Anteprima, revisione e approvazione di una revisione",
        readiness: Readiness::Available,
        limits: &[
            CAD83,
            SYNTHETIC,
            "Le destinazioni di rete per i report sono state provate solo su cartelle locali.",
        ],
    },
    Capability {
        id: "history_read",
        function: "Consultazione dello storico, diff e ricerca di un record",
        readiness: Readiness::Available,
        limits: &[
            SYNTHETIC,
            "Con storici molto grandi l'esportazione del diff può bloccare la finestra per qualche tempo: non ci sono prove di carico.",
            "Su Windows il dialogo in cui si scrive la chiave del record non è ancora stato provato a mano.",
        ],
    },
    Capability {
        id: "sioc_cross_run",
        function: "Run mensile SIOC e controllo delle chiavi primarie fra invii diversi",
        readiness: Readiness::Available,
        limits: &[
            "Solo i tracciati 1, 2 e 3: 4.1 e 4.2 li invia Azienda Zero e restano fuori dal flusso dell'operatore.",
            SYNTHETIC,
            "Il confronto vede solo gli invii approvati nell'archivio scelto.",
            "Nessuna prova di carico con volumi SIOC reali.",
            "Distribuibile ai colleghi solo dopo il gate di rilascio G-REL.",
        ],
    },
    Capability {
        id: "archive_backup",
        function: "Backup verificato di un archivio storico",
        readiness: Readiness::Available,
        limits: &[
            "Il backup va nella cartella backups dei dati dell'account e viene riaperto e confrontato prima di dirlo riuscito.",
            BLOCKS_WINDOW,
            NO_ROTATION,
            WINDOWS_CI_ONLY,
        ],
    },
    Capability {
        id: "archive_restore",
        function: "Ripristino di un backup in un archivio nuovo",
        readiness: Readiness::Available,
        limits: &[
            "Il ripristino non tocca né il backup né l'archivio attivo: crea un archivio nuovo, e l'operatore sceglie quale usare.",
            "Non controlla che il backup sia recente: la data è nel nome della cartella e i conteggi si vedono a fine ripristino.",
            "Un backup con un journal da recuperare non si ripristina: aprirne prima una copia con l'app e rifare il backup.",
            BLOCKS_WINDOW,
            NO_ROTATION,
            WINDOWS_CI_ONLY,
        ],
    },
];

/// The `capabilities` member of `app_info`: every entry carries its own
/// `schemaVersion`, like the other nested DTOs of IPC v1.
pub(crate) fn payload() -> Value {
    Value::Array(
        CAPABILITIES
            .iter()
            .map(|entry| {
                json!({
                    "schemaVersion": 1,
                    "id": entry.id,
                    "function": entry.function,
                    "readiness": entry.readiness.wire(),
                    "limits": entry.limits,
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    // Bounds of the decoder in `src/ipc.ts` (`readCapabilities`): a
    // disclosure that does not fit fails here, it is never cut on the wire.
    const MAX_CAPABILITIES: usize = 16;
    const MAX_LIMITS: usize = 8;
    const MAX_FUNCTION_CHARS: usize = 120;
    const MAX_LIMIT_CHARS: usize = 300;

    #[test]
    fn the_disclosure_fits_the_decoder_bounds_and_keeps_every_function_once() {
        assert!(!CAPABILITIES.is_empty() && CAPABILITIES.len() <= MAX_CAPABILITIES);
        let mut ids = BTreeSet::new();
        for entry in CAPABILITIES {
            assert!(ids.insert(entry.id), "duplicate id {}", entry.id);
            assert!(
                !entry.id.is_empty()
                    && entry.id.len() <= 64
                    && entry
                        .id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b == b'_'),
                "id {}",
                entry.id
            );
            let chars = entry.function.chars().count();
            assert!(
                chars > 0 && chars <= MAX_FUNCTION_CHARS,
                "{}",
                entry.function
            );
            assert!(!entry.limits.is_empty() && entry.limits.len() <= MAX_LIMITS);
            for limit in entry.limits {
                let chars = limit.chars().count();
                assert!(chars > 0 && chars <= MAX_LIMIT_CHARS, "{limit}");
            }
        }
    }

    #[test]
    fn nothing_is_certified_and_sioc_declares_its_scope() {
        let text = serde_json::to_string(&payload()).unwrap_or_default();
        assert!(!text.to_lowercase().contains("certificat"), "{text}");
        assert!(text.contains("nessuna certificazione normativa"));
        // SIOC is offered since U-NORM-04, within DEC-SIOC-SCOPE-01: traces
        // 1-3 only, and not distributable before G-REL.
        let sioc = CAPABILITIES
            .iter()
            .find(|entry| entry.id == "sioc_cross_run");
        assert_eq!(
            sioc.map(|entry| entry.readiness),
            Some(Readiness::Available)
        );
        let sioc_limits = sioc.map(|entry| entry.limits.join(" ")).unwrap_or_default();
        assert!(sioc_limits.contains("4.1 e 4.2") && sioc_limits.contains("G-REL"));
        // Every historical function the GUI offers carries the CAD83 status
        // or the synthetic-data limit, where it applies.
        for id in [
            "validation_local_only",
            "validation_full",
            "history_run",
            "history_read",
            "sioc_cross_run",
        ] {
            let entry = CAPABILITIES.iter().find(|entry| entry.id == id);
            assert!(
                entry.is_some_and(|entry| entry.limits.contains(&SYNTHETIC)),
                "{id}"
            );
        }
    }

    /// T-UR-130: what Informazioni says of the CAD83 source is what the
    /// catalog does, without an external bundle and with one that prevails.
    #[test]
    fn the_cad83_source_is_the_one_the_catalog_uses() {
        let (key, version) = ("CAD", "2024-06.runtime-candidate.1");
        let origin = |bundle: &lintra::AnalysisBundle| {
            let index = bundle
                .entries()
                .iter()
                .position(|e| e.key.flow_id.0 == key && e.key.version.0 == version)
                .unwrap();
            bundle.source_at(index).unwrap().audit().source().to_owned()
        };
        let alone = lintra::AnalysisBundle::merge(None, None).unwrap();
        assert_eq!(origin(&alone), "embedded");
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../bundles/embedded");
        let (schemas, references) = (root.join("schemas"), root.join("reference-data"));
        let both = lintra::AnalysisBundle::merge(Some((&schemas, &references)), None).unwrap();
        assert_eq!(origin(&both), "external");
        let run = CAPABILITIES.iter().find(|entry| entry.id == "history_run");
        assert!(run.is_some_and(|entry| entry.limits.contains(&CAD83)));
        assert!(CAD83.contains("incorporato") && CAD83.contains("bundle esterno"));
        assert!(CAD83.contains("ha la precedenza") && !CAD83.contains("solo da"));
    }

    /// U-REL-01: the internal release discloses every function it offers,
    /// each one available, and the Windows 11 hand tests it lacks.
    #[test]
    fn the_internal_release_discloses_every_function_it_offers() {
        let ids: Vec<_> = CAPABILITIES.iter().map(|entry| entry.id).collect();
        assert_eq!(
            ids,
            [
                "validation_local_only",
                "validation_full",
                "report_export",
                "history_archive",
                "history_origins",
                "history_run",
                "history_read",
                "sioc_cross_run",
                "archive_backup",
                "archive_restore",
            ]
        );
        assert!(
            CAPABILITIES
                .iter()
                .all(|entry| entry.readiness == Readiness::Available)
        );
        for id in ["archive_backup", "archive_restore"] {
            let entry = CAPABILITIES.iter().find(|entry| entry.id == id);
            assert!(
                entry.is_some_and(|entry| entry.limits.contains(&WINDOWS_CI_ONLY)),
                "{id}"
            );
        }
    }

    #[test]
    fn the_wire_form_is_the_one_the_client_decodes() {
        let value = payload();
        let first = &value[0];
        assert_eq!(first["schemaVersion"], 1);
        assert_eq!(first["readiness"], "available");
        assert_eq!(Readiness::Unavailable.wire(), "unavailable");
        let keys: Vec<_> = first
            .as_object()
            .map(|object| object.keys().cloned().collect())
            .unwrap_or_default();
        assert_eq!(
            keys,
            ["function", "id", "limits", "readiness", "schemaVersion"]
        );
    }
}

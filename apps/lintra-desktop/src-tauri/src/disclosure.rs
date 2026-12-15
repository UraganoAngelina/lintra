//! Capability disclosure of this build (U-CAD-09, gate G-CADUI3).
//!
//! Informazioni shows, for every historical function, whether this build
//! offers it and the limits the verification left open. The statements are
//! fixed here, in the backend, so the renderer only displays them: it never
//! decides what is available (DEC-MIG-07, `MIGRATION_SCOPE_PARITY.md`). Each
//! limit is taken from a verification dossier (U-CAD-03…08, G-CADUI3.md,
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
const CAD83: &str = "Il profilo CAD83 è un candidato di runtime, non un profilo FROZEN, e arriva solo da un bundle esterno con i suoi dataset di riferimento.";
const SYNTHETIC: &str = "Provato solo con dati sintetici: nessuna certificazione normativa.";

const CAPABILITIES: &[Capability] = &[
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
        for id in ["history_run", "history_read", "sioc_cross_run"] {
            let entry = CAPABILITIES.iter().find(|entry| entry.id == id);
            assert!(
                entry.is_some_and(|entry| entry.limits.contains(&SYNTHETIC)),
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

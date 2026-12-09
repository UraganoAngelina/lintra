//! Historical CAD candidate handle and its IPC DTOs (U-CAD-02, G-CADUI1;
//! approval U-CAD-06; contract `docs/migration/ipc-v1/HISTORY.md`).
//!
//! The preview and the `HistoricalReview` it produced stay on the worker that
//! owns repository and preview (U-CAD-01 D-3). This slot keeps only what the
//! renderer may see: an opaque reference, the review fields shown to the user
//! and the one-time decision channel. The renderer answers with the reference
//! and the confirmation it displayed, never with a review: it cannot forge,
//! edit or substitute the candidate. The worker approves the review it kept,
//! so `approve_reviewed` never sees a value that came from JavaScript.
//!
//! Invariants:
//! - at most one candidate per instance; its reference carries the instance
//!   nonce and a fresh 128-bit candidate nonce, so a reference of another
//!   instance, an older candidate or an invented one is `IPC_STALE_CONTEXT`;
//! - a decision is accepted once, only while the candidate awaits one, only
//!   with the exact confirmation of that candidate; a replay of an approved
//!   submission (`already_committed`) accepts no decision (U-CAD-01 D-3);
//! - abandon goes through `history_candidate_decide`; approval goes through
//!   `history_candidate_approve`, whose native dialogs and destination plan
//!   (`history/approval.rs`) come before the decision is sent;
//! - no record value, path, key, fingerprint bytes outside the confirmation,
//!   or report crosses the IPC.
use crate::{
    configuration::fields,
    ipc::{self, ErrorCode},
};
use lintra::{HistoricalReview, SessionState, SnapshotRevision};
use serde_json::{Map, Value, json};
use std::sync::{Arc, Weak, mpsc};

pub(crate) mod approval;
pub(crate) mod origins;
pub(crate) mod preflight;
pub(crate) mod read;
pub(crate) mod run;

/// Longest confirmation accepted on the wire. The core form is
/// `APPROVE <u64> <fingerprint hex>`; this bound only rejects oversized text
/// before the comparison, which is the actual check.
const MAX_CONFIRMATION: usize = 256;

fn hex32(value: &Value) -> Result<String, ErrorCode> {
    value
        .as_str()
        .filter(|s| {
            s.len() == 32
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .map(str::to_owned)
        .ok_or(ErrorCode::InvalidMessage)
}

/// Opaque reference of the live candidate: instance nonce plus candidate
/// nonce, both 32 lowercase hex. Valid syntax grants nothing: it must equal
/// the reference the backend minted for the current candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CandidateRef {
    instance: String,
    candidate: String,
}
impl CandidateRef {
    pub(crate) fn decode(value: &Value) -> Result<Self, ErrorCode> {
        let dto = value.as_object().ok_or(ErrorCode::InvalidMessage)?;
        ipc::version(dto)?;
        fields(dto, &["instance_id", "candidate_id"])?;
        Ok(Self {
            instance: hex32(&dto["instance_id"])?,
            candidate: hex32(&dto["candidate_id"])?,
        })
    }
    pub(crate) fn dto(&self) -> Value {
        json!({"schemaVersion":1,"instance_id":self.instance,"candidate_id":self.candidate})
    }
}

pub(crate) enum HistoryRequest {
    /// `candidate: null` resynchronizes after a reload or a lost reply.
    State { candidate: Option<CandidateRef> },
    Decide {
        candidate: CandidateRef,
        confirmation: String,
        decision: Decision,
    },
    /// U-CAD-06: native confirmation and destination, then `Approve`.
    Approve {
        candidate: CandidateRef,
        confirmation: String,
        format: lintra::ExportFormat,
    },
}

/// Printable ASCII confirmation within the bound, as the core writes it.
fn confirmation(dto: &Map<String, Value>) -> Result<String, ErrorCode> {
    dto["confirmation"]
        .as_str()
        .filter(|text| {
            !text.is_empty()
                && text.len() <= MAX_CONFIRMATION
                && text.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
        })
        .map(str::to_owned)
        .ok_or(ErrorCode::InvalidMessage)
}
impl HistoryRequest {
    /// Exact purpose-specific DTOs, decoded before any slot access.
    pub(crate) fn decode(operation: &str, dto: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::version(dto)?;
        match operation {
            "history_candidate_state" => {
                fields(dto, &["candidate"])?;
                Ok(Self::State {
                    candidate: if dto["candidate"].is_null() {
                        None
                    } else {
                        Some(CandidateRef::decode(&dto["candidate"])?)
                    },
                })
            }
            "history_candidate_decide" => {
                fields(dto, &["candidate", "confirmation", "decision"])?;
                // U-CAD-06: approval has its own operation, with its dialogs.
                if dto["decision"].as_str() != Some("abandon") {
                    return Err(ErrorCode::InvalidMessage);
                }
                Ok(Self::Decide {
                    candidate: CandidateRef::decode(&dto["candidate"])?,
                    confirmation: confirmation(dto)?,
                    decision: Decision::Abandon,
                })
            }
            "history_candidate_approve" => {
                fields(dto, &["candidate", "confirmation", "format"])?;
                let format = match dto["format"].as_str() {
                    Some("jsonl") => lintra::ExportFormat::Jsonl,
                    Some("csv") => lintra::ExportFormat::Csv,
                    Some("xlsx") => lintra::ExportFormat::Xlsx,
                    _ => return Err(ErrorCode::InvalidMessage),
                };
                Ok(Self::Approve {
                    candidate: CandidateRef::decode(&dto["candidate"])?,
                    confirmation: confirmation(dto)?,
                    format,
                })
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
}

/// What the worker receives. It carries no review: the worker approves the
/// `HistoricalReview` it kept (`approve_reviewed`, U-CAD-06) or cancels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Approve,
    Abandon,
}

/// Review fields the renderer shows, copied from the worker's own review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReviewSummary {
    base_generation: Option<SnapshotRevision>,
    candidate_revision: SnapshotRevision,
    confirmation: String,
}
impl ReviewSummary {
    /// Copied from the review the run worker keeps (`history/run.rs`).
    pub(crate) fn of(review: &HistoricalReview) -> Self {
        Self {
            base_generation: review.base_generation(),
            candidate_revision: review.candidate_revision(),
            confirmation: review.confirmation(),
        }
    }
    /// Candidate revision and base as decimal text, for the native
    /// confirmation of an approval.
    pub(crate) fn revisions(&self) -> (String, Option<String>) {
        (
            self.candidate_revision.value().to_string(),
            self.base_generation.map(|r| r.value().to_string()),
        )
    }
    fn dto(&self) -> Value {
        // Revisions are u64: canonical decimal text, never a JS number.
        json!({"schemaVersion":1,
            "base_generation":self.base_generation.map(|r| r.value().to_string()),
            "candidate_revision":self.candidate_revision.value().to_string(),
            "confirmation":self.confirmation})
    }
}

/// Worker side of a candidate awaiting a decision. The worker keeps it for
/// as long as it holds the preview; dropping it (cancel, close, a failed
/// worker) withdraws that candidate, and only that one, from the slot.
pub(crate) struct DecisionReceiver {
    // Declared first so it drops first: the slot sees the worker gone
    // before a send could hit the closed channel. Held only for its drop,
    // hence the leading underscore (never read).
    _owner: Arc<()>,
    pub(crate) receiver: mpsc::Receiver<Decision>,
}

enum Phase {
    /// The sender of the decision and the liveness of the worker that owns
    /// the preview.
    AwaitingDecision(mpsc::Sender<Decision>, Weak<()>),
    AlreadyCommitted,
    Requested(Decision),
}
impl Phase {
    fn wire(&self) -> &'static str {
        match self {
            Self::AwaitingDecision(..) => "awaiting_decision",
            Self::AlreadyCommitted => "already_committed",
            Self::Requested(Decision::Approve) => "approve_requested",
            Self::Requested(Decision::Abandon) => "abandon_requested",
        }
    }
}

struct Candidate {
    reference: CandidateRef,
    review: ReviewSummary,
    phase: Phase,
}

/// The candidate slot of one application instance.
#[derive(Default)]
pub(crate) struct Candidates {
    current: Option<Candidate>,
}
impl Candidates {
    /// Worker side: publish the preview the worker holds, with the state the
    /// core reported (`HistoricalValidationPreview::state`). `Validated`
    /// awaits a decision and returns its receiver; `ApprovedImmutable` is a
    /// replay that accepts none. Any other state has nothing to review.
    /// A candidate still awaiting a live worker is never replaced (`Busy`);
    /// one whose worker is gone is withdrawn first.
    pub(crate) fn publish(
        &mut self,
        instance: &str,
        review: ReviewSummary,
        state: Option<SessionState>,
    ) -> Result<(CandidateRef, Option<DecisionReceiver>), ErrorCode> {
        self.withdraw_orphan();
        if matches!(
            self.current,
            Some(Candidate {
                phase: Phase::AwaitingDecision(..),
                ..
            })
        ) {
            return Err(ErrorCode::Busy);
        }
        let (phase, decisions) = match state {
            Some(SessionState::Validated) => {
                let (sender, receiver) = mpsc::channel();
                let owner = Arc::new(());
                let phase = Phase::AwaitingDecision(sender, Arc::downgrade(&owner));
                (
                    phase,
                    Some(DecisionReceiver {
                        _owner: owner,
                        receiver,
                    }),
                )
            }
            Some(SessionState::ApprovedImmutable) => (Phase::AlreadyCommitted, None),
            _ => return Err(ErrorCode::InvalidState),
        };
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
        let reference = CandidateRef {
            instance: instance.to_owned(),
            candidate: nonce.iter().map(|byte| format!("{byte:02x}")).collect(),
        };
        self.current = Some(Candidate {
            reference: reference.clone(),
            review,
            phase,
        });
        Ok((reference, decisions))
    }

    /// Drops a candidate still awaiting a decision whose worker no longer
    /// holds its `DecisionReceiver`: nobody could act on that decision, and
    /// keeping it would block every later candidate with `Busy`. The check
    /// reads the candidate's own `Weak`, so a late drop of an older worker
    /// never touches a newer candidate.
    fn withdraw_orphan(&mut self) {
        if let Some(Candidate {
            phase: Phase::AwaitingDecision(_, owner),
            ..
        }) = &self.current
            && owner.strong_count() == 0
        {
            self.current = None;
        }
    }

    /// The review of `candidate` if it awaits a decision of a live worker
    /// and `confirmation` is exactly its own; checked before any dialog.
    pub(crate) fn awaiting(
        &mut self,
        candidate: &CandidateRef,
        confirmation: &str,
    ) -> Result<ReviewSummary, ErrorCode> {
        self.withdraw_orphan();
        let current = self
            .current
            .as_ref()
            .filter(|c| &c.reference == candidate)
            .ok_or(ErrorCode::StaleContext)?;
        match current.phase {
            Phase::AwaitingDecision(..) => {}
            Phase::AlreadyCommitted => return Err(ErrorCode::InvalidState),
            Phase::Requested(_) => return Err(ErrorCode::StaleContext),
        }
        if confirmation != current.review.confirmation {
            return Err(ErrorCode::StaleContext);
        }
        Ok(current.review.clone())
    }

    pub(crate) fn snapshot(&self) -> Value {
        match &self.current {
            None => json!({"schemaVersion":1,"candidate":null,"state":null,"review":null}),
            Some(c) => json!({"schemaVersion":1,"candidate":c.reference.dto(),
                "state":c.phase.wire(),"review":c.review.dto()}),
        }
    }

    pub(crate) fn dispatch(
        &mut self,
        request: HistoryRequest,
        request_id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.withdraw_orphan();
        let named = match &request {
            HistoryRequest::State { candidate } => candidate.as_ref(),
            HistoryRequest::Decide { candidate, .. }
            | HistoryRequest::Approve { candidate, .. } => Some(candidate),
        };
        if named.is_some_and(|r| self.current.as_ref().is_none_or(|c| &c.reference != r)) {
            return Err(ErrorCode::StaleContext);
        }
        let (confirmation, decision) = match request {
            HistoryRequest::State { .. } => (None, None),
            HistoryRequest::Decide {
                confirmation,
                decision,
                ..
            } => (Some(confirmation), Some(decision)),
            // Its plan is in the worker's hands already (`Configuration::history`).
            HistoryRequest::Approve { confirmation, .. } => {
                (Some(confirmation), Some(Decision::Approve))
            }
        };
        if let (Some(confirmation), Some(decision)) = (confirmation, decision) {
            let candidate = self.current.as_mut().ok_or(ErrorCode::StaleContext)?;
            let sender = match &candidate.phase {
                Phase::AwaitingDecision(sender, _) => sender,
                // A replay keeps its receipt: no approval and nothing to abandon.
                Phase::AlreadyCommitted => return Err(ErrorCode::InvalidState),
                // One-time decision, as the soft-budget handle.
                Phase::Requested(_) => return Err(ErrorCode::StaleContext),
            };
            // The decision must name the candidate the user was shown.
            if confirmation != candidate.review.confirmation {
                return Err(ErrorCode::StaleContext);
            }
            // A worker that is gone (cancel, close) holds no preview any more:
            // withdraw its candidate, as `withdraw_orphan` would.
            if sender.send(decision).is_err() {
                self.current = None;
                return Err(ErrorCode::StaleContext);
            }
            candidate.phase = Phase::Requested(decision);
        }
        ipc::response(request_id, self.snapshot())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTANCE: &str = "0123456789abcdef0123456789abcdef";
    const CONFIRMATION: &str =
        "APPROVE 4 00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    fn review() -> ReviewSummary {
        ReviewSummary {
            base_generation: Some(SnapshotRevision::new(3)),
            candidate_revision: SnapshotRevision::new(4),
            confirmation: CONFIRMATION.into(),
        }
    }
    fn reply(bytes: Vec<u8>) -> Value {
        serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone()
    }
    fn state(slot: &mut Candidates, candidate: Option<&CandidateRef>) -> Result<Value, ErrorCode> {
        slot.dispatch(
            HistoryRequest::State {
                candidate: candidate.cloned(),
            },
            "s",
        )
        .map(reply)
    }
    fn decide(
        slot: &mut Candidates,
        candidate: &CandidateRef,
        confirmation: &str,
        decision: Decision,
    ) -> Result<Value, ErrorCode> {
        slot.dispatch(
            HistoryRequest::Decide {
                candidate: candidate.clone(),
                confirmation: confirmation.into(),
                decision,
            },
            "d",
        )
        .map(reply)
    }
    fn forged(reference: &CandidateRef) -> CandidateRef {
        let mut other = reference.clone();
        other.candidate = "f".repeat(32);
        other
    }

    #[test]
    fn decode_accepts_only_exact_versioned_dtos() {
        let candidate =
            json!({"schemaVersion":1,"instance_id":INSTANCE,"candidate_id":"a".repeat(32)});
        let decide = |dto: Value| {
            HistoryRequest::decode("history_candidate_decide", dto.as_object().unwrap())
        };
        let state = |dto: Value| {
            HistoryRequest::decode("history_candidate_state", dto.as_object().unwrap())
        };
        assert!(state(json!({"schemaVersion":1,"candidate":null})).is_ok());
        assert!(state(json!({"schemaVersion":1,"candidate":candidate})).is_ok());
        // U-CAD-06: approval only through its own operation, with a format.
        assert_eq!(
            decide(json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"decision":"approve"}))
                .err(),
            Some(ErrorCode::InvalidMessage)
        );
        assert!(
            decide(json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"decision":"abandon"}))
                .is_ok()
        );
        let approve = |dto: Value| {
            HistoryRequest::decode("history_candidate_approve", dto.as_object().unwrap())
        };
        for format in ["jsonl", "csv", "xlsx"] {
            assert!(
                approve(json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"format":format}))
                    .is_ok()
            );
        }
        for bad in [
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"format":"pdf"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"format":null}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"","format":"jsonl"}),
            // No path, destination or consent flag from the renderer.
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"format":"jsonl","path":"/tmp/r.jsonl"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"format":"jsonl","shared_confirmed":true}),
        ] {
            assert_eq!(approve(bad).err(), Some(ErrorCode::InvalidMessage));
        }
        let mut nested = candidate.clone();
        nested["schemaVersion"] = json!(2);
        assert_eq!(
            state(json!({"schemaVersion":1,"candidate":nested})).err(),
            Some(ErrorCode::UnsupportedVersion)
        );
        assert_eq!(
            state(json!({"schemaVersion":2,"candidate":null})).err(),
            Some(ErrorCode::UnsupportedVersion)
        );
        let mut extra = candidate.clone();
        extra["review"] = json!({});
        for bad in [
            json!({"schemaVersion":1}),
            json!({"schemaVersion":1,"candidate":null,"review":{}}),
            json!({"schemaVersion":1,"candidate":extra}),
            json!({"schemaVersion":1,"candidate":{"schemaVersion":1,"instance_id":INSTANCE,"candidate_id":"A".repeat(32)}}),
            json!({"schemaVersion":1,"candidate":{"schemaVersion":1,"instance_id":INSTANCE,"candidate_id":"a".repeat(31)}}),
            json!({"schemaVersion":1,"candidate":{"schemaVersion":1,"instance_id":INSTANCE,"run_id":"1"}}),
            json!({"schemaVersion":1,"candidate":"a".repeat(32)}),
        ] {
            assert_eq!(state(bad).err(), Some(ErrorCode::InvalidMessage));
        }
        for bad in [
            // The renderer cannot send a review, a revision or an approval token.
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"decision":"approve","review":{"candidate_revision":"4"}}),
            json!({"schemaVersion":1,"candidate":candidate,"decision":"approve"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"decision":"proceed"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":CONFIRMATION,"decision":true}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"","decision":"approve"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"x".repeat(MAX_CONFIRMATION + 1),"decision":"approve"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"APPROVE\n4","decision":"approve"}),
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"APPROVÉ 4","decision":"approve"}),
            json!({"schemaVersion":1,"candidate":null,"confirmation":CONFIRMATION,"decision":"approve"}),
        ] {
            assert_eq!(decide(bad).err(), Some(ErrorCode::InvalidMessage));
        }
        assert!(matches!(
            HistoryRequest::decode("history_approve", &Map::new()),
            Err(ErrorCode::InvalidMessage)
        ));
        let versioned = json!({"schemaVersion":1}).as_object().unwrap().clone();
        assert!(matches!(
            HistoryRequest::decode("history_approve", &versioned),
            Err(ErrorCode::UnknownOperation)
        ));
    }

    #[test]
    fn empty_slot_resynchronizes_and_rejects_every_reference() {
        let mut slot = Candidates::default();
        assert_eq!(
            state(&mut slot, None).unwrap(),
            json!({"schemaVersion":1,"candidate":null,"state":null,"review":null})
        );
        let invented = CandidateRef {
            instance: INSTANCE.into(),
            candidate: "a".repeat(32),
        };
        assert_eq!(
            state(&mut slot, Some(&invented)),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(
            decide(&mut slot, &invented, CONFIRMATION, Decision::Approve),
            Err(ErrorCode::StaleContext)
        );
    }

    #[test]
    fn decision_reaches_the_worker_once_and_only_for_the_shown_candidate() {
        let mut slot = Candidates::default();
        let (reference, decisions) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        let decisions = decisions.unwrap();
        let shown = state(&mut slot, None).unwrap();
        assert_eq!(shown, state(&mut slot, Some(&reference)).unwrap());
        assert_eq!(
            shown,
            json!({"schemaVersion":1,"candidate":reference.dto(),"state":"awaiting_decision",
                "review":{"schemaVersion":1,"base_generation":"3","candidate_revision":"4","confirmation":CONFIRMATION}})
        );
        // Forged reference, other instance, other candidate's confirmation:
        // nothing reaches the worker and the candidate still awaits.
        let mut foreign = reference.clone();
        foreign.instance = "f".repeat(32);
        for wrong in [forged(&reference), foreign] {
            assert_eq!(
                decide(&mut slot, &wrong, CONFIRMATION, Decision::Approve),
                Err(ErrorCode::StaleContext)
            );
            assert_eq!(state(&mut slot, Some(&wrong)), Err(ErrorCode::StaleContext));
        }
        for wrong in [
            "APPROVE 5 00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
            "APPROVE 4 ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "approve 4 00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
        ] {
            assert_eq!(
                decide(&mut slot, &reference, wrong, Decision::Approve),
                Err(ErrorCode::StaleContext)
            );
        }
        assert!(decisions.receiver.try_recv().is_err());
        assert_eq!(
            state(&mut slot, None).unwrap()["state"],
            "awaiting_decision"
        );

        let decided = decide(&mut slot, &reference, CONFIRMATION, Decision::Approve).unwrap();
        assert_eq!(decided["state"], "approve_requested");
        assert_eq!(decided["candidate"], reference.dto());
        assert_eq!(decisions.receiver.try_recv(), Ok(Decision::Approve));
        // One-time: a repeated or opposite decision is stale and never sent.
        for decision in [Decision::Approve, Decision::Abandon] {
            assert_eq!(
                decide(&mut slot, &reference, CONFIRMATION, decision),
                Err(ErrorCode::StaleContext)
            );
        }
        assert!(decisions.receiver.try_recv().is_err());
        assert_eq!(
            state(&mut slot, None).unwrap()["state"],
            "approve_requested"
        );
    }

    #[test]
    fn abandon_is_a_decision_of_the_same_candidate() {
        let mut slot = Candidates::default();
        let (reference, decisions) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        assert_eq!(
            decide(&mut slot, &reference, CONFIRMATION, Decision::Abandon).unwrap()["state"],
            "abandon_requested"
        );
        assert_eq!(
            decisions.unwrap().receiver.try_recv(),
            Ok(Decision::Abandon)
        );
    }

    #[test]
    fn replay_shows_the_existing_revision_and_accepts_no_decision() {
        let mut slot = Candidates::default();
        let (reference, decisions) = slot
            .publish(INSTANCE, review(), Some(SessionState::ApprovedImmutable))
            .unwrap();
        assert!(decisions.is_none());
        let shown = state(&mut slot, Some(&reference)).unwrap();
        assert_eq!(shown["state"], "already_committed");
        assert_eq!(shown["review"]["candidate_revision"], "4");
        for decision in [Decision::Approve, Decision::Abandon] {
            assert_eq!(
                decide(&mut slot, &reference, CONFIRMATION, decision),
                Err(ErrorCode::InvalidState)
            );
        }
        assert_eq!(
            state(&mut slot, None).unwrap()["state"],
            "already_committed"
        );
    }

    #[test]
    fn publication_rules_keep_one_candidate_and_fresh_references() {
        let mut slot = Candidates::default();
        for state in [None, Some(SessionState::Draft)] {
            assert_eq!(
                slot.publish(INSTANCE, review(), state).err(),
                Some(ErrorCode::InvalidState)
            );
        }
        let (first, _keep) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        // The worker of the first candidate still waits: no replacement.
        assert_eq!(
            slot.publish(INSTANCE, review(), Some(SessionState::Validated))
                .err(),
            Some(ErrorCode::Busy)
        );
        decide(&mut slot, &first, CONFIRMATION, Decision::Abandon).unwrap();
        let (second, _) = slot
            .publish(INSTANCE, review(), Some(SessionState::ApprovedImmutable))
            .unwrap();
        assert_ne!(first, second);
        assert_eq!(second.instance, INSTANCE);
        assert!(hex32(&json!(second.candidate)).is_ok());
        assert_eq!(state(&mut slot, Some(&first)), Err(ErrorCode::StaleContext));
    }

    #[test]
    fn a_worker_that_is_gone_makes_the_candidate_stale() {
        let mut slot = Candidates::default();
        let (reference, decisions) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        // Cancel or close: the worker drops its handle with the preview.
        drop(decisions);
        assert_eq!(
            decide(&mut slot, &reference, CONFIRMATION, Decision::Approve),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(
            state(&mut slot, Some(&reference)),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(state(&mut slot, None).unwrap()["candidate"], Value::Null);
        // The slot is free again for the next candidate, with a new reference.
        let (next, next_decisions) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        assert_ne!(next, reference);
        assert_eq!(
            state(&mut slot, None).unwrap()["state"],
            "awaiting_decision"
        );
        // A live worker still cannot be replaced.
        assert_eq!(
            slot.publish(INSTANCE, review(), Some(SessionState::Validated))
                .err(),
            Some(ErrorCode::Busy)
        );
        decide(&mut slot, &next, CONFIRMATION, Decision::Approve).unwrap();
        assert_eq!(
            next_decisions.unwrap().receiver.try_recv(),
            Ok(Decision::Approve)
        );
    }

    #[test]
    fn a_closed_channel_with_a_live_owner_is_withdrawn_on_send() {
        let mut slot = Candidates::default();
        let (reference, decisions) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        // Drop order window: the channel is closed while the owner lives.
        let DecisionReceiver {
            _owner: owner,
            receiver,
        } = decisions.unwrap();
        drop(receiver);
        assert_eq!(
            decide(&mut slot, &reference, CONFIRMATION, Decision::Abandon),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(state(&mut slot, None).unwrap()["candidate"], Value::Null);
        assert!(
            slot.publish(INSTANCE, review(), Some(SessionState::Validated))
                .is_ok()
        );
        drop(owner);
    }

    #[test]
    fn a_late_drop_of_an_older_worker_never_withdraws_a_newer_candidate() {
        let mut slot = Candidates::default();
        let (first, old_worker) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        decide(&mut slot, &first, CONFIRMATION, Decision::Approve).unwrap();
        // The old worker still runs its approval while a new candidate appears.
        let (second, _new_worker) = slot
            .publish(INSTANCE, review(), Some(SessionState::Validated))
            .unwrap();
        drop(old_worker);
        let shown = state(&mut slot, Some(&second)).unwrap();
        assert_eq!(shown["state"], "awaiting_decision");
        assert_eq!(state(&mut slot, Some(&first)), Err(ErrorCode::StaleContext));
    }

    #[test]
    fn snapshot_without_base_and_with_u64_revision_stays_text() {
        let mut slot = Candidates::default();
        let summary = ReviewSummary {
            base_generation: None,
            candidate_revision: SnapshotRevision::new(u64::MAX),
            confirmation: format!("APPROVE {} {}", u64::MAX, "0".repeat(64)),
        };
        // The worker keeps its handle, or the candidate would be withdrawn.
        let _worker = slot
            .publish(INSTANCE, summary, Some(SessionState::Validated))
            .unwrap();
        let review = &state(&mut slot, None).unwrap()["review"];
        assert_eq!(review["base_generation"], Value::Null);
        assert_eq!(review["candidate_revision"], u64::MAX.to_string());
    }
}

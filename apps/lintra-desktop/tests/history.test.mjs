import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { loadComponent } from "./tsx.mjs";
import { historyCandidateState, historyCandidateDecide, historyCandidateApprove, encodeRequest, IpcError,
  historyArchiveState, historyKeyChoose, historyArchiveChoose, historyArchiveCreate, historyArchiveBackup, historyArchiveRestore, archiveNameValid, historyNamespaceParameters, historyNamespaceCheck,
  historyOriginsPage, historyOriginAttest, historyOriginWithdraw, historyOmissionsState, historyOmissionsConsent,
  historyRunTraces, historyInputChoose, historyRunStart, historyRunState } from "../src/ipc.ts";
import * as ipc from "../src/ipc.ts";

// U-CAD-02: historical candidate DTOs (docs/migration/ipc-v1/HISTORY.md).
globalThis.window = { crypto: globalThis.crypto };
afterEach(clearMocks);
const candidate = { schemaVersion: 1, instance_id: "a".repeat(32), candidate_id: "b".repeat(32) };
const confirmation = `APPROVE 4 ${"0f".repeat(32)}`;
const review = { schemaVersion: 1, base_generation: "3", candidate_revision: "4", confirmation };
const shown = { schemaVersion: 1, candidate, state: "awaiting_decision", review };
const empty = { schemaVersion: 1, candidate: null, state: null, review: null };
function mock(response, observe = () => {}) {
  mockIPC((command, bytes) => {
    assert.equal(command, "lintra_ipc");
    const request = JSON.parse(new TextDecoder().decode(bytes)); observe(request);
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "result", payload: response })).buffer;
  });
}
async function rejects(promise, code = "IPC_INVALID_MESSAGE") {
  await assert.rejects(promise, error => error instanceof IpcError && error.code === code);
}

test("candidate state and decision send exact DTOs and keep revisions as text", async () => {
  mock(empty, r => assert.deepEqual(r.payload, { schemaVersion: 1, candidate: null }));
  assert.deepEqual(await historyCandidateState(), empty);
  mock(shown, r => assert.deepEqual(r.payload, { schemaVersion: 1, candidate }));
  assert.deepEqual(await historyCandidateState(candidate), shown);
  const replay = { ...shown, state: "already_committed", review: { ...review, base_generation: null } };
  mock(replay); assert.deepEqual(await historyCandidateState(), replay);
  const max = { ...shown, review: { ...review, candidate_revision: "18446744073709551615", confirmation: `APPROVE 18446744073709551615 ${"00".repeat(32)}` } };
  mock(max); assert.equal((await historyCandidateState()).review.candidate_revision, "18446744073709551615");
  // The renderer sends the reference and the confirmation it showed, nothing else.
  mock({ ...shown, state: "abandon_requested" }, r => assert.deepEqual(r.payload, { schemaVersion: 1, candidate, confirmation, decision: "abandon" }));
  assert.equal((await historyCandidateDecide(candidate, confirmation, "abandon")).state, "abandon_requested");
});

// U-CAD-06: approval has its own operation. The renderer sends the format
// only; Rust opens the native confirmation and save dialog.
test("approval sends the reference, the confirmation and the format, never a path", async () => {
  for (const format of ["jsonl", "csv", "xlsx"]) {
    const reply = { schemaVersion: 1, disposition: "requested", candidate: { ...shown, state: "approve_requested" } };
    mock(reply, r => assert.deepEqual(r.payload, { schemaVersion: 1, candidate, confirmation, format }));
    assert.deepEqual(await historyCandidateApprove(candidate, confirmation, format), reply);
  }
  for (const disposition of ["native_confirmation_declined", "native_selection_cancelled", "destination_not_allowed"]) {
    mock({ schemaVersion: 1, disposition, candidate: shown });
    assert.equal((await historyCandidateApprove(candidate, confirmation, "jsonl")).disposition, disposition);
  }
  // The candidate may have gone during the dialogs: the slot is shown as is.
  mock({ schemaVersion: 1, disposition: "native_selection_cancelled", candidate: empty });
  assert.equal((await historyCandidateApprove(candidate, confirmation, "jsonl")).candidate.candidate, null);
  const other = { ...candidate, candidate_id: "c".repeat(32) };
  const requested = { ...shown, state: "approve_requested" };
  for (const bad of [
    { schemaVersion: 1, disposition: "requested", candidate: shown },
    { schemaVersion: 1, disposition: "requested", candidate: empty },
    { schemaVersion: 1, disposition: "requested", candidate: { ...requested, candidate: other } },
    { schemaVersion: 1, disposition: "requested", candidate: { ...requested, review: { ...review, confirmation: `APPROVE 4 ${"1f".repeat(32)}` } } },
    { schemaVersion: 1, disposition: "approved", candidate: requested },
    { schemaVersion: 1, disposition: "requested", candidate: requested, path: "/x" },
  ]) { mock(bad); await rejects(historyCandidateApprove(candidate, confirmation, "jsonl")); }
});

test("candidate replies outside the contract are protocol errors", async () => {
  const other = { ...candidate, candidate_id: "c".repeat(32) };
  for (const bad of [
    { ...empty, state: "awaiting_decision" },
    { ...empty, review },
    { ...shown, state: null },
    { ...shown, state: "approved" },
    { ...shown, review: null },
    { ...shown, extra: true },
    { ...shown, candidate: { ...candidate, candidate_id: "B".repeat(32) } },
    { ...shown, candidate: { ...candidate, extra: 1 } },
    { ...shown, review: { ...review, candidate_revision: 4 } },
    { ...shown, review: { ...review, candidate_revision: "04" } },
    { ...shown, review: { ...review, candidate_revision: "0", confirmation: `APPROVE 0 ${"0f".repeat(32)}` } },
    { ...shown, review: { ...review, base_generation: 3 } },
    // A confirmation must name the revision shown with it.
    { ...shown, review: { ...review, confirmation: `APPROVE 5 ${"0f".repeat(32)}` } },
    { ...shown, review: { ...review, confirmation: "APPROVE 4 " } },
    { ...shown, review: { ...review, confirmation: `APPROVE 4 ${"0F".repeat(32)}` } },
    { ...shown, review: { ...review, fingerprint: "0f" } },
  ]) {
    mock(bad); await rejects(historyCandidateState());
  }
  mock({ ...shown, review: { ...review, schemaVersion: 2 } });
  await rejects(historyCandidateState(), "IPC_UNSUPPORTED_VERSION");
  // A reply for another candidate, or a decision state that does not match.
  mock({ ...shown, candidate: other }); await rejects(historyCandidateState(candidate));
  mock(empty); await rejects(historyCandidateState(candidate));
  mock({ ...shown, state: "approve_requested" }); await rejects(historyCandidateDecide(candidate, confirmation, "abandon"));
  mock({ ...shown, state: "abandon_requested", candidate: other }); await rejects(historyCandidateDecide(candidate, confirmation, "abandon"));
  mock({ ...shown, state: "abandon_requested", review: { ...review, confirmation: `APPROVE 4 ${"1f".repeat(32)}` } });
  await rejects(historyCandidateDecide(candidate, confirmation, "abandon"));
});

test("malformed candidate requests never leave the renderer", async () => {
  let sent = 0;
  mock(shown, () => sent++);
  for (const [ref, text, decision] of [
    [{ ...candidate, candidate_id: "x" }, confirmation, "abandon"],
    [{ ...candidate, review }, confirmation, "abandon"],
    [candidate, "", "abandon"],
    [candidate, "x".repeat(257), "abandon"],
    [candidate, "APPROVE\n4", "abandon"],
    [candidate, "APPROVÉ 4", "abandon"],
    [candidate, confirmation, "proceed"],
    // U-CAD-06: no approval through decide.
    [candidate, confirmation, "approve"],
  ]) {
    await rejects(historyCandidateDecide(ref, text, decision));
  }
  for (const [ref, text, format] of [
    [{ ...candidate, candidate_id: "x" }, confirmation, "jsonl"],
    [candidate, "", "jsonl"],
    [candidate, confirmation, "pdf"],
    [candidate, confirmation, null],
  ]) await rejects(historyCandidateApprove(ref, text, format));
  await rejects(historyCandidateState({ ...candidate, instance_id: "A".repeat(32) }));
  assert.equal(sent, 0);
  assert.throws(() => encodeRequest("history_approve", "r1", { schemaVersion: 1 }), IpcError);
  assert.ok(encodeRequest("history_candidate_state", "r1", { schemaVersion: 1, candidate: null }).byteLength > 0);
});

test("Rust errors on a candidate keep their technical codes", async () => {
  for (const code of ["IPC_STALE_CONTEXT", "IPC_INVALID_STATE"]) {
    mockIPC((_, bytes) => {
      const request = JSON.parse(new TextDecoder().decode(bytes));
      return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "error",
        error: { schemaVersion: 1, category: "technical", code } })).buffer;
    });
    await rejects(historyCandidateApprove(candidate, confirmation, "jsonl"), code);
  }
});

// U-CAD-03: archive, key and namespace preflight.
const archiveRef = "c".repeat(32);
const keyState = { schemaVersion: 1, key: { schemaVersion: 1, key_id: "synthetic-key" }, archive: null, rejection: null };
const verified = { ...keyState, archive: { schemaVersion: 1, archive_ref: archiveRef, storage_format: "3", name: "cad" } };
const nothing = { schemaVersion: 1, key: null, archive: null, rejection: null };
const found = { schemaVersion: 2, preflight: { schemaVersion: 2, archive_ref: archiveRef, kind: "snapshot", base_generation: null, year: 2026, quarter: 1, month: null }, rejection: null };
// U-NORM-04: a cross-run profile binds a month (SIOC) or a quarter (HOSPICE), never both.
const monthly = { schemaVersion: 2, preflight: { ...found.preflight, kind: "cross_run", quarter: null, month: 2 }, rejection: null };
const quarterly = { schemaVersion: 2, preflight: { ...found.preflight, kind: "cross_run" }, rejection: null };
const values = [{ parameter_id: "sending_ulss", kind: "text", text: "501" }, { parameter_id: "year", kind: "integer", text: "2026" }];

test("preflight requests carry no path and replies keep their exact shape", async () => {
  mock(nothing, r => assert.deepEqual(r.payload, { schemaVersion: 1 }));
  assert.deepEqual(await historyArchiveState(), nothing);
  mock(keyState, r => assert.deepEqual(r.payload, { schemaVersion: 1, key_id: "synthetic-key" }));
  assert.deepEqual(await historyKeyChoose("synthetic-key"), keyState);
  mock({ ...nothing, rejection: "key_length" }); assert.equal((await historyKeyChoose("synthetic-key")).rejection, "key_length");
  mock({ ...nothing, rejection: "key_is_input" }); assert.equal((await historyKeyChoose("synthetic-key")).rejection, "key_is_input");
  mock(verified, r => assert.deepEqual(r.payload, { schemaVersion: 1 }));
  assert.deepEqual(await historyArchiveChoose(), verified);
  // M-FLUSSI-07: a folder name that is not plain arrives as null.
  const unnamed = { ...verified, archive: { ...verified.archive, name: null } };
  mock(unnamed); assert.deepEqual(await historyArchiveChoose(), unnamed);
  const longest = { ...verified, archive: { ...verified.archive, name: "a".repeat(128) } };
  mock(longest); assert.deepEqual(await historyArchiveChoose(), longest);
  mock({ ...keyState, rejection: "key_mismatch" }); assert.equal((await historyArchiveChoose()).rejection, "key_mismatch");
  const declared = { schemaVersion: 1, schema_ref: "i_schema_0", kind: "snapshot", parameters: [{ schemaVersion: 1, parameter_id: "year", value_kind: "integer", namespace: false }], rejection: null };
  mock(declared, r => assert.deepEqual(r.payload, { schemaVersion: 1, schema_ref: "i_schema_0" }));
  assert.deepEqual(await historyNamespaceParameters("i_schema_0"), declared);
  const plain = { schemaVersion: 1, schema_ref: "i_schema_0", kind: null, parameters: null, rejection: "not_historical" };
  mock(plain); assert.deepEqual(await historyNamespaceParameters("i_schema_0"), plain);
  const crossRun = { ...declared, kind: "cross_run" };
  mock(crossRun); assert.deepEqual(await historyNamespaceParameters("i_schema_0"), crossRun);
  mock(quarterly); assert.deepEqual(await historyNamespaceCheck("i_schema_0", archiveRef, "T1", values), quarterly);
  mock(found, r => assert.deepEqual(r.payload, { schemaVersion: 1, schema_ref: "i_schema_0", archive_ref: archiveRef, submission_id: "T1",
    values: [{ schemaVersion: 1, parameter_id: "sending_ulss", value: { schemaVersion: 1, kind: "text", text: "501" } },
      { schemaVersion: 1, parameter_id: "year", value: { schemaVersion: 1, kind: "integer", text: "2026" } }] }));
  assert.deepEqual(await historyNamespaceCheck("i_schema_0", archiveRef, "T1", values), found);
  mock(monthly); assert.deepEqual(await historyNamespaceCheck("i_schema_0", archiveRef, "T1", values), monthly);
  const based = { ...found, preflight: { ...found.preflight, base_generation: "18446744073709551615" } };
  mock(based); assert.equal((await historyNamespaceCheck("i_schema_0", archiveRef, "T1", values)).preflight.base_generation, "18446744073709551615");
  mock({ schemaVersion: 2, preflight: null, rejection: "invalid_binding" });
  assert.equal((await historyNamespaceCheck("i_schema_0", archiveRef, "T1", values)).rejection, "invalid_binding");
});

test("preflight replies outside the contract are protocol errors", async () => {
  for (const bad of [
    { ...nothing, rejection: "key_length" }, // a state query never carries a rejection
    { ...verified, key: null },               // an archive without its key
    { ...verified, archive: { ...verified.archive, path: "/x" } },
    { ...verified, archive: { ...verified.archive, archive_ref: "C".repeat(32) } },
    { ...verified, archive: { ...verified.archive, storage_format: 3 } },
    // M-FLUSSI-07: the name is a plain folder name or null, never a path.
    { ...verified, archive: { schemaVersion: 1, archive_ref: archiveRef, storage_format: "3" } },
    { ...verified, archive: { ...verified.archive, name: "/home/x/cad" } },
    { ...verified, archive: { ...verified.archive, name: "C:\\cad" } },
    { ...verified, archive: { ...verified.archive, name: "archivio con spazi" } },
    { ...verified, archive: { ...verified.archive, name: "-cad" } },
    { ...verified, archive: { ...verified.archive, name: "" } },
    { ...verified, archive: { ...verified.archive, name: "a".repeat(129) } },
    { ...verified, archive: { ...verified.archive, name: 3 } },
    { ...nothing, path: "/x" },
  ]) { mock(bad); await rejects(historyArchiveState()); }
  for (const bad of [{ ...keyState, rejection: "key_length" }, { ...nothing, rejection: "archive_corrupt" }]) {
    mock(bad); await rejects(historyKeyChoose("synthetic-key"));
  }
  for (const bad of [nothing, { ...verified, rejection: "archive_corrupt" }, { ...keyState, rejection: "key_length" }]) {
    mock(bad); await rejects(historyArchiveChoose());
  }
  for (const bad of [
    { schemaVersion: 1, schema_ref: "i_schema_1", kind: "snapshot", parameters: [], rejection: null },
    { schemaVersion: 1, schema_ref: "i_schema_0", kind: "snapshot", parameters: [], rejection: "not_historical" },
    // The kind is the core's: one of two, absent exactly when not historical.
    { schemaVersion: 1, schema_ref: "i_schema_0", parameters: [], rejection: null },
    { schemaVersion: 1, schema_ref: "i_schema_0", kind: "monthly", parameters: [], rejection: null },
    { schemaVersion: 1, schema_ref: "i_schema_0", kind: "snapshot", parameters: null, rejection: "not_historical" },
    { schemaVersion: 1, schema_ref: "i_schema_0", kind: "snapshot", parameters: [{ schemaVersion: 1, parameter_id: "year", value_kind: "number", namespace: false }], rejection: null },
    // The namespace flag is required and boolean (U-CAD-07).
    { schemaVersion: 1, schema_ref: "i_schema_0", kind: "snapshot", parameters: [{ schemaVersion: 1, parameter_id: "year", value_kind: "integer" }], rejection: null },
    { schemaVersion: 1, schema_ref: "i_schema_0", kind: "snapshot", parameters: [{ schemaVersion: 1, parameter_id: "year", value_kind: "integer", namespace: "no" }], rejection: null },
  ]) { mock(bad); await rejects(historyNamespaceParameters("i_schema_0")); }
  for (const bad of [
    { ...found, rejection: "invalid_binding" },
    // Exactly one of quarter and month; a snapshot has only the quarter.
    { ...monthly, preflight: { ...monthly.preflight, kind: "snapshot" } },
    { ...found, preflight: { ...found.preflight, month: 2 } },
    { ...found, preflight: { ...found.preflight, quarter: null } },
    { ...monthly, preflight: { ...monthly.preflight, quarter: 1 } },
    { ...monthly, preflight: { ...monthly.preflight, month: null } },
    { ...found, preflight: { ...found.preflight, kind: "monthly" } },
    { ...found, preflight: { ...found.preflight, archive_ref: "d".repeat(32) } },
    { ...found, preflight: { ...found.preflight, year: "2026" } },
    { ...found, preflight: { ...found.preflight, base_generation: 0 } },
    { ...found, preflight: { ...found.preflight, path: "/x" } },
    { schemaVersion: 2, preflight: null, rejection: "approved" },
  ]) { mock(bad); await rejects(historyNamespaceCheck("i_schema_0", archiveRef, "T1", values)); }
});

test("malformed preflight requests never leave the renderer", async () => {
  let sent = 0;
  mock(found, () => sent++);
  for (const id of ["", "a\nb", "k".repeat(129)]) await rejects(historyKeyChoose(id));
  await rejects(historyNamespaceParameters("../x"));
  for (const [schemaRef, ref, id, list] of [
    ["i_schema_0", "C".repeat(32), "T1", values],
    ["i_schema_0", archiveRef, "", values],
    ["i_schema_0", archiveRef, "T1", [...values, values[0]]],
    ["i_schema_0", archiveRef, "T1", [{ parameter_id: "year", kind: "integer", text: "2026.0" }]],
    ["i_schema_0", archiveRef, "T1", [{ parameter_id: "year", kind: "integer", text: "1", path: "/x" }]],
    ["i_schema_0", archiveRef, "T1", Array.from({ length: 33 }, (_, i) => ({ parameter_id: `p${i}`, kind: "text", text: "x" }))],
  ]) await rejects(historyNamespaceCheck(schemaRef, ref, id, list));
  // An archive name is one plain folder name, checked before sending (U-OPS-03).
  for (const name of ["", "../x", "a/b", "a\\b", "C:x", "-x", "_x", "x.y", "x ", "città", "n".repeat(65), "con", "NUL", "Com1", "lpt9"]) {
    assert.equal(archiveNameValid(name), false, name);
    await rejects(historyArchiveCreate(name));
  }
  assert.equal(sent, 0);
  assert.throws(() => encodeRequest("history_archive_open", "r1", { schemaVersion: 1 }), IpcError);
});

// U-OPS-03: a new archive is created by name in the per-account folder.
test("archive creation sends only the name and keeps the archive state shape", async () => {
  for (const name of ["cad-2026_q1", "A", "COM10", "console", "n".repeat(64)]) assert.equal(archiveNameValid(name), true, name);
  mock(verified, r => assert.deepEqual(r.payload, { schemaVersion: 1, name: "cad-2026_q1" }));
  assert.deepEqual(await historyArchiveCreate("cad-2026_q1"), verified);
  for (const rejection of ["archive_exists", "archive_unsafe", "archive_filesystem", "archive_unavailable"]) {
    mock({ ...keyState, rejection }); assert.equal((await historyArchiveCreate("cad")).rejection, rejection);
  }
  // No archive without a key, none next to a rejection, no reason of another operation.
  for (const bad of [nothing, { ...verified, rejection: "archive_exists" }, { ...keyState, rejection: "key_inside_archive" },
    { ...keyState, rejection: "key_length" }, { ...verified, archive: { ...verified.archive, path: "/x" } }]) {
    mock(bad); await rejects(historyArchiveCreate("cad"));
  }
});

// U-OPS-06 BACKUP-B: Rust makes and verifies the backup; the renderer gets
// the folder name, never a path, and only a backup or a known reason.
test("a backup returns a plain dated name or a backup reason, never a path", async () => {
  const made = { schemaVersion: 2, backup: { schemaVersion: 1, name: "cad-20261211-142101", storage_format: "3" }, rejection: null };
  mock(made, r => assert.deepEqual(r.payload, { schemaVersion: 2, archive_ref: archiveRef }));
  assert.deepEqual(await historyArchiveBackup(archiveRef), made);
  await rejects(historyArchiveBackup("/x"));
  mock({ ...made, backup: { ...made.backup, name: "archivio-19700101-000000" } });
  assert.equal((await historyArchiveBackup(archiveRef)).backup.name, "archivio-19700101-000000");
  for (const rejection of ["backup_exists", "backup_unverified", "archive_unsafe", "archive_filesystem", "archive_unavailable"]) {
    mock({ schemaVersion: 2, backup: null, rejection }); assert.equal((await historyArchiveBackup(archiveRef)).rejection, rejection);
  }
  for (const bad of [
    { schemaVersion: 2, backup: null, rejection: null },
    { ...made, rejection: "backup_exists" },
    { schemaVersion: 2, backup: null, rejection: "archive_exists" },
    { schemaVersion: 2, backup: null, rejection: "key_length" },
    ...["/x/cad-20261211-142101", "../cad-20261211-142101", "cad", "cad-2026-1211", "Dati Rossi-20261211-142101", "cad-20261211-142101\nx"]
      .map(name => ({ ...made, backup: { ...made.backup, name } })),
    { ...made, backup: { ...made.backup, path: "/x" } },
    { ...made, backup: { ...made.backup, storage_format: 3 } },
  ]) { mock(bad); await rejects(historyArchiveBackup(archiveRef)); }
});

// U-OPS-08: Rust restores a backup chosen in its dialog into a new archive;
// the renderer gets the archive state, the folder name and counts only.
test("a restore returns the new current archive and its inventory, never a path", async () => {
  const inventory = { schemaVersion: 1, name: "cad-20261211-142101-ripristino-20261211-150000", namespaces: "2", revisions: "3", records: "3", facts: "2" };
  const done = { schemaVersion: 2, state: verified, restored: inventory };
  mock(done, r => assert.deepEqual(r.payload, { schemaVersion: 1 }));
  assert.deepEqual(await historyArchiveRestore(), done);
  // A cancelled dialog: the state as it was, nothing restored.
  for (const state of [verified, keyState]) {
    mock({ schemaVersion: 2, state, restored: null }); assert.deepEqual((await historyArchiveRestore()).state, state);
  }
  for (const rejection of ["restore_exists", "restore_unverified", "key_mismatch", "key_inside_archive", "archive_corrupt", "archive_unsafe"]) {
    mock({ schemaVersion: 2, state: { ...keyState, rejection }, restored: null });
    assert.equal((await historyArchiveRestore()).state.rejection, rejection);
  }
  for (const bad of [
    { schemaVersion: 2, state: nothing, restored: null },
    { schemaVersion: 2, state: keyState, restored: inventory },
    { schemaVersion: 2, state: { ...verified, rejection: "restore_exists" }, restored: null },
    { schemaVersion: 2, state: { ...keyState, rejection: "backup_unverified" }, restored: null },
    { schemaVersion: 2, state: { ...keyState, rejection: "archive_exists" }, restored: null },
    ...["/x/cad-ripristino-20261211-150000", "cad-20261211-150000", "../cad-ripristino-20261211-150000", "cad-ripristino-2026121-150000"]
      .map(name => ({ ...done, restored: { ...inventory, name } })),
    { ...done, restored: { ...inventory, facts: 2 } },
    { ...done, restored: { ...inventory, facts: "-1" } },
    { ...done, restored: { ...inventory, path: "/x" } },
    { ...done, path: "/x" },
  ]) { mock(bad); await rejects(historyArchiveRestore()); }
});

// U-CAD-04: origins, omissions and PROCEED consent of the next run.
const originRef = "e".repeat(32);
const omissionRef = "f".repeat(32);
const sha = "0".repeat(64);
const entry = { schemaVersion: 1, origin_ref: originRef, join_id: "initial", trace_id: "O", lines: ["1", "7"], line_count: "2", attestation: null };
const attested = { schemaVersion: 1, year: 2026, quarter: 1, reference: "protocol-1", responsible: "synthetic-reviewer", evidence_sha256: sha };
const listed = { schemaVersion: 1, archive_ref: archiveRef, period: { schemaVersion: 1, year: 2026, quarter: 1 }, offset: "0",
  entries: [entry], next_offset: "1", has_more: false };
const claim = { year: 2026, quarter: 1, reference: "protocol-1", responsible: "synthetic-reviewer", evidence_sha256: sha };
const omission = { schemaVersion: 1, omission_ref: omissionRef, traces: ["T"], consent: false };
const omissions = { schemaVersion: 1, archive_ref: archiveRef, omission, rejection: null };

test("origins and consent carry references, never event values", async () => {
  mock(listed, r => assert.deepEqual(r.payload, { schemaVersion: 1, archive_ref: archiveRef, offset: "0" }));
  assert.deepEqual(await historyOriginsPage(archiveRef), listed);
  const none = { ...listed, period: null, entries: [], next_offset: "0" };
  mock(none); assert.deepEqual(await historyOriginsPage(archiveRef), none);
  const withAttestation = { ...listed, entries: [{ ...entry, attestation: attested }] };
  mock(withAttestation); assert.deepEqual(await historyOriginsPage(archiveRef), withAttestation);
  // The renderer sends the reference and the declared claim, no correlation.
  mock({ schemaVersion: 1, origin_ref: originRef, outcome: "attested", rejection: null },
    r => assert.deepEqual(r.payload, { schemaVersion: 1, archive_ref: archiveRef, origin_ref: originRef, ...claim }));
  assert.equal((await historyOriginAttest(archiveRef, originRef, claim)).outcome, "attested");
  for (const rejection of ["period_after_run", "document_is_key", "evidence_mismatch"]) {
    mock({ schemaVersion: 1, origin_ref: originRef, outcome: "rejected", rejection });
    assert.equal((await historyOriginAttest(archiveRef, originRef, claim)).rejection, rejection);
  }
  mock({ schemaVersion: 1, origin_ref: originRef, outcome: "withdrawn", rejection: null });
  assert.equal((await historyOriginWithdraw(archiveRef, originRef)).outcome, "withdrawn");
  mock(omissions, r => assert.deepEqual(r.payload, { schemaVersion: 1, archive_ref: archiveRef }));
  assert.deepEqual(await historyOmissionsState(archiveRef), omissions);
  const given = { ...omissions, omission: { ...omission, consent: true } };
  mock(given, r => assert.deepEqual(r.payload, { schemaVersion: 1, archive_ref: archiveRef, omission_ref: omissionRef, confirmation: "PROCEED" }));
  assert.equal((await historyOmissionsConsent(archiveRef, omissionRef, "PROCEED")).omission.consent, true);
  mock({ ...omissions, rejection: "confirmation_mismatch" });
  assert.equal((await historyOmissionsConsent(archiveRef, omissionRef, "proceed")).rejection, "confirmation_mismatch");
});

test("malformed origin replies and requests are refused", async () => {
  for (const bad of [
    { ...listed, entries: [{ ...entry, correlation: ["E01"] }] },
    { ...listed, entries: [{ ...entry, lines: [] }] },
    { ...listed, entries: [{ ...entry, lines: ["0"] }] },
    { ...listed, entries: [{ ...entry, line_count: "1" }] },
    { ...listed, entries: [entry, entry], next_offset: "2" },
    { ...listed, next_offset: "2" },
    { ...listed, period: null },
    { ...listed, archive_ref: "d".repeat(32) },
    { ...listed, entries: [{ ...entry, attestation: { ...attested, evidence_sha256: "A".repeat(64) } }] },
  ]) { mock(bad); await rejects(historyOriginsPage(archiveRef)); }
  for (const bad of [
    { schemaVersion: 1, origin_ref: "d".repeat(32), outcome: "attested", rejection: null },
    { schemaVersion: 1, origin_ref: originRef, outcome: "withdrawn", rejection: null },
    { schemaVersion: 1, origin_ref: originRef, outcome: "rejected", rejection: null },
    { schemaVersion: 1, origin_ref: originRef, outcome: "attested", rejection: "evidence_mismatch" },
  ]) { mock(bad); await rejects(historyOriginAttest(archiveRef, originRef, claim)); }
  for (const bad of [
    { ...omissions, omission: { ...omission, traces: [] } },
    { ...omissions, omission: { ...omission, traces: ["T", "T"] } },
    { ...omissions, omission: { ...omission, consent: "yes" } },
    { ...omissions, omission: { ...omission, consent: false } },
    { ...omissions, omission: { ...omission, omission_ref: "d".repeat(32), consent: true } },
  ]) { mock(bad); await rejects(historyOmissionsConsent(archiveRef, omissionRef, "PROCEED")); }
  let sent = 0;
  mock(listed, () => sent++);
  for (const changed of [{ year: 0 }, { quarter: 5 }, { reference: " " }, { responsible: "a\nb" }, { evidence_sha256: "x" }, { correlation: ["E01"] }]) {
    await rejects(historyOriginAttest(archiveRef, originRef, { ...claim, ...changed }));
  }
  await rejects(historyOriginsPage("C".repeat(32)));
  await rejects(historyOmissionsConsent(archiveRef, "x", "PROCEED"));
  assert.equal(sent, 0);
});

// U-CAD-05: inputs, start, run state and gating of the historical run.
const preview = { schemaVersion: 1, file_size: "8", sampled_bytes: "8", lf: "1", crlf: "0", lone_cr: "0", reached_eof: true };
const traceList = { schemaVersion: 1, schema_ref: "i_schema_0", rejection: null,
  traces: [{ schemaVersion: 1, trace_id: "A", input: preview }, { schemaVersion: 1, trace_id: "B1", input: null }] };
const run = { schemaVersion: 1, instance_id: "a".repeat(32), run_id: "2" };
const audit = { schemaVersion: 1, inserted: "1", updated: "0", disappeared: "0", reactivated: "0", unchanged: "0" };
const facts = { schemaVersion: 1, approvable: true, status: "completed_valid", completeness: "complete", truncated: false, non_definitive: false,
  unknown_evaluations: "0", skipped_evaluations: "0", reference_completeness: "complete", missing_origins: "0", cross_run: null,
  traces: [{ schemaVersion: 1, trace_id: "A", presence: "present", records: "1" }],
  candidate: { schemaVersion: 1, state: "validated", audit, origins: [] } };
const awaiting = { schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: facts, decision: null, approval: null, terminal: null };
const valid = { schemaVersion: 1, kind: "validation", status: "completed_valid", completeness: "complete", truncated: false, report_available: true };
const technical = { schemaVersion: 1, kind: "technical_failure", error: { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" } };
const notStarted = { schemaVersion: 1, kind: "not_started", reason: "cancelled" };
const partial = { ...facts, approvable: false, completeness: "partial", unknown_evaluations: "3", candidate: null,
  traces: [...facts.traces, { schemaVersion: 1, trace_id: "B1", presence: "absent", records: null }] };
const idle = { schemaVersion: 1, run: null, archive_ref: null, phase: null, rejection: null, outcome: null, decision: null, approval: null, terminal: null };
const files = { schemaVersion: 1, published_roles: ["report", "summary", "audit", "audit_summary"],
  destination: { schemaVersion: 1, local_files: "4", remote_files: "0", undetermined_files: "0", warning_acknowledged: false } };
const approval = (outcome, revision = null, resolution = null, published = files) => ({ schemaVersion: 1, outcome, revision, resolution, files: published });
const none = { ...files, published_roles: [] };

test("run requests name traces and values, never paths", async () => {
  mock(traceList, r => assert.deepEqual(r.payload, { schemaVersion: 1, schema_ref: "i_schema_0" }));
  assert.deepEqual(await historyRunTraces("i_schema_0"), traceList);
  const flat = { schemaVersion: 1, schema_ref: "i_schema_0", traces: null, rejection: "not_historical" };
  mock(flat); assert.deepEqual(await historyRunTraces("i_schema_0"), flat);
  const chosen = { schemaVersion: 1, schema_ref: "i_schema_0", trace_id: "B1", disposition: "selected", input: preview };
  mock(chosen, r => assert.deepEqual(r.payload, { schemaVersion: 1, schema_ref: "i_schema_0", trace_id: "B1" }));
  assert.deepEqual(await historyInputChoose("i_schema_0", "B1"), chosen);
  mock({ ...chosen, disposition: "cancelled", input: null });
  assert.equal((await historyInputChoose("i_schema_0", "B1")).input, null);
  for (const policy of ["strict", "continue_with_available_evidence"]) {
    mock({ schemaVersion: 2, run, rejection: null }, r => assert.deepEqual(r.payload, { schemaVersion: 1, schema_ref: "i_schema_0",
      archive_ref: archiveRef, submission_id: "T1", reference_policy: policy,
      values: values.map(v => ({ schemaVersion: 1, parameter_id: v.parameter_id, value: { schemaVersion: 1, kind: v.kind, text: v.text } })) }));
    assert.deepEqual((await historyRunStart("i_schema_0", archiveRef, "T1", values, policy)).run, run);
  }
  for (const rejection of ["consent_required", "traces_required", "invalid_binding", "archive_busy"]) {
    mock({ schemaVersion: 2, run: null, rejection });
    assert.equal((await historyRunStart("i_schema_0", archiveRef, "T1", values, "strict")).rejection, rejection);
  }
});

const failedRun = () => ({ ...awaiting, phase: "finished", outcome: null, rejection: "generation_conflict", terminal: technical });
test("the run state carries the core's gating and nothing else", async () => {
  mock(idle, r => assert.deepEqual(r.payload, { schemaVersion: 1 })); assert.deepEqual(await historyRunState(), idle);
  mock(awaiting); assert.deepEqual(await historyRunState(), awaiting);
  const running = { ...awaiting, phase: "running", outcome: null };
  mock(running); assert.deepEqual(await historyRunState(), running);
  const replay = { ...awaiting, outcome: { ...facts, candidate: { ...facts.candidate, state: "already_committed" } } };
  mock(replay); assert.equal((await historyRunState()).outcome.candidate.state, "already_committed");
  for (const decision of ["abandoned", "cancelled"]) {
    mock({ ...awaiting, phase: "finished", decision, terminal: valid }); assert.equal((await historyRunState()).decision, decision);
  }
  // U-CAD-06: every approval outcome as Rust settled it.
  for (const [decision, settled] of [
    ["approved", approval("committed", "4")],
    ["cancelled", approval("cancelled", null, null, null)],
    ["not_approved", approval("publication_failed", null, null, none)],
    ["not_approved", approval("generation_conflict")],
    ["not_approved", approval("technical_failure", null, null, null)],
    ["outcome_unknown", approval("commit_outcome_unknown", "4", "published")],
    ["outcome_unknown", approval("commit_outcome_unknown", null, "conflicting_submission")],
    ["outcome_unknown", approval("commit_outcome_unknown", null, "unavailable")],
  ]) {
    // R1-03: only a commit (or a cancel) ends the job as a validation.
    const terminal = decision === "approved" || decision === "cancelled" ? valid : technical;
    const state = { ...awaiting, phase: "finished", decision, approval: settled, terminal };
    mock(state); assert.deepEqual(await historyRunState(), state);
  }
  // Found not written: the candidate awaits a new explicit decision.
  const again = { ...awaiting, approval: approval("commit_outcome_unknown", null, "not_published") };
  mock(again); assert.deepEqual(await historyRunState(), again);
  mock({ ...failedRun(), rejection: "submission_already_approved" });
  assert.equal((await historyRunState()).rejection, "submission_already_approved");
  const unknown = { ...awaiting, phase: "finished", outcome: partial, terminal: valid };
  mock(unknown); assert.equal((await historyRunState()).outcome.approvable, false);
  const failed = { ...awaiting, phase: "finished", outcome: null, rejection: "generation_conflict", terminal: technical };
  mock(failed); assert.equal((await historyRunState()).rejection, "generation_conflict");
  // R1-01/R1-03: a job that ended without the historical body still ends the run.
  for (const terminal of [technical, notStarted]) {
    const ended = { ...awaiting, phase: "finished", outcome: null, terminal };
    mock(ended); assert.deepEqual(await historyRunState(), ended);
  }
  const origin = { schemaVersion: 1, year: 2025, quarter: 4, reference: "protocol-1", responsible: "synthetic-reviewer",
    evidence_sha256: sha, recorded_at: "2026-12-09T10:00:00Z" };
  const withOrigin = { ...awaiting, outcome: { ...facts, candidate: { ...facts.candidate, origins: [origin] } } };
  mock(withOrigin); assert.deepEqual((await historyRunState()).outcome.candidate.origins, [origin]);
});

test("run replies outside the contract are protocol errors", async () => {
  for (const bad of [
    { ...traceList, schema_ref: "i_schema_1" },
    { ...traceList, traces: [] },
    { ...traceList, traces: [traceList.traces[0], traceList.traces[0]] },
    { ...traceList, traces: [{ ...traceList.traces[0], input: { ...preview, path: "/x" } }] },
    { ...traceList, traces: [{ ...traceList.traces[0], path: "/x" }] },
    { ...traceList, rejection: "not_historical" },
  ]) { mock(bad); await rejects(historyRunTraces("i_schema_0")); }
  const chosen = { schemaVersion: 1, schema_ref: "i_schema_0", trace_id: "B1", disposition: "selected", input: preview };
  for (const bad of [{ ...chosen, input: null }, { ...chosen, disposition: "cancelled" }, { ...chosen, trace_id: "A" }, { ...chosen, disposition: "chosen" }]) {
    mock(bad); await rejects(historyInputChoose("i_schema_0", "B1"));
  }
  for (const bad of [{ schemaVersion: 2, run, rejection: "consent_required" }, { schemaVersion: 2, run: null, rejection: null },
    { schemaVersion: 2, run: null, rejection: "approved" }, { schemaVersion: 2, run: { ...run, run_id: "0" }, rejection: null }]) {
    mock(bad); await rejects(historyRunStart("i_schema_0", archiveRef, "T1", values, "strict"));
  }
  for (const bad of [
    // Only a core Preview is a candidate, and only a candidate is approvable.
    { ...awaiting, outcome: { ...facts, candidate: null } },
    { ...awaiting, phase: "finished", outcome: { ...partial, approvable: true }, terminal: valid },
    { ...awaiting, phase: "finished", outcome: { ...partial, candidate: facts.candidate }, terminal: valid },
    // Finished exactly when the job is terminal, with a terminal of the job's own shape.
    { ...awaiting, phase: "finished", outcome: partial },
    { ...awaiting, terminal: valid },
    { ...awaiting, phase: "running", outcome: null, terminal: notStarted },
    { ...awaiting, phase: "finished", outcome: null, terminal: { ...technical, error: { ...technical.error, code: "E_X" } } },
    { ...awaiting, phase: "finished", outcome: null, terminal: { ...notStarted, reason: "declined" } },
    { ...idle, terminal: technical },
    // A decision ends a finished preview; nothing awaits one without a candidate.
    { ...awaiting, decision: "abandoned" },
    { ...awaiting, phase: "finished", outcome: partial, decision: "abandoned", terminal: valid },
    { ...awaiting, phase: "running", outcome: null, decision: "cancelled" },
    { ...awaiting, decision: "approved" },
    // U-CAD-06: approved exactly when committed, a revision only for a
    // confirmed commit, a reconciliation only after an ambiguous one, all
    // four files before any commit.
    { ...awaiting, phase: "finished", decision: "approved", terminal: valid },
    { ...awaiting, phase: "finished", decision: "abandoned", approval: approval("committed", "4"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "approved", approval: approval("committed"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "approved", approval: approval("committed", "4", null, none), terminal: valid },
    { ...awaiting, phase: "finished", decision: "not_approved", approval: approval("generation_conflict", "4"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "not_approved", approval: approval("commit_outcome_unknown", null, "unavailable"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "outcome_unknown", approval: approval("commit_outcome_unknown"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "outcome_unknown", approval: approval("committed", "4", "published"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "outcome_unknown", approval: approval("commit_outcome_unknown", "4", "published", none), terminal: valid },
    { ...awaiting, phase: "finished", decision: "not_approved", terminal: valid },
    { ...awaiting, approval: approval("commit_outcome_unknown", null, "unavailable") },
    { ...awaiting, approval: approval("committed", "4") },
    { ...awaiting, phase: "finished", outcome: partial, decision: null, approval: approval("generation_conflict"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "not_approved", approval: { ...approval("generation_conflict"), path: "/x" }, terminal: valid },
    { ...awaiting, phase: "finished", decision: "not_approved", approval: approval("generation_conflict", null, null, { ...files, published_roles: ["report", "report"] }), terminal: valid },
    { ...awaiting, phase: "finished", decision: "approval_unavailable", terminal: valid },
    // R1-03: the job's end agrees with the approval.
    { ...awaiting, phase: "finished", decision: "approved", approval: approval("committed", "4"), terminal: technical },
    { ...awaiting, phase: "finished", decision: "outcome_unknown", approval: approval("commit_outcome_unknown", null, "unavailable"), terminal: valid },
    { ...awaiting, phase: "finished", decision: "not_approved", approval: approval("generation_conflict"), terminal: valid },
    { ...awaiting, phase: "finished", outcome: { ...partial, traces: [{ ...partial.traces[1], records: "4" }] }, terminal: valid },
    { ...awaiting, outcome: { ...facts, unknown_evaluations: 3 } },
    { ...awaiting, outcome: { ...facts, traces: [] } },
    { ...awaiting, outcome: { ...facts, records: [] } },
    { ...awaiting, outcome: { ...facts, candidate: { ...facts.candidate, audit: { ...audit, rows: [] } } } },
    { ...awaiting, outcome: { ...facts, candidate: { ...facts.candidate, state: "approved" } } },
    { ...awaiting, rejection: "lost" },
    { ...awaiting, archive_ref: "C".repeat(32) },
    { ...awaiting, phase: "waiting" },
    { ...idle, phase: "running" },
    { ...idle, archive_ref: archiveRef },
  ]) { mock(bad); await rejects(historyRunState()); }
});

test("malformed run requests never leave the renderer", async () => {
  let sent = 0;
  mock(traceList, () => sent++);
  await rejects(historyRunTraces("../x"));
  await rejects(historyInputChoose("i_schema_0", ""));
  await rejects(historyInputChoose("i_schema_0", "a\nb"));
  for (const [ref, id, list, policy] of [
    ["C".repeat(32), "T1", values, "strict"],
    [archiveRef, "", values, "strict"],
    [archiveRef, "T1", [...values, values[0]], "strict"],
    [archiveRef, "T1", [{ parameter_id: "year", kind: "integer", text: "2026.0" }], "strict"],
    [archiveRef, "T1", values, "lenient"],
    [archiveRef, "T1", values, null],
  ]) await rejects(historyRunStart("i_schema_0", ref, id, list, policy));
  assert.equal(sent, 0);
});

// Codex U-CAD-06 R1-02: Rust may republish the candidate under a new
// reference (a commit found not written) while a reply is lost. The real
// helpers of the hook read the slot from Rust, never retry the approval.
test("a lost approval reply and a republished candidate resynchronize from Rust", async () => {
  const { approveCandidate, awaitedCandidate } = await loadComponent("History");
  const fresh = { ...shown, candidate: { ...candidate, candidate_id: "d".repeat(32) } };
  const sent = [];
  mockIPC((_, bytes) => {
    const request = JSON.parse(new TextDecoder().decode(bytes)); sent.push(request.operation);
    const reply = request.operation === "history_candidate_approve"
      ? { kind: "error", error: { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" } }
      : { kind: "result", payload: fresh };
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, ...reply })).buffer;
  });
  const update = await approveCandidate(shown, "jsonl");
  assert.deepEqual(update.candidate, fresh);
  assert.equal(update.message.alert, true);
  assert.deepEqual(sent, ["history_candidate_approve", "history_candidate_state"]);
  // Polling: the slot is read at every tick while a decision is awaited,
  // even when the shown candidate is itself awaiting one.
  const again = { ...awaiting, approval: approval("commit_outcome_unknown", null, "not_published") };
  assert.deepEqual(await awaitedCandidate(again), fresh);
  assert.equal(await awaitedCandidate({ ...awaiting, phase: "running", outcome: null }), undefined);
  assert.deepEqual(sent, ["history_candidate_approve", "history_candidate_state", "history_candidate_state"]);
});

// U-NORM-04: the cross-run counts of a SIOC run, exactly as Rust reports them.
const crossTrace = { schemaVersion: 1, trace_id: "1", baseline_revision: "2", carry_forward_identical: "1", new_records: "0",
  historical_key_content_mismatch: "0", reused_records: "0", missing_previous_records: "0", indeterminate: false, unknown_reason: null };
const crossRun = { schemaVersion: 2, base_generation: "2", reporting_year: "2026", reporting_month: "2", reporting_quarter: null, initial_baseline: false,
  unreported_errors: "0", traces: [crossTrace, { ...crossTrace, trace_id: "2" }] };
// CONTRACT.md, «Versione dei DTO»: the previous form is unsupported, not malformed.
test("the previous version of a changed form is refused as unsupported", async () => {
  const replies = [
    [() => historyArchiveBackup(archiveRef), { schemaVersion: 1, backup: null, rejection: "backup_exists" }],
    [() => historyArchiveRestore(), { schemaVersion: 1, state: verified, restored: null }],
    [() => ipc.historyArchiveFlow("default", "i_schema_0"), { schemaVersion: 1, state: verified, active: null }],
    [() => ipc.historyArchiveFlow("import", "i_schema_0"), { schemaVersion: 2, state: verified, active: null,
      imported: { schemaVersion: 1, lines: [], organizations_differ: false, replaced: null } }],
    [() => historyRunStart("i_schema_0", archiveRef, "T1", values, "strict"), { schemaVersion: 1, run, rejection: null }],
    [() => ipc.analysisHistoryStart("i_plan_3"), { schemaVersion: 1, run, rejection: null }],
    [() => ipc.exportState("e_1"), { schemaVersion: 1, export_ref: "e_1", state: "writing" }],
    [() => ipc.xlsx("xlsx_state", { schemaVersion: 2, import_ref: "one", missing_offset: "0" }), { schemaVersion: 1, phase: "working", import_ref: "one" }],
    [() => historyNamespaceCheck("i_schema_0", archiveRef, "T1", values), { ...found, schemaVersion: 1 }],
    [() => historyNamespaceCheck("i_schema_0", archiveRef, "T1", values), { ...found, preflight: { ...found.preflight, schemaVersion: 1 } }],
    [() => historyRunState(), { ...awaiting, outcome: { ...facts, cross_run: { ...crossRun, schemaVersion: 1 } } }],
  ];
  for (const [call, reply] of replies) { mock(reply); await rejects(call(), "IPC_UNSUPPORTED_VERSION"); }
});

test("a cross-run outcome carries the core's counts and nothing else", async () => {
  const sioc = { ...awaiting, outcome: { ...facts, cross_run: crossRun } };
  mock(sioc); assert.deepEqual(await historyRunState(), sioc);
  const hospice = { ...crossRun, reporting_month: null, reporting_quarter: "1" };
  mock({ ...awaiting, outcome: { ...facts, cross_run: hospice } });
  assert.deepEqual((await historyRunState()).outcome.cross_run, hospice);
  const unknown = { ...crossRun, traces: [{ ...crossTrace, indeterminate: true, unknown_reason: "missing_initial_baseline", baseline_revision: null }] };
  mock({ ...awaiting, outcome: { ...facts, cross_run: unknown } });
  assert.equal((await historyRunState()).outcome.cross_run.traces[0].unknown_reason, "missing_initial_baseline");
  for (const bad of [
    { ...crossRun, traces: [{ ...crossTrace, new_records: 1 }] },          // counts are decimal text
    { ...crossRun, traces: [crossTrace, crossTrace] },                      // each trace once
    { ...crossRun, traces: [{ ...crossTrace, record_key: "x" }] },          // never a key
    { ...crossRun, initial_baseline: "no" },
    { ...crossRun, reporting_month: 2 },
    { ...crossRun, reporting_quarter: "1" },                                // one period only
    { ...crossRun, reporting_month: null },
  ]) { mock({ ...awaiting, outcome: { ...facts, cross_run: bad } }); await rejects(historyRunState()); }
  const { cross_run: _, ...withoutCrossRun } = facts;
  mock({ ...awaiting, outcome: withoutCrossRun }); await rejects(historyRunState());
});

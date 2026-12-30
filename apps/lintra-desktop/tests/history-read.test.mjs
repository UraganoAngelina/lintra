// U-CAD-07: reads of the committed history (docs/migration/ipc-v1/HISTORY.md).
// Requests carry the verified archive and the line's namespace values only;
// replies carry provenance, counts and revisions, and anything outside the
// contract (a path, a record, an inconsistent combination) is refused.
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { IpcError, historyReadSnapshots, historyReadDiff, historyReadDiffState, historyReadDiffCancel, historyReadDiffExport,
  historyReadRecord } from "../src/ipc.ts";
import { diffExportText, recordText } from "../src/historical.ts";
import { refused } from "./refused.mjs";

globalThis.window = { crypto: globalThis.crypto };
afterEach(clearMocks);
const archiveRef = "c".repeat(32);
const line = { schemaRef: "i_schema_0", archiveRef, values: [{ parameter_id: "sending_ulss", kind: "text", text: "501" }] };
const wireLine = { schemaVersion: 1, schema_ref: "i_schema_0", archive_ref: archiveRef,
  values: [{ schemaVersion: 1, parameter_id: "sending_ulss", value: { schemaVersion: 1, kind: "text", text: "501" } }] };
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
const revision = n => ({ schemaVersion: 1, revision: String(n), submission_id: `T${n}`, created_at: "2026-12-09T10:00:00+00:00",
  validator_version: "lintra-desktop/0.1.1", validation_mode: "full", validation_status: "completed_valid", state: "approved_immutable",
  proceed_consent: false, reference_data: [{ schemaVersion: 1, dataset_id: "ulss", version: "2026" }],
  traces: [{ schemaVersion: 1, trace_id: "O", presence: "present", record_count: "2" }, { schemaVersion: 1, trace_id: "T", presence: "absent", record_count: null }] });
const page = { schemaVersion: 2, generation: "2", snapshots: [revision(1), revision(2)], next: null, rejection: null };

test("the snapshots page sends the line and keeps revisions consecutive", async () => {
  mock(page, r => { assert.equal(r.operation, "history_read_snapshots"); assert.deepEqual(r.payload, { ...wireLine, after: null }); });
  assert.deepEqual(await historyReadSnapshots(line), page);
  mock({ ...page, snapshots: [revision(2)] }, r => assert.equal(r.payload.after, "1"));
  assert.equal((await historyReadSnapshots(line, "1")).snapshots[0].revision, "2");
  const none = { schemaVersion: 2, generation: null, snapshots: [], next: null, rejection: null };
  mock(none); assert.deepEqual(await historyReadSnapshots(line), none);
  const full = { schemaVersion: 2, generation: "200", snapshots: Array.from({ length: 128 }, (_, i) => revision(i + 1)), next: "128", rejection: null };
  mock(full); assert.equal((await historyReadSnapshots(line)).next, "128");
  for (const rejection of ["not_historical", "invalid_binding", "archive_busy", "import_interrupted"]) {
    const reply = { schemaVersion: 2, generation: null, snapshots: null, next: null, rejection };
    mock(reply); assert.deepEqual(await historyReadSnapshots(line), reply);
  }
  await refused(() => historyReadSnapshots(line, "01"));
});

test("snapshot pages outside the contract are protocol errors", async () => {
  for (const bad of [
    { ...page, snapshots: [revision(2)] },                                  // not after the cursor
    { ...page, snapshots: [revision(1), revision(3)] },                    // a gap
    { ...page, generation: "1" },                                          // past the generation
    { ...page, generation: null },
    { ...page, next: "2" },                                                // a cursor on a short page
    { ...page, rejection: "not_historical" },
    { ...page, snapshots: [{ ...revision(1), path: "/x" }, revision(2)] },
    { ...page, snapshots: [{ ...revision(1), created_at: "ieri" }, revision(2)] },
    { ...page, snapshots: [{ ...revision(1), state: "draft_x" }, revision(2)] },
    { ...page, snapshots: [{ ...revision(1), traces: [{ schemaVersion: 1, trace_id: "O", presence: "absent", record_count: "2" }] }, revision(2)] },
    { ...page, snapshots: [{ ...revision(1), traces: [{ schemaVersion: 1, trace_id: "O", presence: "present", record_count: null }] }, revision(2)] },
  ]) { mock(bad); await rejects(historyReadSnapshots(line)); }
});

const counts = { schemaVersion: 1, inserted: "1", updated: "0", disappeared: "0", reactivated: "0", unchanged: "1" };
const ready = { schemaVersion: 1, archive_ref: archiveRef, revision: "2", phase: "ready", reason: null, counts,
  traces: [{ schemaVersion: 1, trace_id: "O", presence: "present", baseline_revision: "1" }], export: null };
const destination = { schemaVersion: 1, local_files: "2", remote_files: "0", undetermined_files: "0", warning_acknowledged: false };
const published = { schemaVersion: 1, published_roles: ["audit", "audit_summary"], destination };

test("a diff is started, polled, cancelled and exported with counts only", async () => {
  mock({ schemaVersion: 2, started: true, rejection: null }, r => {
    assert.equal(r.operation, "history_read_diff"); assert.deepEqual(r.payload, { ...wireLine, revision: "2" }); });
  assert.equal((await historyReadDiff(line, "2")).started, true);
  mock({ schemaVersion: 2, started: false, rejection: "revision_unknown" });
  assert.equal((await historyReadDiff(line, "9")).rejection, "revision_unknown");
  mock({ schemaVersion: 1, diff: ready }, r => { assert.equal(r.operation, "history_read_diff_state"); assert.deepEqual(r.payload, { schemaVersion: 1 }); });
  assert.deepEqual(await historyReadDiffState(), ready);
  const running = { ...ready, phase: "running", counts: null, traces: null };
  mock({ schemaVersion: 1, diff: running }); assert.equal((await historyReadDiffState()).phase, "running");
  const failed = { ...running, phase: "failed", reason: "history_inconsistent" };
  mock({ schemaVersion: 1, diff: failed }); assert.equal((await historyReadDiffState()).reason, "history_inconsistent");
  mock({ schemaVersion: 1, diff: { ...running, phase: "cancelled" } }, r => assert.equal(r.operation, "history_read_diff_cancel"));
  assert.equal((await historyReadDiffCancel()).phase, "cancelled");
  mock({ schemaVersion: 1, diff: null }); assert.equal(await historyReadDiffState(), null);
  mock({ schemaVersion: 1, diff: { ...ready, export: published } }); assert.deepEqual((await historyReadDiffState()).export, published);

  const done = { schemaVersion: 1, disposition: "published", reason: null, export: published };
  mock(done, r => { assert.equal(r.operation, "history_read_diff_export"); assert.deepEqual(r.payload, { schemaVersion: 1, archive_ref: archiveRef, revision: "2" }); });
  assert.deepEqual(await historyReadDiffExport(archiveRef, "2"), done);
  assert.deepEqual(diffExportText(done), { text: "Righe del diff e riepilogo salvati.", alert: false });
  for (const reason of ["native_selection_cancelled", "native_confirmation_declined", "destination_not_allowed"]) {
    const answer = { schemaVersion: 1, disposition: "not_requested", reason, export: null };
    mock(answer); assert.deepEqual(await historyReadDiffExport(archiveRef, "2"), answer);
    assert.equal(diffExportText(answer).alert, reason === "destination_not_allowed");
  }
  const partial = { schemaVersion: 1, disposition: "failed", reason: null, export: { ...published, published_roles: ["audit"] } };
  mock(partial); assert.match(diffExportText(await historyReadDiffExport(archiveRef, "2")).text, /salvato solo diff di audit/);
});

test("diff replies outside the contract are protocol errors", async () => {
  for (const bad of [
    { schemaVersion: 2, started: true, rejection: "revision_unknown" },
    { schemaVersion: 2, started: false, rejection: null },
    { schemaVersion: 2, started: false, rejection: "archive_corrupted" },
  ]) { mock(bad); await rejects(historyReadDiff(line, "2")); }
  for (const bad of [
    { ...ready, counts: null },
    { ...ready, reason: "history_changed" },
    { ...ready, phase: "running" },
    { ...ready, phase: "failed", reason: null, counts: null, traces: null },
    { ...ready, phase: "running", counts: null, traces: null, export: published },
    { ...ready, counts: { ...counts, rows: [] } },
    { ...ready, revision: "0x2" },
    { ...ready, export: { ...published, published_roles: ["audit_summary", "audit"] } },
    { ...ready, export: { ...published, published_roles: ["report"] } },
  ]) { mock({ schemaVersion: 1, diff: bad }); await rejects(historyReadDiffState()); }
  for (const bad of [
    { schemaVersion: 1, disposition: "published", reason: null, export: { ...published, published_roles: ["audit"] } },
    { schemaVersion: 1, disposition: "published", reason: null, export: null },
    { schemaVersion: 1, disposition: "not_requested", reason: null, export: null },
    { schemaVersion: 1, disposition: "failed", reason: "native_selection_cancelled", export: published },
    { schemaVersion: 1, disposition: "published", reason: null, export: published, path: "/x" },
  ]) { mock(bad); await rejects(historyReadDiffExport(archiveRef, "2")); }
});

const occurrence = { schemaVersion: 1, revision: "1", submission_id: "T1", created_at: "2026-12-09T10:00:00Z", current: false };
const found = { schemaVersion: 2, disposition: "found", reason: null, field_id: null, occurrence, generation: "2" };

test("a record lookup sends the trace only and returns revisions", async () => {
  mock(found, r => { assert.equal(r.operation, "history_read_record"); assert.deepEqual(r.payload, { ...wireLine, trace_id: "T" }); });
  assert.deepEqual(await historyReadRecord(line, "T"), found);
  assert.match(recordText(found).text, /Ultima presenza nella revisione 1 \(invio «T1»/);
  const current = { ...found, occurrence: { ...occurrence, revision: "2", current: true } };
  mock(current); assert.match(recordText(await historyReadRecord(line, "T")).text, /presente nell’ultima revisione, la 2/);
  for (const answer of [
    { schemaVersion: 2, disposition: "not_found", reason: null, field_id: null, occurrence: null, generation: "2" },
    { schemaVersion: 2, disposition: "not_found", reason: null, field_id: null, occurrence: null, generation: null },
    { schemaVersion: 2, disposition: "cancelled", reason: null, field_id: null, occurrence: null, generation: null },
    { schemaVersion: 2, disposition: "invalid", reason: "component_too_long", field_id: "4.1", occurrence: null, generation: null },
    { schemaVersion: 2, disposition: "rejected", reason: "not_declared", field_id: null, occurrence: null, generation: null },
  ]) { mock(answer); assert.deepEqual(await historyReadRecord(line, "T"), answer); }
  assert.match(recordText({ schemaVersion: 2, disposition: "invalid", reason: "component_missing", field_id: "4.2", occurrence: null, generation: null }).text, /campo 4\.2/);
});

test("record replies outside the contract are protocol errors", async () => {
  for (const bad of [
    { ...found, occurrence: { ...occurrence, current: true } },              // current but not the generation
    { ...found, occurrence: { ...occurrence, revision: "2" } },              // the generation but not current
    { ...found, occurrence: { ...occurrence, revision: "3" } },              // past the generation
    { ...found, generation: null },
    { ...found, occurrence: { ...occurrence, key: "E01" } },                 // a key value
    { ...found, occurrence: null },
    { schemaVersion: 2, disposition: "not_found", reason: null, field_id: null, occurrence, generation: "2" },
    { schemaVersion: 2, disposition: "cancelled", reason: null, field_id: null, occurrence: null, generation: "2" },
    { schemaVersion: 2, disposition: "invalid", reason: "not_declared", field_id: "4.1", occurrence: null, generation: null },
    { schemaVersion: 2, disposition: "invalid", reason: "component_too_long", field_id: null, occurrence: null, generation: null },
    { schemaVersion: 2, disposition: "rejected", reason: "component_missing", field_id: null, occurrence: null, generation: null },
    { schemaVersion: 2, disposition: "found_all", reason: null, field_id: null, occurrence: null, generation: null },
  ]) { mock(bad); await rejects(historyReadRecord(line, "T")); }
});

test("the reads of the previous version are refused as unsupported", async () => {
  for (const [call, reply] of [
    [() => historyReadSnapshots(line), page],
    [() => historyReadDiff(line, "2"), { started: true, rejection: null }],
    [() => historyReadRecord(line, "T"), found],
  ]) { mock({ ...reply, schemaVersion: 1 }); await rejects(call(), "IPC_UNSUPPORTED_VERSION"); }
});

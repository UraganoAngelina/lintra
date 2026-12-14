import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { afterEach, test } from "node:test";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import * as ipc from "../src/ipc.ts";

// U-CAD-08: the frames the real backend exchanged in the CAD83 end-to-end
// test (src-tauri/src/state/cad_e2e.rs) replayed through the renderer's
// client. Each call must send exactly the recorded payload, and its decoder
// must accept the recorded answer (or raise the recorded error code). No
// answer here is written by hand: they come from the backend.
globalThis.window = { crypto: globalThis.crypto };
afterEach(clearMocks);
const transcript = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));

const values = list => list.map(({ parameter_id, value }) => ({ parameter_id, kind: value.kind, text: value.text }));
const line = p => ({ schemaRef: p.schema_ref, archiveRef: p.archive_ref, values: values(p.values) });
/** The GUI's client call for each recorded operation, from its payload. */
const calls = {
  app_info: () => ipc.appInfo(),
  client_ready: () => ipc.clientReady(),
  catalog_page: p => ipc.catalogPage(p.offset),
  history_namespace_parameters: p => ipc.historyNamespaceParameters(p.schema_ref),
  history_key_choose: p => ipc.historyKeyChoose(p.key_id),
  history_archive_choose: () => ipc.historyArchiveChoose(),
  history_run_traces: p => ipc.historyRunTraces(p.schema_ref),
  history_input_choose: p => ipc.historyInputChoose(p.schema_ref, p.trace_id),
  history_namespace_check: p => ipc.historyNamespaceCheck(p.schema_ref, p.archive_ref, p.submission_id, values(p.values)),
  history_run_start: p => ipc.historyRunStart(p.schema_ref, p.archive_ref, p.submission_id, values(p.values), p.reference_policy),
  history_run_state: () => ipc.historyRunState(),
  history_omissions_state: p => ipc.historyOmissionsState(p.archive_ref),
  validation_state: p => ipc.validationState(p.run),
  validation_acknowledge: p => ipc.validationAcknowledge(p.run),
  results_overview: p => ipc.resultsOverview(p.run),
  history_candidate_state: p => ipc.historyCandidateState(p.candidate),
  history_candidate_approve: p => ipc.historyCandidateApprove(p.candidate, p.confirmation, p.format),
  history_candidate_decide: p => ipc.historyCandidateDecide(p.candidate, p.confirmation, p.decision),
  history_origins_page: p => ipc.historyOriginsPage(p.archive_ref, p.offset),
  history_origin_attest: p => ipc.historyOriginAttest(p.archive_ref, p.origin_ref,
    { year: p.year, quarter: p.quarter, reference: p.reference, responsible: p.responsible, evidence_sha256: p.evidence_sha256 }),
  history_read_snapshots: p => ipc.historyReadSnapshots(line(p), p.after),
  history_read_diff: p => ipc.historyReadDiff(line(p), p.revision),
  history_read_diff_state: () => ipc.historyReadDiffState(),
  history_read_diff_export: p => ipc.historyReadDiffExport(p.archive_ref, p.revision),
  history_read_record: p => ipc.historyReadRecord(line(p), p.trace_id),
};

/** Replays `frames`; returns the operations seen. */
async function replay(frames) {
  assert.ok(frames.length > 0);
  const seen = new Set();
  for (const [index, { operation, payload, reply }] of frames.entries()) {
    const where = `frame ${index} ${operation}`;
    assert.ok(calls[operation], `${where}: no GUI client call`);
    seen.add(operation);
    // Requests are checked after the call: an assertion thrown inside the
    // mock would reach the client as a technical failure, hiding the frame.
    const sent = [];
    mockIPC((command, bytes) => {
      const request = JSON.parse(new TextDecoder().decode(bytes));
      sent.push({ command, request });
      return new TextEncoder().encode(JSON.stringify({ ...reply, request_id: request.request_id })).buffer;
    });
    const checkSent = () => {
      assert.equal(sent.length, 1, where);
      assert.equal(sent[0].command, "lintra_ipc", where);
      assert.equal(sent[0].request.operation, operation, where);
      assert.deepEqual(sent[0].request.payload, payload, where);
    };
    if (reply.kind === "error") {
      await assert.rejects(calls[operation](payload),
        error => error instanceof ipc.IpcError && error.code === reply.error.code, where);
      checkSent();
    } else {
      const decoded = await calls[operation](payload).catch(error => { checkSent(); throw error; });
      checkSent();
      // The decoder keeps the backend's answer as is (acknowledge returns
      // nothing; the diff state returns its `diff` member).
      const expected = operation === "history_read_diff_state" ? reply.payload.diff : reply.payload;
      if (decoded !== undefined) assert.deepEqual(decoded, expected, where);
    }
    clearMocks();
  }
  return seen;
}

test("the CAD83 end-to-end frames are the GUI client's own requests and decode as recorded", async () => {
  const seen = await replay(transcript("./cad-e2e-transcript.json"));
  // Every step of the workflow went through the GUI's client.
  for (const operation of ["history_candidate_approve", "history_candidate_decide", "history_origin_attest",
    "history_read_diff_export", "history_read_record", "results_overview", "validation_acknowledge"]) assert.ok(seen.has(operation), operation);
});

// U-NORM-04: the SIOC run (traces 1–3, cross-run counts, traces_required)
// recorded by src-tauri/src/state/cad_e2e/sioc.rs.
test("the SIOC end-to-end frames are the GUI client's own requests and decode as recorded", async () => {
  const frames = transcript("./sioc-e2e-transcript.json");
  const seen = await replay(frames);
  for (const operation of ["history_candidate_approve", "history_run_start", "validation_acknowledge", "history_read_snapshots",
    "history_read_diff_export", "history_read_record"]) assert.ok(seen.has(operation), operation);
  const states = frames.filter(f => f.operation === "history_run_state" && f.reply.payload.outcome);
  assert.ok(states.every(f => f.reply.payload.outcome.cross_run !== null));
  assert.ok(frames.some(f => f.operation === "history_run_start" && f.reply.payload.rejection === "traces_required"));
});

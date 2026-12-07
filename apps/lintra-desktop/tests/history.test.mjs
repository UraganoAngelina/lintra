import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { historyCandidateState, historyCandidateDecide, encodeRequest, IpcError } from "../src/ipc.ts";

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
  for (const [decision, state] of [["approve", "approve_requested"], ["abandon", "abandon_requested"]]) {
    // The renderer sends the reference and the confirmation it showed, nothing else.
    mock({ ...shown, state }, r => assert.deepEqual(r.payload, { schemaVersion: 1, candidate, confirmation, decision }));
    assert.equal((await historyCandidateDecide(candidate, confirmation, decision)).state, state);
  }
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
  mock({ ...shown, state: "abandon_requested" }); await rejects(historyCandidateDecide(candidate, confirmation, "approve"));
  mock({ ...shown, state: "approve_requested", candidate: other }); await rejects(historyCandidateDecide(candidate, confirmation, "approve"));
  mock({ ...shown, state: "approve_requested", review: { ...review, confirmation: `APPROVE 4 ${"1f".repeat(32)}` } });
  await rejects(historyCandidateDecide(candidate, confirmation, "approve"));
});

test("malformed candidate requests never leave the renderer", async () => {
  let sent = 0;
  mock(shown, () => sent++);
  for (const [ref, text, decision] of [
    [{ ...candidate, candidate_id: "x" }, confirmation, "approve"],
    [{ ...candidate, review }, confirmation, "approve"],
    [candidate, "", "approve"],
    [candidate, "x".repeat(257), "approve"],
    [candidate, "APPROVE\n4", "approve"],
    [candidate, "APPROVÉ 4", "approve"],
    [candidate, confirmation, "proceed"],
  ]) {
    await rejects(historyCandidateDecide(ref, text, decision));
  }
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
    await rejects(historyCandidateDecide(candidate, confirmation, "approve"), code);
  }
});

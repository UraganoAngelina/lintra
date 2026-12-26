import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { afterEach, test } from "node:test";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { appInfo, clientReady, decodeReply, encodeRequest, errorText, IpcError } from "../src/ipc.ts";

globalThis.window = { crypto: globalThis.crypto };
afterEach(clearMocks);
const id = "fixture_1";
const raw = text => new TextEncoder().encode(text).buffer;
const frame = payload => ({ schemaVersion: 1, request_id: id, kind: "result", payload });
const capability = { schemaVersion: 1, id: "history_run", function: "Approvazione", readiness: "available", limits: ["Solo dati sintetici."] };
const info = { schemaVersion: 1, app_version: "0.1.1-rc.3", validation_available: false, capabilities: [capability], account_data: "ready" };
const reject = (run, code = "IPC_INVALID_MESSAGE") => assert.throws(run,
  error => error instanceof IpcError && error.code === code);

// T-UR-139: every malformed text is a complete, correlated reply with one
// fault, beside the same reply without it. The good one is accepted, so the
// refusal comes from the rule under test and not from a missing member.
const reply = member => `{"schemaVersion":1,"request_id":"${id}","kind":"result","payload":{"schemaVersion":1,${member}}}`;

for (const vector of JSON.parse(readFileSync(new URL("./ipc-vectors.json", import.meta.url), "utf8"))) {
  test(`Rust/TS shared vector: ${vector.name}`, () => {
    const response = raw(JSON.stringify(vector.response));
    if (vector.response.kind === "error") {
      reject(() => decodeReply(response, id), vector.response.error.code);
    } else {
      assert.deepEqual(JSON.parse(new TextDecoder().decode(encodeRequest("app_info", id, { schemaVersion: 1 }))), JSON.parse(vector.request));
      assert.deepEqual(decodeReply(response, id), vector.response.payload);
    }
  });
}

test("only raw bytes pass the UTF-8 and whole-message limits", () => {
  const good = reply('"text":"x"');
  const bytes = new TextEncoder().encode(good);
  assert.deepEqual(decodeReply(bytes.buffer, id), { schemaVersion: 1, text: "x" });
  // The same reply in another container: a string, its object, a view.
  for (const value of [good, JSON.parse(good), [good], bytes, null]) reject(() => decodeReply(value, id));
  reject(() => decodeReply(raw(`\ufeff${good}`), id));
  // One byte no UTF-8 text holds, inside the string: only its decoding fails.
  const broken = bytes.slice();
  broken[good.indexOf('"x"') + 1] = 0xff;
  assert.equal(JSON.parse(new TextDecoder().decode(broken)).payload.text, "\ufffd");
  reject(() => decodeReply(broken.buffer, id));
  const empty = JSON.stringify(frame({ schemaVersion: 1, padding: "" }));
  const atLimit = raw(JSON.stringify(frame({ schemaVersion: 1, padding: "x".repeat(1_048_576 - empty.length) })));
  assert.equal(atLimit.byteLength, 1_048_576);
  assert.equal(decodeReply(atLimit, id).padding.length, 1_048_576 - empty.length);
  reject(() => decodeReply(new Uint8Array(1_048_577).buffer, id), "IPC_PAYLOAD_TOO_LARGE");
  assert.equal(decodeReply(raw(JSON.stringify(frame({ schemaVersion: 1, text: "è😊{[\\\"" }))), id).text, "è😊{[\\\"");
});

test("depth, duplicate keys, exact integers and Unicode are checked before DTO use", () => {
  for (const [count, valid] of [[30, true], [31, false]]) {
    const text = `{"schemaVersion":1,"request_id":"${id}","kind":"result","payload":{"schemaVersion":1,"nested":${"[".repeat(count)}0${"]".repeat(count)}}}`;
    if (valid) assert.ok(decodeReply(raw(text), id));
    else reject(() => decodeReply(raw(text), id));
  }
  // Rules JSON.parse does not have: it reads the bad reply too, with every
  // member of the envelope, so nothing else in the decoder can refuse it.
  for (const [rule, bad, good] of [
    ["duplicate key", '"a":1,"a":1', '"a":1,"b":1'],
    ["duplicate key spelled with an escape", '"a":{"key":1,"\\u006bey":2}', '"a":{"key":1,"\\u006bez":2}'],
    ["lone high surrogate", '"s":"\\ud800"', '"s":"\\ud83d\\ude00"'],
    ["lone low surrogate", '"s":"\\udc00"', '"s":"\\ue000"'],
    ["high surrogate before a letter", '"s":"\\ud800X"', '"s":"\\ud800\\udc00"'],
    ["decimal point", '"n":1.0', '"n":1'], ["exponent", '"n":1e0', '"n":10'],
    ["integer above 2^53-1", '"n":9007199254740992', '"n":9007199254740991'],
    ["integer below -(2^53-1)", '"n":-9007199254740992', '"n":-9007199254740991'],
  ]) {
    assert.deepEqual(Object.keys(JSON.parse(reply(bad))), ["schemaVersion", "request_id", "kind", "payload"], rule);
    assert.ok(decodeReply(raw(reply(good)), id), rule);
    assert.throws(() => decodeReply(raw(reply(bad)), id), error => error instanceof IpcError && error.code === "IPC_INVALID_MESSAGE", rule);
  }
  // Not JSON at all: the complete reply with its grammar broken once.
  const whole = reply('"s":"x"');
  assert.ok(decodeReply(raw(`${whole}\n`), id));
  for (const text of [reply('"n":NaN'), `${whole} trailing`, whole.slice(0, -1), whole.slice(0, -4), `[${whole}]`]) {
    if (!text.startsWith("[")) assert.throws(() => JSON.parse(text), SyntaxError);
    reject(() => decodeReply(raw(text), id));
  }
  for (const value of [-9007199254740991, 9007199254740991]) {
    assert.equal(decodeReply(raw(JSON.stringify(frame({ schemaVersion: 1, value }))), id).value, value);
  }
});

test("version, envelope shape, correlation and error category cannot silently fall back", () => {
  const valid = frame(info);
  for (const invalid of [
    { ...valid, extra: true }, { ...valid, request_id: "other" }, { ...valid, request_id: null },
    { ...valid, kind: "event" }, { ...valid, payload: [] }, { ...valid, schemaVersion: true },
    { ...valid, schemaVersion: 65536 }, { ...valid, payload: {} },
    { schemaVersion: 1, request_id: id, kind: "error", error: { schemaVersion: 1, code: "IPC_BUSY", category: "protocol" } },
    { schemaVersion: 1, request_id: id, kind: "error", error: { schemaVersion: 1, code: "CompletedInvalid", category: "technical" } },
  ]) reject(() => decodeReply(raw(JSON.stringify(invalid)), id));
  for (const changed of [{ ...valid, schemaVersion: 2 }, { ...valid, payload: { schemaVersion: 2 } }]) {
    reject(() => decodeReply(raw(JSON.stringify(changed)), id), "IPC_UNSUPPORTED_VERSION");
  }
  reject(() => encodeRequest("execute_sql", id, { schemaVersion: 1 }));
  reject(() => encodeRequest("app_info", "x".repeat(65), { schemaVersion: 1 }));
});

test("typed client invokes only the raw dispatcher and verifies both exact DTOs", async () => {
  const operations = [];
  mockIPC((command, bytes) => {
    assert.equal(command, "lintra_ipc");
    assert.ok(bytes instanceof Uint8Array);
    const request = JSON.parse(new TextDecoder().decode(bytes));
    assert.deepEqual(request.payload, { schemaVersion: 1 });
    operations.push(request.operation);
    return raw(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "result",
      payload: request.operation === "app_info" ? info : { schemaVersion: 1, ready: true } }));
  });
  assert.deepEqual(await appInfo(), info);
  await clientReady();
  assert.deepEqual(operations, ["app_info", "client_ready"]);
});

// U-OPS-03: the per-account data root state, a closed set without paths.
test("the per-account data state is one of four words", async () => {
  for (const account_data of ["ready", "unsafe", "filesystem", "unavailable"]) {
    mockIPC((_command, bytes) => {
      const request = JSON.parse(new TextDecoder().decode(bytes));
      return raw(JSON.stringify({ ...frame({ ...info, account_data }), request_id: request.request_id }));
    });
    assert.equal((await appInfo()).account_data, account_data);
  }
});

test("the disclosure is decoded at its exact bounds, counted in code points", async () => {
  const edge = { ...capability, function: "è".repeat(120), limits: Array(8).fill("😊".repeat(300)), readiness: "unavailable" };
  const payload = { ...info, capabilities: Array.from({ length: 16 }, (_, index) => ({ ...edge, id: "f" + "_".repeat(index) })) };
  mockIPC((_command, bytes) => {
    const request = JSON.parse(new TextDecoder().decode(bytes));
    return raw(JSON.stringify({ ...frame(payload), request_id: request.request_id }));
  });
  assert.deepEqual(await appInfo(), payload);
});

test("unknown fields and changed capability cannot enter the typed client", async () => {
  for (const payload of [
    { ...info, extra: true }, { ...info, app_version: "" }, { ...info, app_version: "<script>" },
    { ...info, validation_available: true }, { ...info, schemaVersion: 2 },
    // Disclosure: empty, not a list, repeated id, more than 16 entries,
    // unknown or missing members, unknown state, bad id, text out of bounds.
    { ...info, capabilities: [] },
    { ...info, capabilities: null },
    { ...info, capabilities: [capability, capability] },
    { ...info, capabilities: Array(17).fill(capability).map((c, i) => ({ ...c, id: `f_${"x".repeat(i)}` })) },
    { ...info, capabilities: [{ ...capability, extra: true }] },
    { ...info, capabilities: [{ ...capability, schemaVersion: 2 }] },
    { ...info, capabilities: [{ ...capability, readiness: "certified" }] },
    { ...info, capabilities: [{ ...capability, id: "History" }] },
    { ...info, capabilities: [{ ...capability, function: "" }] },
    { ...info, capabilities: [{ ...capability, function: "x".repeat(121) }] },
    { ...info, capabilities: [{ ...capability, limits: [] }] },
    { ...info, capabilities: [{ ...capability, limits: Array(9).fill("x") }] },
    { ...info, capabilities: [{ ...capability, limits: ["x".repeat(301)] }] },
    { ...info, capabilities: [{ ...capability, limits: [7] }] },
    { ...info, capabilities: undefined },
    // Per-account data: required, one of four words, never a path.
    { ...info, account_data: undefined }, { ...info, account_data: "Ready" }, { ...info, account_data: "/home/x/.local/share/Lintra" },
    { ...info, account_data: { state: "ready" } }, { ...info, account_data: null },
    { schemaVersion: 1, ready: true, extra: true }, { schemaVersion: 1, ready: false },
  ]) {
    mockIPC((_command, bytes) => {
      const request = JSON.parse(new TextDecoder().decode(bytes));
      return raw(JSON.stringify({ ...frame(payload), request_id: request.request_id }));
    });
    await assert.rejects(() => "ready" in payload ? clientReady() : appInfo(), IpcError);
  }
});

test("transport failures and every IPC error stay static, without technical or normative data", async () => {
  mockIPC(() => { throw new Error("SYNTHETIC secret path SQL record"); });
  await assert.rejects(appInfo, error => error.code === "IPC_TECHNICAL_FAILURE");
  for (const error of [
    new Error("SYNTHETIC secret path SQL record"),
    ...["IPC_UNSUPPORTED_VERSION", "IPC_INVALID_MESSAGE", "IPC_PAYLOAD_TOO_LARGE", "IPC_UNKNOWN_OPERATION",
      "IPC_UNAUTHORIZED", "IPC_STALE_CONTEXT", "IPC_BUSY", "IPC_INVALID_STATE", "IPC_TECHNICAL_FAILURE"].map(code => new IpcError(code)),
  ]) {
    assert.match(errorText(error), /Chiudi Lintra/);
    assert.doesNotMatch(errorText(error), /SYNTHETIC|SQL|record|CompletedValid|CompletedInvalid/);
  }
});

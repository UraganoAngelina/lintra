// T-UR-138: a request the client itself refuses. The transport only counts:
// an assertion thrown inside it would come back as the very IpcError the
// caller expects (src/ipc.ts turns any transport failure into one).
import assert from "node:assert/strict";
import { mockIPC } from "@tauri-apps/api/mocks";
import { IpcError } from "../src/ipc.ts";

export async function refused(call, code = "IPC_INVALID_MESSAGE") {
  let sent = 0;
  mockIPC(() => { sent += 1; throw new Error("sent"); });
  await assert.rejects(call, error => error instanceof IpcError && error.code === code);
  assert.equal(sent, 0, "the request reached the transport");
}

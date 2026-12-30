import { invoke } from "@tauri-apps/api/core";

const MAX_BYTES = 1_048_576;
const categories = {
  IPC_UNSUPPORTED_VERSION: "protocol",
  IPC_INVALID_MESSAGE: "protocol",
  IPC_PAYLOAD_TOO_LARGE: "protocol",
  IPC_UNKNOWN_OPERATION: "protocol",
  IPC_UNAUTHORIZED: "technical",
  IPC_STALE_CONTEXT: "technical",
  IPC_BUSY: "technical",
  IPC_INVALID_STATE: "technical",
  IPC_TECHNICAL_FAILURE: "technical",
} as const;
type ErrorCode = keyof typeof categories;
type RequestPayloads = {
  app_info: { schemaVersion: 1 };
  client_ready: { schemaVersion: 1 };
  catalog_page: { schemaVersion: 1; offset: string };
  catalog_refresh: { schemaVersion: 1 };
  xlsx_choose: { schemaVersion: 1 };
  xlsx_state: { schemaVersion: 2; import_ref: string; missing_offset: string };
  xlsx_cancel: { schemaVersion: 1; import_ref: string };
  xlsx_prepare: { schemaVersion: 1; import_ref: string; flow: string; date: string; types: { schemaVersion: 1; row: string; kind: string }[] };
  xlsx_save: { schemaVersion: 1; import_ref: string; confirm_existing: boolean };
  configuration_select: { schemaVersion: 1; schema_ref: string; encoding: "utf8" };
  configuration_page: { schemaVersion: 1; configuration_ref: string; offset: string };
  plan_create: { schemaVersion: 1; configuration_ref: string; mode: "local_only" | "full"; trace_ref: string | null };
  plan_input_choose: { schemaVersion: 1; plan_ref: string; trace_ref: string };
  plan_parameter_set: { schemaVersion: 1; plan_ref: string; parameter_ref: string; value: { schemaVersion: 1; kind: "text" | "integer"; text: string } };
  plan_prepare: { schemaVersion: 1; plan_ref: string };
  validation_start: { schemaVersion: 1; plan_ref: string; mode: "local_only" | "full" };
  validation_state: { schemaVersion: 1; run: RunRef | null };
  validation_acknowledge: { schemaVersion: 1; run: RunRef };
  validation_cancel: { schemaVersion: 1; run: RunRef };
  validation_progress: { schemaVersion: 1; run: RunRef };
  resource_budget_state: { schemaVersion: 1 };
  validation_budget: { schemaVersion: 1; run: RunRef };
  validation_budget_decide: { schemaVersion: 1; run: RunRef; confirmation_ref: string; decision: "proceed" | "cancel" };
  results_query: { schemaVersion: 1; run: RunRef; filters: ResultsFilter };
  results_query_state: { schemaVersion: 1; query_ref: string };
  results_page: { schemaVersion: 1; query_ref: string; offset: string; limit: number };
  results_overview: { schemaVersion: 1; run: RunRef };
  results_select: { schemaVersion: 1; query_ref: string; diagnostic_ref: string };
  results_text: { schemaVersion: 1; selection_ref: string; component_ref: string; offset: string; limit: number };
  results_context: { schemaVersion: 1; selection_ref: string; offset: string; limit: number };
  results_sources: { schemaVersion: 1; selection_ref: string; offset: string; limit: number };
  results_domain: { schemaVersion: 1; selection_ref: string; source_ref: string; cursor_ref: string | null };
  results_domain_state: { schemaVersion: 1; selection_ref: string; read_ref: string };
  report_about: { schemaVersion: 1; run: RunRef };
  report_controls: { schemaVersion: 1; report_ref: string; offset: string; limit: number };
  export_prepare: { schemaVersion: 1; report_ref: string; format: ExportFormat };
  export_execute: { schemaVersion: 1; export_ref: string };
  export_state: { schemaVersion: 1; export_ref: string };
  export_cancel: { schemaVersion: 1; export_ref: string };
  history_candidate_state: { schemaVersion: 1; candidate: CandidateRef | null };
  history_candidate_decide: { schemaVersion: 1; candidate: CandidateRef; confirmation: string; decision: "abandon" };
  history_candidate_approve: { schemaVersion: 1; candidate: CandidateRef; confirmation: string; format: ExportFormat };
  history_archive_state: { schemaVersion: 1 };
  history_key_choose: { schemaVersion: 1; key_id: string };
  history_archive_choose: { schemaVersion: 1 };
  history_archive_create: { schemaVersion: 1; name: string };
  history_archive_default: { schemaVersion: 1; schema_ref: string };
  history_archive_create_default: { schemaVersion: 1; schema_ref: string };
  history_archive_select: { schemaVersion: 1; schema_ref: string };
  history_archive_import: { schemaVersion: 1; schema_ref: string };
  analysis_history_start: { schemaVersion: 1; plan_ref: string };
  history_archive_backup: { schemaVersion: 2; archive_ref: string };
  history_archive_restore: { schemaVersion: 1 };
  history_namespace_parameters: { schemaVersion: 1; schema_ref: string };
  history_namespace_check: { schemaVersion: 1; schema_ref: string; archive_ref: string; submission_id: string;
    values: { schemaVersion: 1; parameter_id: string; value: { schemaVersion: 1; kind: "text" | "integer"; text: string } }[] };
  history_origins_page: { schemaVersion: 1; archive_ref: string; offset: string };
  history_origin_attest: { schemaVersion: 1; archive_ref: string; origin_ref: string; year: number; quarter: number;
    reference: string; responsible: string; evidence_sha256: string };
  history_origin_withdraw: { schemaVersion: 1; archive_ref: string; origin_ref: string };
  history_omissions_state: { schemaVersion: 1; archive_ref: string };
  history_omissions_consent: { schemaVersion: 1; archive_ref: string; omission_ref: string; confirmation: string };
  history_run_traces: { schemaVersion: 1; schema_ref: string };
  history_input_choose: { schemaVersion: 1; schema_ref: string; trace_id: string };
  history_run_start: { schemaVersion: 1; schema_ref: string; archive_ref: string; submission_id: string;
    values: NamespaceWire[]; reference_policy: ReferencePolicy };
  history_run_state: { schemaVersion: 1 };
  history_read_snapshots: ReadLineWire & { after: string | null };
  history_read_diff: ReadLineWire & { revision: string };
  history_read_diff_state: { schemaVersion: 1 };
  history_read_diff_cancel: { schemaVersion: 1 };
  history_read_diff_export: { schemaVersion: 1; archive_ref: string; revision: string };
  history_read_record: ReadLineWire & { trace_id: string };
};
type ReadLineWire = { schemaVersion: 1; schema_ref: string; archive_ref: string; values: NamespaceWire[] };
type Operation = keyof RequestPayloads;
type ObjectDto = Record<string, unknown>;
/** One function of the build as Rust discloses it (U-CAD-09): whether it is
 * offered and the limits its verification left open. Display only. */
export type Capability = { schemaVersion: 1; id: string; function: string; readiness: "available" | "unavailable"; limits: string[] };
/** Per-account data root (U-OPS-03): `ready`, or why runs, diffs and new archives are refused. */
export type AccountData = "ready" | "unsafe" | "filesystem" | "unavailable";
export type AppInfo = { schemaVersion: 1; app_version: string; validation_available: false; capabilities: Capability[]; account_data: AccountData };

export class IpcError extends Error {
  readonly code: ErrorCode;
  constructor(code: ErrorCode) {
    super(code);
    this.code = code;
  }
}

function invalid(): never { throw new IpcError("IPC_INVALID_MESSAGE"); }

function object(value: unknown): ObjectDto {
  if (typeof value !== "object" || value === null || Array.isArray(value)) invalid();
  return value as ObjectDto;
}

function exact(dto: ObjectDto, keys: string[]): void {
  if (Object.keys(dto).length !== keys.length || !keys.every(key => Object.hasOwn(dto, key))) invalid();
}

/** Another well-formed version is unsupported, never read as if it were the
 * expected one: 2 for a form changed after the ratified first one (CONTRACT.md). */
function version(dto: ObjectDto, expected: 1 | 2 = 1): void {
  const value = dto.schemaVersion;
  if (typeof value !== "number" || !Number.isInteger(value) || value < 1 || value > 65535) invalid();
  if (value !== expected) throw new IpcError("IPC_UNSUPPORTED_VERSION");
}

// JSON.parse loses duplicate keys and integer spelling; inspect bounded text first.
function strictJson(raw: unknown): ObjectDto {
  if (!(raw instanceof ArrayBuffer)) invalid();
  if (raw.byteLength > MAX_BYTES) throw new IpcError("IPC_PAYLOAD_TOO_LARGE");
  let text: string;
  try { text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(raw); }
  catch { return invalid(); }
  const stack: (Set<string> | null)[] = [];
  let index = 0;
  while (index < text.length) {
    const char = text[index];
    if (char === "{" || char === "[") {
      stack.push(char === "{" ? new Set() : null);
      if (stack.length > 32) invalid();
      index++;
    } else if (char === "}" || char === "]") {
      if (stack.length === 0) invalid();
      stack.pop();
      index++;
    } else if (char === '"') {
      const start = index++;
      let escaped = false;
      while (index < text.length) {
        const current = text[index++];
        if (escaped) escaped = false;
        else if (current === "\\") escaped = true;
        else if (current === '"') break;
      }
      let value: unknown;
      try { value = JSON.parse(text.slice(start, index)); } catch { return invalid(); }
      if (typeof value !== "string") invalid();
      for (let position = 0; position < value.length; position++) {
        const unit = value.charCodeAt(position);
        if (unit >= 0xd800 && unit <= 0xdbff) {
          const next = value.charCodeAt(++position);
          if (!(next >= 0xdc00 && next <= 0xdfff)) invalid();
        } else if (unit >= 0xdc00 && unit <= 0xdfff) invalid();
      }
      let next = index;
      while (/^[\t\r\n ]$/.test(text[next] ?? "")) next++;
      if (text[next] === ":") {
        const keys = stack[stack.length - 1];
        if (!keys || keys.has(value)) invalid();
        keys.add(value);
      }
    } else if (char !== undefined && /[-0-9]/.test(char)) {
      const start = index++;
      while (index < text.length && !/[\t\r\n ,\]}:{\["]/.test(text[index] ?? "")) index++;
      const token = text.slice(start, index);
      if (!/^-?(0|[1-9][0-9]*)$/.test(token) || !Number.isSafeInteger(Number(token))) invalid();
    } else index++;
  }
  if (stack.length !== 0) invalid();
  try { return object(JSON.parse(text)); } catch { return invalid(); }
}

/** Operations whose reply payload is in its second form. */
const REPLY_V2: ReadonlySet<Operation> = new Set<Operation>(["xlsx_state", "export_state", "history_archive_backup", "history_archive_restore",
  "history_archive_default", "history_archive_create_default", "history_archive_select", "history_archive_import",
  "analysis_history_start", "history_run_start", "history_namespace_check",
  "history_read_snapshots", "history_read_diff", "history_read_record"]);

export function decodeReply(raw: unknown, requestId: string, expected: 1 | 2 = 1): ObjectDto {
  const frame = strictJson(raw);
  version(frame);
  if (frame.kind === "error") {
    exact(frame, ["schemaVersion", "request_id", "kind", "error"]);
    if (frame.request_id !== null && frame.request_id !== requestId) invalid();
    const error = object(frame.error);
    version(error);
    exact(error, ["schemaVersion", "category", "code"]);
    if (typeof error.code !== "string" || !Object.hasOwn(categories, error.code)) invalid();
    const code = error.code as ErrorCode;
    if (error.category !== categories[code]) invalid();
    throw new IpcError(code);
  }
  exact(frame, ["schemaVersion", "request_id", "kind", "payload"]);
  if (frame.kind !== "result" || frame.request_id !== requestId) invalid();
  const dto = object(frame.payload);
  version(dto, expected);
  return dto;
}

export function encodeRequest<K extends Operation>(operation: K, requestId: string, payload: RequestPayloads[K]): Uint8Array {
  if (!/^[A-Za-z0-9_-]{1,64}$/.test(requestId)
      || !["app_info", "client_ready", "catalog_page", "catalog_refresh", "xlsx_choose", "xlsx_state", "xlsx_cancel", "xlsx_prepare", "xlsx_save", "configuration_select", "configuration_page", "plan_create", "plan_input_choose", "plan_parameter_set", "plan_prepare", "validation_start", "validation_state", "validation_acknowledge", "validation_cancel", "validation_progress", "resource_budget_state", "validation_budget", "validation_budget_decide", "results_query", "results_query_state", "results_page", "results_overview", "results_select", "results_text", "results_context", "results_sources", "results_domain", "results_domain_state", "report_about", "report_controls", "export_prepare", "export_execute", "export_state", "export_cancel", "history_candidate_state", "history_candidate_decide", "history_candidate_approve", "history_archive_state", "history_key_choose", "history_archive_choose", "history_archive_create", "history_archive_backup", "history_archive_restore", "history_archive_default", "history_archive_create_default", "history_archive_select", "history_archive_import", "analysis_history_start", "history_namespace_parameters", "history_namespace_check", "history_origins_page", "history_origin_attest", "history_origin_withdraw", "history_omissions_state", "history_omissions_consent", "history_run_traces", "history_input_choose", "history_run_start", "history_run_state", "history_read_snapshots", "history_read_diff", "history_read_diff_state", "history_read_diff_cancel", "history_read_diff_export", "history_read_record"].includes(operation)) invalid();
  const bytes = new TextEncoder().encode(JSON.stringify({
    schemaVersion: 1, request_id: requestId, kind: "request", operation,
    payload,
  }));
  if (bytes.byteLength > MAX_BYTES) throw new IpcError("IPC_PAYLOAD_TOO_LARGE");
  return bytes;
}

async function exchange<K extends Operation>(operation: K, payload: RequestPayloads[K]): Promise<ObjectDto> {
  const requestId = crypto.randomUUID();
  const bytes = encodeRequest(operation, requestId, payload);
  let raw: unknown;
  try { raw = await invoke<unknown>("lintra_ipc", bytes); }
  catch { throw new IpcError("IPC_TECHNICAL_FAILURE"); }
  return decodeReply(raw, requestId, REPLY_V2.has(operation) ? 2 : 1);
}

export async function appInfo(): Promise<AppInfo> {
  const dto = await exchange("app_info", { schemaVersion: 1 });
  exact(dto, ["schemaVersion", "app_version", "validation_available", "capabilities", "account_data"]);
  if (typeof dto.app_version !== "string" || dto.app_version.length < 1
      || dto.app_version.length > 64 || !/^[A-Za-z0-9.+-]+$/.test(dto.app_version)
      || dto.validation_available !== false) invalid();
  return { schemaVersion: 1, app_version: dto.app_version, validation_available: false, capabilities: readCapabilities(dto.capabilities),
    account_data: oneOf(dto.account_data, ["ready", "unsafe", "filesystem", "unavailable"] as const) };
}

// Same bounds as the tests of src-tauri/src/disclosure.rs, counted in
// Unicode scalar values like Rust's chars().
function bounded(value: unknown, max: number): string {
  const result = text(value);
  if ([...result].length > max) invalid();
  return result;
}
function readCapabilities(value: unknown): Capability[] {
  if (!Array.isArray(value) || value.length < 1 || value.length > 16) invalid();
  const ids = new Set<string>();
  return value.map(item => {
    const dto = versioned(item, ["schemaVersion", "id", "function", "readiness", "limits"]);
    if (typeof dto.id !== "string" || !/^[a-z_]{1,64}$/.test(dto.id) || ids.has(dto.id)) invalid();
    ids.add(dto.id);
    if (!Array.isArray(dto.limits) || dto.limits.length < 1 || dto.limits.length > 8) invalid();
    return { schemaVersion: 1, id: dto.id, function: bounded(dto.function, 120),
      readiness: oneOf(dto.readiness, ["available", "unavailable"] as const),
      limits: dto.limits.map(limit => bounded(limit, 300)) };
  });
}

export async function clientReady(): Promise<void> {
  const dto = await exchange("client_ready", { schemaVersion: 1 });
  exact(dto, ["schemaVersion", "ready"]);
  if (dto.ready !== true) invalid();
}

export type BundleProvenance = {
  schemaVersion: 1; bundle_source: "embedded" | "external";
  bundle_version: string | null; bundle_manifest_status: "present" | "absent";
};
/** One catalog row (M-FLUSSI-02): its own source, and whether Rust proposes
 * it as the default version of its flow (D-12, D-13). */
export type SchemaDescriptor = { schemaVersion: 1; schema_ref: string; flow_id: string; schema_version: string; trace_count: string;
  default: boolean; provenance: BundleProvenance };
/** `catalog_ref` changes with every refresh; pages of one listing share it. */
export type CatalogPage = { schemaVersion: 1; offset: string; entries: SchemaDescriptor[]; next_offset: string | null; catalog_ref: string };
export type CatalogRefresh = { schemaVersion: 1; catalog_ref: string; selection_kept: boolean };
export type ConfigurationSelection = {
  structural_only?: true;
  schemaVersion: 1; configuration_ref: string; flow_id: string; schema_version: string;
  schema_hash: string; encoding: "utf8"; trace_count: string; parameter_count: string; provenance: BundleProvenance;
};
export type ConfigurationDescriptor =
  | { schemaVersion: 1; kind: "trace"; trace_ref: string; trace_id: string }
  | { schemaVersion: 1; kind: "parameter"; parameter_ref: string; parameter_id: string; value_kind: "text" | "integer" };
export type ConfigurationPage = { schemaVersion: 1; configuration_ref: string; offset: string; descriptors: ConfigurationDescriptor[]; next_offset: string | null };

function text(value: unknown): string {
  if (typeof value !== "string" || value.length === 0) invalid();
  return value;
}
function opaque(value: unknown): string {
  const result = text(value);
  if (!/^[A-Za-z0-9_-]{1,128}$/.test(result)) invalid();
  return result;
}
function unsigned(value: unknown): string {
  const result = text(value);
  if (!/^(0|[1-9][0-9]{0,19})$/.test(result) || BigInt(result) > 18446744073709551615n) invalid();
  return result;
}
function provenance(value: unknown): BundleProvenance {
  const dto = object(value);
  version(dto);
  exact(dto, ["schemaVersion", "bundle_source", "bundle_version", "bundle_manifest_status"]);
  if (dto.bundle_source !== "embedded" && dto.bundle_source !== "external") invalid();
  if (dto.bundle_manifest_status !== "present" && dto.bundle_manifest_status !== "absent") invalid();
  const declared = dto.bundle_manifest_status === "present";
  if (declared ? typeof dto.bundle_version !== "string" || dto.bundle_version.length === 0
      : dto.bundle_version !== null || dto.bundle_source === "embedded") invalid();
  return { schemaVersion: 1, bundle_source: dto.bundle_source,
    bundle_version: declared ? text(dto.bundle_version) : null, bundle_manifest_status: dto.bundle_manifest_status };
}
function page(dto: ObjectDto, name: "entries" | "descriptors", offset: string): unknown[] {
  if (unsigned(dto.offset) !== offset || !Array.isArray(dto[name])) invalid();
  const rows = dto[name];
  if (rows.length > 64) invalid();
  if (dto.next_offset !== null && (rows.length !== 64
      || BigInt(unsigned(dto.next_offset)) !== BigInt(offset) + BigInt(rows.length))) invalid();
  return rows;
}

export async function catalogPage(offset = "0"): Promise<CatalogPage> {
  unsigned(offset);
  const dto = await exchange("catalog_page", { schemaVersion: 1, offset });
  exact(dto, ["schemaVersion", "offset", "entries", "next_offset", "catalog_ref"]);
  const entries = page(dto, "entries", offset).map(value => {
    const entry = object(value);
    version(entry);
    exact(entry, ["schemaVersion", "schema_ref", "flow_id", "schema_version", "trace_count", "default", "provenance"]);
    if (typeof entry.default !== "boolean") invalid();
    return { schemaVersion: 1 as const, schema_ref: opaque(entry.schema_ref), flow_id: text(entry.flow_id),
      schema_version: text(entry.schema_version), trace_count: unsigned(entry.trace_count), default: entry.default,
      provenance: provenance(entry.provenance) };
  });
  return { schemaVersion: 1, offset, entries, next_offset: dto.next_offset === null ? null : unsigned(dto.next_offset), catalog_ref: opaque(dto.catalog_ref) };
}

/** Rescan of the schema sources in Rust (D-11). */
export async function catalogRefresh(): Promise<CatalogRefresh> {
  const dto = await exchange("catalog_refresh", { schemaVersion: 1 });
  exact(dto, ["schemaVersion", "catalog_ref", "selection_kept"]);
  if (typeof dto.selection_kept !== "boolean") invalid();
  return { schemaVersion: 1, catalog_ref: opaque(dto.catalog_ref), selection_kept: dto.selection_kept };
}

export async function configurationSelect(schemaRef: string, encoding: "utf8"): Promise<ConfigurationSelection> {
  opaque(schemaRef);
  if (encoding !== "utf8") invalid();
  const dto = await exchange("configuration_select", { schemaVersion: 1, schema_ref: schemaRef, encoding });
  const structural = dto.structural_only === true;
  exact(dto, ["schemaVersion", "configuration_ref", "flow_id", "schema_version", "schema_hash", "encoding", "trace_count", "parameter_count", "provenance", ...(structural ? ["structural_only"] : [])]);
  const hash = text(dto.schema_hash);
  if (!/^[0-9a-f]{64}$/.test(hash) || dto.encoding !== "utf8") invalid();
  return { schemaVersion: 1, configuration_ref: opaque(dto.configuration_ref), flow_id: text(dto.flow_id),
    schema_version: text(dto.schema_version), schema_hash: hash, encoding: "utf8", trace_count: unsigned(dto.trace_count),
    parameter_count: unsigned(dto.parameter_count), provenance: provenance(dto.provenance), ...(structural ? { structural_only: true as const } : {}) };
}

export async function configurationPage(configurationRef: string, offset = "0"): Promise<ConfigurationPage> {
  opaque(configurationRef); unsigned(offset);
  const dto = await exchange("configuration_page", { schemaVersion: 1, configuration_ref: configurationRef, offset });
  exact(dto, ["schemaVersion", "configuration_ref", "offset", "descriptors", "next_offset"]);
  if (dto.configuration_ref !== configurationRef) invalid();
  const descriptors: ConfigurationDescriptor[] = page(dto, "descriptors", offset).map(value => {
    const row = object(value);
    version(row);
    if (row.kind === "trace") {
      exact(row, ["schemaVersion", "kind", "trace_ref", "trace_id"]);
      return { schemaVersion: 1, kind: "trace", trace_ref: opaque(row.trace_ref), trace_id: text(row.trace_id) };
    }
    exact(row, ["schemaVersion", "kind", "parameter_ref", "parameter_id", "value_kind"]);
    if (row.kind !== "parameter" || (row.value_kind !== "text" && row.value_kind !== "integer")) invalid();
    return { schemaVersion: 1, kind: "parameter", parameter_ref: opaque(row.parameter_ref), parameter_id: text(row.parameter_id), value_kind: row.value_kind };
  });
  return { schemaVersion: 1, configuration_ref: configurationRef, offset, descriptors, next_offset: dto.next_offset === null ? null : unsigned(dto.next_offset) };
}

export type PlanDraft = { schemaVersion: 1; plan_ref: string; configuration_ref: string; mode: "local_only" | "full"; assigned_input_count: string };
export type InputPreviewDto = { schemaVersion: 1; file_size: string; sampled_bytes: string; lf: string; crlf: string; lone_cr: string; reached_eof: boolean };
export type InputChoice = { schemaVersion: 1; plan_ref: string; trace_ref: string; disposition: "selected" | "cancelled"; assigned_input_count: string; preview: InputPreviewDto | null };

function readPlanDraft(dto: ObjectDto): PlanDraft {
  exact(dto, ["schemaVersion", "plan_ref", "configuration_ref", "mode", "assigned_input_count"]);
  if (dto.mode !== "local_only" && dto.mode !== "full") invalid();
  return { schemaVersion: 1, plan_ref: opaque(dto.plan_ref), configuration_ref: opaque(dto.configuration_ref),
    mode: dto.mode, assigned_input_count: unsigned(dto.assigned_input_count) };
}

export async function planCreate(configurationRef: string, mode: "local_only" | "full", traceRef: string | null): Promise<PlanDraft> {
  opaque(configurationRef);
  if (mode === "local_only") opaque(traceRef);
  else if (mode !== "full" || traceRef !== null) invalid();
  const dto = await exchange("plan_create", { schemaVersion: 1, configuration_ref: configurationRef, mode, trace_ref: traceRef });
  const draft = readPlanDraft(dto);
  if (draft.configuration_ref !== configurationRef || draft.mode !== mode) invalid();
  return draft;
}

export async function planInputChoose(planRef: string, traceRef: string): Promise<InputChoice> {
  opaque(planRef); opaque(traceRef);
  const dto = await exchange("plan_input_choose", { schemaVersion: 1, plan_ref: planRef, trace_ref: traceRef });
  exact(dto, ["schemaVersion", "plan_ref", "trace_ref", "disposition", "assigned_input_count", "preview"]);
  if (dto.trace_ref !== traceRef || (dto.disposition !== "selected" && dto.disposition !== "cancelled")) invalid();
  let preview: InputPreviewDto | null = null;
  if (dto.disposition === "selected") {
    preview = readInputPreview(dto.preview);
    if (dto.plan_ref === planRef) invalid();
  } else if (dto.preview !== null || dto.plan_ref !== planRef) invalid();
  return { schemaVersion: 1, plan_ref: opaque(dto.plan_ref), trace_ref: traceRef, disposition: dto.disposition,
    assigned_input_count: unsigned(dto.assigned_input_count), preview };
}

/** Counters of a chosen input (plan and historical run); never bytes or path. */
function readInputPreview(value: unknown): InputPreviewDto {
  const raw = object(value); version(raw);
  exact(raw, ["schemaVersion", "file_size", "sampled_bytes", "lf", "crlf", "lone_cr", "reached_eof"]);
  if (typeof raw.reached_eof !== "boolean") invalid();
  return { schemaVersion: 1, file_size: unsigned(raw.file_size), sampled_bytes: unsigned(raw.sampled_bytes),
    lf: unsigned(raw.lf), crlf: unsigned(raw.crlf), lone_cr: unsigned(raw.lone_cr), reached_eof: raw.reached_eof };
}

/** Wire syntax of an integer parameter (FULL.md: exact text, parsed by Rust
 * as IntegerLiteral): optional minus and decimal digits. Range and allowed
 * values are checked by Rust only. */
export function integerText(text: string): boolean {
  return /^-?[0-9]+$/.test(text);
}

export async function planParameterSet(planRef: string, parameterRef: string, value: { kind: "text" | "integer"; text: string }): Promise<PlanDraft> {
  opaque(planRef); opaque(parameterRef);
  exact(object(value), ["kind", "text"]);
  if ((value.kind !== "text" && value.kind !== "integer") || typeof value.text !== "string") invalid();
  if (value.kind === "integer" && !integerText(value.text)) invalid();
  const dto = await exchange("plan_parameter_set", { schemaVersion: 1, plan_ref: planRef, parameter_ref: parameterRef,
    value: { schemaVersion: 1, kind: value.kind, text: value.text } });
  const draft = readPlanDraft(dto);
  if (draft.plan_ref === planRef) invalid();
  return draft;
}

export type PreparedPlan = { schemaVersion: 1; plan_ref: string; mode: "local_only" | "full"; ready: true; schema_hash: string; input_count: string; parameter_count: string; provenance: BundleProvenance };
export async function planPrepare(planRef: string): Promise<PreparedPlan> {
  opaque(planRef);
  const dto = await exchange("plan_prepare", { schemaVersion: 1, plan_ref: planRef });
  exact(dto, ["schemaVersion", "plan_ref", "mode", "ready", "schema_hash", "input_count", "parameter_count", "provenance"]);
  if (dto.plan_ref !== planRef || dto.ready !== true || (dto.mode !== "local_only" && dto.mode !== "full")) invalid();
  const hash = text(dto.schema_hash);
  if (!/^[0-9a-f]{64}$/.test(hash)) invalid();
  return { schemaVersion: 1, plan_ref: planRef, mode: dto.mode, ready: true, schema_hash: hash,
    input_count: unsigned(dto.input_count), parameter_count: unsigned(dto.parameter_count), provenance: provenance(dto.provenance) };
}

export type RunRef = { schemaVersion: 1; instance_id: string; run_id: string };
export type RunOutcome =
  | { schemaVersion: 1; kind: "validation"; status: "completed_valid" | "completed_invalid" | "cancelled"; completeness: "complete" | "partial"; truncated: boolean; report_available: boolean }
  | { schemaVersion: 1; kind: "technical_failure"; error: { schemaVersion: 1; category: "technical"; code: "IPC_TECHNICAL_FAILURE" } }
  | { schemaVersion: 1; kind: "not_started"; reason: "cancelled" };
export type RunSnapshot =
  | { schemaVersion: 1; state: "idle"; run: null; outcome: null }
  | { schemaVersion: 1; state: "preparing" | "running" | "cancelling" | "finalizing" | "terminal"; run: RunRef; plan_ref: string; mode: "local_only" | "full"; cancel_requested: boolean; outcome: RunOutcome | null };

function readRun(value: unknown): RunRef {
  const dto = object(value);
  version(dto); exact(dto, ["schemaVersion", "instance_id", "run_id"]);
  if (typeof dto.instance_id !== "string" || !/^[0-9a-f]{32}$/.test(dto.instance_id) || unsigned(dto.run_id) === "0") invalid();
  return { schemaVersion: 1, instance_id: dto.instance_id, run_id: unsigned(dto.run_id) };
}
function sameRun(left: RunRef, right: RunRef): boolean {
  return left.instance_id === right.instance_id && left.run_id === right.run_id;
}
function readOutcome(value: unknown): RunOutcome {
  const dto = object(value);
  version(dto);
  if (dto.kind === "not_started") {
    exact(dto, ["schemaVersion", "kind", "reason"]);
    if (dto.reason !== "cancelled") invalid();
    return { schemaVersion: 1, kind: "not_started", reason: "cancelled" };
  }
  if (dto.kind === "technical_failure") {
    exact(dto, ["schemaVersion", "kind", "error"]);
    const error = object(dto.error); version(error); exact(error, ["schemaVersion", "category", "code"]);
    if (error.category !== "technical" || error.code !== "IPC_TECHNICAL_FAILURE") invalid();
    return { schemaVersion: 1, kind: "technical_failure", error: { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" } };
  }
  exact(dto, ["schemaVersion", "kind", "status", "completeness", "truncated", "report_available"]);
  if (dto.kind !== "validation" || !(["completed_valid", "completed_invalid", "cancelled"] as unknown[]).includes(dto.status)
      || (dto.completeness !== "complete" && dto.completeness !== "partial") || typeof dto.truncated !== "boolean" || typeof dto.report_available !== "boolean") invalid();
  const partial = dto.status === "cancelled" || dto.truncated;
  if ((partial && dto.completeness !== "partial") || dto.report_available === partial) invalid();
  return { schemaVersion: 1, kind: "validation", status: dto.status as "completed_valid" | "completed_invalid" | "cancelled", completeness: dto.completeness, truncated: dto.truncated, report_available: dto.report_available };
}
export async function validationStart(planRef: string, mode: "local_only" | "full"): Promise<RunRef> {
  opaque(planRef);
  if (mode !== "local_only" && mode !== "full") invalid();
  return readRun(await exchange("validation_start", { schemaVersion: 1, plan_ref: planRef, mode }));
}
export async function validationState(run: RunRef | null = null): Promise<RunSnapshot> {
  if (run !== null) readRun(run);
  const dto = await exchange("validation_state", { schemaVersion: 1, run });
  if (dto.state === "idle") {
    exact(dto, ["schemaVersion", "state", "run", "outcome"]);
    if (run !== null || dto.run !== null || dto.outcome !== null) invalid();
    return { schemaVersion: 1, state: "idle", run: null, outcome: null };
  }
  exact(dto, ["schemaVersion", "state", "run", "plan_ref", "mode", "cancel_requested", "outcome"]);
  const current = readRun(dto.run);
  if (run !== null && !sameRun(run, current)) invalid();
  if (!(["preparing", "running", "cancelling", "finalizing", "terminal"] as unknown[]).includes(dto.state)
      || (dto.mode !== "local_only" && dto.mode !== "full") || typeof dto.cancel_requested !== "boolean") invalid();
  if ((dto.state === "terminal") !== (dto.outcome !== null)) invalid();
  const outcome = dto.outcome === null ? null : readOutcome(dto.outcome);
  if (outcome?.kind === "not_started" && !dto.cancel_requested) invalid();
  return { schemaVersion: 1, state: dto.state as Exclude<RunSnapshot["state"], "idle">, run: current,
    plan_ref: opaque(dto.plan_ref), mode: dto.mode, cancel_requested: dto.cancel_requested, outcome };
}
export async function validationAcknowledge(run: RunRef): Promise<void> {
  readRun(run);
  const dto = await exchange("validation_acknowledge", { schemaVersion: 1, run });
  exact(dto, ["schemaVersion", "run", "acknowledged"]);
  if (!sameRun(run, readRun(dto.run)) || dto.acknowledged !== true) invalid();
}

export type RunProgress = {
  schemaVersion: 1; run: RunRef; sequence: string;
  phase: "preflight" | "local_validation" | "cross_record_validation" | "finalizing_report" | null;
  trace_ref: string | null; trace_records: string; cross_records: string;
};
export async function validationProgress(run: RunRef): Promise<RunProgress> {
  readRun(run);
  const dto = await exchange("validation_progress", { schemaVersion: 1, run });
  exact(dto, ["schemaVersion", "run", "sequence", "phase", "trace_ref", "trace_records", "cross_records"]);
  if (!sameRun(run, readRun(dto.run)) || !([null, "preflight", "local_validation", "cross_record_validation", "finalizing_report"] as unknown[]).includes(dto.phase)) invalid();
  const trace = dto.trace_ref === null ? null : opaque(dto.trace_ref);
  const traceRecords = unsigned(dto.trace_records);
  if ((trace !== null && trace.length > 64) || (trace === null && traceRecords !== "0")
      || (dto.phase === "cross_record_validation" && trace !== null)) invalid();
  return { schemaVersion: 1, run, sequence: unsigned(dto.sequence), phase: dto.phase as RunProgress["phase"],
    trace_ref: trace, trace_records: traceRecords, cross_records: unsigned(dto.cross_records) };
}
// Pure consumer rule: a terminal run cannot reopen after a late progress reply.
export function acceptRunProgress(sample: RunProgress, run: RunRef, previousSequence: string | null, terminalSeen: boolean): boolean {
  return !terminalSeen && sameRun(sample.run, run)
    && (previousSequence === null || BigInt(sample.sequence) > BigInt(previousSequence));
}
// D09 soft resource budget (T-MIG-P5-05, additive IPC v1 extension). Rust
// reads the configuration, runs the preflight and owns the decision; the
// renderer only shows the counters and returns the one-time handle.
export type BudgetConfigState = { schemaVersion: 1; state: "unconfigured" | "invalid" | "configured"; input_bytes: string | null; reference_bytes: string | null };
export type BudgetAudit = {
  schemaVersion: 1; input_bytes: string; reference_bytes: string; missing_reference_files: string;
  input_budget: string | null; reference_budget: string | null; input_budget_exceeded: boolean; reference_budget_exceeded: boolean;
};
export type BudgetGate = {
  schemaVersion: 1; run: RunRef;
  state: "unconfigured" | "checking" | "within_budget" | "confirmation_required" | "proceeded" | "declined" | "not_completed";
  audit: BudgetAudit | null; confirmation_ref: string | null;
};
function threshold(value: unknown): string | null {
  return nullable(value, item => { const result = unsigned(item); if (result === "0") invalid(); return result; });
}
export async function resourceBudgetState(): Promise<BudgetConfigState> {
  const dto = await exchange("resource_budget_state", { schemaVersion: 1 });
  exact(dto, ["schemaVersion", "state", "input_bytes", "reference_bytes"]);
  const state = oneOf(dto.state, ["unconfigured", "invalid", "configured"] as const);
  const input = threshold(dto.input_bytes), reference = threshold(dto.reference_bytes);
  if (state !== "configured" && (input !== null || reference !== null)) invalid();
  return { schemaVersion: 1, state, input_bytes: input, reference_bytes: reference };
}
function readAudit(value: unknown): BudgetAudit {
  const dto = versioned(value, ["schemaVersion", "input_bytes", "reference_bytes", "missing_reference_files", "input_budget", "reference_budget", "input_budget_exceeded", "reference_budget_exceeded"]);
  const audit = { schemaVersion: 1 as const, input_bytes: unsigned(dto.input_bytes), reference_bytes: unsigned(dto.reference_bytes),
    missing_reference_files: unsigned(dto.missing_reference_files), input_budget: threshold(dto.input_budget), reference_budget: threshold(dto.reference_budget),
    input_budget_exceeded: dto.input_budget_exceeded, reference_budget_exceeded: dto.reference_budget_exceeded };
  // Flags must agree with the counters Rust sent: never a warning without a crossed threshold.
  const over = (bytes: string, limit: string | null) => limit !== null && BigInt(bytes) > BigInt(limit);
  if (audit.input_budget_exceeded !== over(audit.input_bytes, audit.input_budget)
      || audit.reference_budget_exceeded !== over(audit.reference_bytes, audit.reference_budget)) invalid();
  return audit as BudgetAudit;
}
export async function validationBudget(run: RunRef): Promise<BudgetGate> {
  readRun(run);
  const dto = await exchange("validation_budget", { schemaVersion: 1, run });
  exact(dto, ["schemaVersion", "run", "state", "audit", "confirmation_ref"]);
  if (!sameRun(run, readRun(dto.run))) invalid();
  const state = oneOf(dto.state, ["unconfigured", "checking", "within_budget", "confirmation_required", "proceeded", "declined", "not_completed"] as const);
  const audit = nullable(dto.audit, readAudit);
  const withAudit = state === "within_budget" || state === "confirmation_required" || state === "proceeded" || state === "declined";
  if (withAudit !== (audit !== null)) invalid();
  const exceeded = audit !== null && (audit.input_budget_exceeded || audit.reference_budget_exceeded);
  if ((state === "within_budget" && exceeded) || ((state === "confirmation_required" || state === "proceeded") && !exceeded)) invalid();
  const handle = nullable(dto.confirmation_ref, opaque);
  if ((state === "confirmation_required") !== (handle !== null)) invalid();
  return { schemaVersion: 1, run, state, audit, confirmation_ref: handle };
}
export async function validationBudgetDecide(run: RunRef, confirmationRef: string, decision: "proceed" | "cancel"): Promise<"proceeding" | "cancelled"> {
  readRun(run); opaque(confirmationRef); oneOf(decision, ["proceed", "cancel"] as const);
  const dto = await exchange("validation_budget_decide", { schemaVersion: 1, run, confirmation_ref: confirmationRef, decision });
  exact(dto, ["schemaVersion", "run", "disposition"]);
  if (!sameRun(run, readRun(dto.run))) invalid();
  const disposition = oneOf(dto.disposition, ["proceeding", "cancelled"] as const);
  if ((decision === "proceed") !== (disposition === "proceeding")) invalid();
  return disposition;
}
export async function validationCancel(run: RunRef): Promise<"requested" | "already_requested" | "too_late" | "already_terminal"> {
  readRun(run);
  const dto = await exchange("validation_cancel", { schemaVersion: 1, run });
  exact(dto, ["schemaVersion", "run", "disposition"]);
  if (!sameRun(run, readRun(dto.run))) invalid();
  return oneOf(dto.disposition, ["requested", "already_requested", "too_late", "already_terminal"] as const);
}

// Results browsing (T-MIG-P4-08). Filtering, ordering and paging run in Rust;
// this client only sends exact DTOs and checks that each bounded page is
// internally consistent. It never receives or rebuilds an index or dataset.
export const DEFAULT_PAGE_ROWS = 64;
export const MAX_PAGE_ROWS = 128;
const PREVIEW_BYTES = 256;
export type ResultsFilter = {
  schemaVersion: 1; code?: string; field?: string; record?: string; fiscal_code?: string;
  line?: string | null; trace_ref?: string | null;
};
export type QueryStatus = {
  schemaVersion: 1; run: RunRef; query_ref: string; state: "building" | "ready" | "failed";
  total_matches: string | null; total_diagnostics: string | null;
};
export type Preview = { schemaVersion: 1; text: string; complete: boolean };
/** Row DTO. Since T-MIG-P6-01 (author decision, PAGING.md amendment of 24
 * Nov 2026) it also carries the reason: message, expected text and the
 * displayed value found, each a preview of at most ROW_TEXT_BYTES. */
export type ResultRow = {
  schemaVersion: 1; diagnostic_ref: string; ordinal: string; line: string; trace_ref: string;
  code: Preview; field: Preview | null; message: Preview; expected: Preview | null; actual: Preview | null;
};
export const ROW_TEXT_BYTES = 128;
export type ResultsPage = {
  schemaVersion: 1; query_ref: string; run: RunRef; page_generation: string; offset: string;
  rows: ResultRow[]; next_offset: string; has_more: boolean; total_matches: string; total_diagnostics: string;
};

function identifier(value: unknown): string {
  const result = opaque(value);
  if (result.length > 64) invalid();
  return result;
}
function readFilter(filters: ResultsFilter): ResultsFilter {
  const dto = object(filters);
  version(dto);
  if (!Object.keys(dto).every(key => ["schemaVersion", "code", "field", "record", "fiscal_code", "line", "trace_ref"].includes(key))) invalid();
  for (const key of ["code", "field", "record", "fiscal_code"]) if (Object.hasOwn(dto, key) && typeof dto[key] !== "string") invalid();
  if (Object.hasOwn(dto, "line") && dto.line !== null && (typeof dto.line !== "string" || !/^[0-9]*$/.test(dto.line))) invalid();
  if (Object.hasOwn(dto, "trace_ref") && dto.trace_ref !== null) identifier(dto.trace_ref);
  return filters;
}
function readStatus(dto: ObjectDto, queryRef: string | null, run: RunRef | null): QueryStatus {
  exact(dto, ["schemaVersion", "run", "query_ref", "state", "total_matches", "total_diagnostics"]);
  const current = readRun(dto.run);
  const reference = identifier(dto.query_ref);
  if ((run !== null && !sameRun(run, current)) || (queryRef !== null && queryRef !== reference)
      || !(["building", "ready", "failed"] as unknown[]).includes(dto.state)) invalid();
  if (dto.state !== "ready") {
    if (dto.total_matches !== null || dto.total_diagnostics !== null) invalid();
    return { schemaVersion: 1, run: current, query_ref: reference, state: dto.state as "building" | "failed", total_matches: null, total_diagnostics: null };
  }
  const matches = unsigned(dto.total_matches);
  const total = unsigned(dto.total_diagnostics);
  if (BigInt(matches) > BigInt(total)) invalid();
  return { schemaVersion: 1, run: current, query_ref: reference, state: "ready", total_matches: matches, total_diagnostics: total };
}
function readPreview(value: unknown, limit = PREVIEW_BYTES): Preview {
  const dto = object(value);
  version(dto); exact(dto, ["schemaVersion", "text", "complete"]);
  if (typeof dto.text !== "string" || typeof dto.complete !== "boolean"
      || new TextEncoder().encode(dto.text).byteLength > limit) invalid();
  return { schemaVersion: 1, text: dto.text, complete: dto.complete };
}
export async function resultsQuery(run: RunRef, filters: ResultsFilter): Promise<QueryStatus> {
  readRun(run); readFilter(filters);
  const status = readStatus(await exchange("results_query", { schemaVersion: 1, run, filters }), null, run);
  if (status.state === "failed") invalid();
  return status;
}
export async function resultsQueryState(queryRef: string): Promise<QueryStatus> {
  identifier(queryRef);
  return readStatus(await exchange("results_query_state", { schemaVersion: 1, query_ref: queryRef }), queryRef, null);
}
export async function resultsPage(queryRef: string, offset = "0", limit = DEFAULT_PAGE_ROWS): Promise<ResultsPage> {
  identifier(queryRef); unsigned(offset);
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX_PAGE_ROWS) invalid();
  const dto = await exchange("results_page", { schemaVersion: 1, query_ref: queryRef, offset, limit });
  exact(dto, ["schemaVersion", "query_ref", "run", "page_generation", "offset", "rows", "next_offset", "has_more", "total_matches", "total_diagnostics"]);
  if (dto.query_ref !== queryRef || dto.offset !== offset || !Array.isArray(dto.rows) || dto.rows.length > limit || typeof dto.has_more !== "boolean") invalid();
  const start = BigInt(offset);
  const rows = dto.rows.map((value, index): ResultRow => {
    const row = object(value);
    version(row); exact(row, ["schemaVersion", "diagnostic_ref", "ordinal", "line", "trace_ref", "code", "field", "message", "expected", "actual"]);
    const ordinal = unsigned(row.ordinal);
    const line = unsigned(row.line);
    if (BigInt(ordinal) !== start + BigInt(index) || line === "0") invalid();
    return { schemaVersion: 1, diagnostic_ref: identifier(row.diagnostic_ref), ordinal, line,
      trace_ref: identifier(row.trace_ref), code: readPreview(row.code), field: row.field === null ? null : readPreview(row.field),
      message: readPreview(row.message, ROW_TEXT_BYTES),
      expected: row.expected === null ? null : readPreview(row.expected, ROW_TEXT_BYTES),
      actual: row.actual === null ? null : readPreview(row.actual, ROW_TEXT_BYTES) };
  });
  const next = unsigned(dto.next_offset);
  const matches = unsigned(dto.total_matches);
  const total = unsigned(dto.total_diagnostics);
  if (BigInt(next) !== start + BigInt(rows.length) || BigInt(next) > BigInt(matches)
      || BigInt(matches) > BigInt(total) || dto.has_more !== BigInt(next) < BigInt(matches)) invalid();
  return { schemaVersion: 1, query_ref: queryRef, run: readRun(dto.run), page_generation: unsigned(dto.page_generation),
    offset, rows, next_offset: next, has_more: dto.has_more, total_matches: matches, total_diagnostics: total };
}

// Report overview for the results charts (T-MIG-P6-01). Counts come from the
// verified Rust summary and publication index; this client only checks that
// they are canonical and consistent and never derives counts from rows.
export type CodeCount = { schemaVersion: 1; code: Preview; count: string };
export type TraceCount = { schemaVersion: 1; trace_ref: string; trace: Preview; count: string };
export type ResultsOverview = {
  schemaVersion: 1; run: RunRef; records_processed: string; valid_records: string; invalid_records: string;
  total_errors: string; by_code: CodeCount[]; by_trace: TraceCount[];
};
export async function resultsOverview(run: RunRef): Promise<ResultsOverview> {
  readRun(run);
  const dto = await exchange("results_overview", { schemaVersion: 1, run });
  exact(dto, ["schemaVersion", "run", "records_processed", "valid_records", "invalid_records", "total_errors", "by_code", "by_trace"]);
  const current = readRun(dto.run);
  if (!sameRun(run, current) || !Array.isArray(dto.by_code) || !Array.isArray(dto.by_trace)) invalid();
  const processed = unsigned(dto.records_processed), valid = unsigned(dto.valid_records);
  const invalidRecords = unsigned(dto.invalid_records), total = unsigned(dto.total_errors);
  if (BigInt(valid) + BigInt(invalidRecords) > BigInt(processed)) invalid();
  const byCode = dto.by_code.map((value): CodeCount => {
    const entry = object(value);
    version(entry); exact(entry, ["schemaVersion", "code", "count"]);
    return { schemaVersion: 1, code: readPreview(entry.code), count: unsigned(entry.count) };
  });
  const byTrace = dto.by_trace.map((value): TraceCount => {
    const entry = object(value);
    version(entry); exact(entry, ["schemaVersion", "trace_ref", "trace", "count"]);
    return { schemaVersion: 1, trace_ref: identifier(entry.trace_ref), trace: readPreview(entry.trace), count: unsigned(entry.count) };
  });
  const sum = (items: { count: string }[]) => items.reduce((acc, item) => acc + BigInt(item.count), 0n);
  if (sum(byCode) !== BigInt(total) || sum(byTrace) !== BigInt(total)
      || new Set(byTrace.map(item => item.trace_ref)).size !== byTrace.length) invalid();
  return { schemaVersion: 1, run: current, records_processed: processed, valid_records: valid, invalid_records: invalidRecords,
    total_errors: total, by_code: byCode, by_trace: byTrace };
}

// Selected diagnostic detail (T-MIG-P4-09). Rust resolves the reference, pins
// one diagnostic and exposes texts only as previews or bounded chunks; this
// client keeps at most the current chunk and never rebuilds a report, schema
// or domain. Counters and offsets stay decimal strings (no Number casts).
export const MAX_TEXT_BYTES = 16_384;
export const MAX_DETAIL_ENTRIES = 64;
export type DetailComponent = {
  schemaVersion: 1; component_ref: string;
  kind: "code" | "message" | "expected" | "field_name" | "guide" | "actual" | "sioc_record_id" | "fiscal_code" | "episode_id";
  preview: Preview;
};
export type DomainSourceKind = "allowed_values" | "range" | "fallback" | "reference" | "regex" | "non_enumerable";
// `condition` is the native guard of a conditional source (readable in full
// through resultsText); null for unconditional sources, or when the guard has
// no textual rendering, in which case `conditional` still says it applies
// only under that rule.
export type DomainSource = {
  schemaVersion: 1; source_ref: string; kind: DomainSourceKind; conditional: boolean; rule: Preview | null;
  condition: { schemaVersion: 1; component_ref: string; preview: Preview } | null;
  dataset: { schemaVersion: 1; id: Preview; version: Preview } | null; comparison: Preview;
};
export type SourcesPage = { schemaVersion: 1; selection_ref: string; offset: string; sources: DomainSource[]; next_offset: string; has_more: boolean };
export type SelectedDiagnostic = {
  schemaVersion: 1; selection_ref: string; query_ref: string; diagnostic_ref: string; run: RunRef;
  line: string; trace_ref: string;
  field_position: { schemaVersion: 1; start: string; end: string; units: "one_based_inclusive_bytes" } | null;
  actual_visibility: "available" | "not_present" | "local_report_only_record_scope";
  components: DetailComponent[]; source_count: string;
};
export type TextChunk = { schemaVersion: 1; offset: string; text: string; next_offset: string; has_more: boolean };
export type ContextEntry = {
  schemaVersion: 1; trace: Preview; field: Preview; component_ref: string | null; value: Preview | null;
  visibility: "available" | "local_report_only_record_scope";
};
export type ContextPage = { schemaVersion: 1; selection_ref: string; offset: string; entries: ContextEntry[]; next_offset: string; has_more: boolean };
export type DomainStatus = "available" | "available_empty" | "degraded" | "unavailable" | "not_captured" | "unsupported" | "cancelled" | "not_enumerable";
export type DomainPage = {
  schemaVersion: 1; kind: DomainSourceKind; conditional: boolean; expected_sha256: string | null; actual_sha256: string | null;
  status: DomainStatus; entries: { schemaVersion: 1; component_ref: string; preview: Preview }[] | null; next_cursor: string | null;
};
export type DomainAnswer =
  | { schemaVersion: 1; selection_ref: string; source_ref: string; state: "loading"; read_ref: string; domain: null }
  | { schemaVersion: 1; selection_ref: string; source_ref: string; state: "ready"; read_ref: null; domain: DomainPage };

function oneOf<T extends string>(value: unknown, values: readonly T[]): T {
  if (typeof value !== "string" || !(values as readonly string[]).includes(value)) invalid();
  return value as T;
}
function nullable<T>(value: unknown, read: (value: unknown) => T): T | null {
  return value === null ? null : read(value);
}
function sha256(value: unknown): string {
  if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) invalid();
  return value;
}
function versioned(value: unknown, keys: string[], expected: 1 | 2 = 1): ObjectDto {
  const dto = object(value);
  version(dto, expected); exact(dto, keys);
  return dto;
}
function readSource(value: unknown): DomainSource {
  const dto = versioned(value, ["schemaVersion", "source_ref", "kind", "conditional", "rule", "condition", "dataset", "comparison"]);
  if (typeof dto.conditional !== "boolean" || (dto.conditional !== (dto.rule !== null))
      || (!dto.conditional && dto.condition !== null)) invalid();
  const condition = nullable(dto.condition, item => {
    const guard = versioned(item, ["schemaVersion", "component_ref", "preview"]);
    return { schemaVersion: 1 as const, component_ref: identifier(guard.component_ref), preview: readPreview(guard.preview) };
  });
  const dataset = nullable(dto.dataset, item => {
    const key = versioned(item, ["schemaVersion", "id", "version"]);
    return { schemaVersion: 1 as const, id: readPreview(key.id), version: readPreview(key.version) };
  });
  const kind = oneOf(dto.kind, ["allowed_values", "range", "fallback", "reference", "regex", "non_enumerable"] as const);
  if ((kind === "reference") !== (dataset !== null)) invalid();
  return { schemaVersion: 1, source_ref: identifier(dto.source_ref), kind, conditional: dto.conditional,
    rule: nullable(dto.rule, readPreview), condition, dataset, comparison: readPreview(dto.comparison) };
}
export async function resultsSelect(queryRef: string, diagnosticRef: string): Promise<SelectedDiagnostic> {
  identifier(queryRef); identifier(diagnosticRef);
  const dto = await exchange("results_select", { schemaVersion: 1, query_ref: queryRef, diagnostic_ref: diagnosticRef });
  exact(dto, ["schemaVersion", "selection_ref", "query_ref", "diagnostic_ref", "run", "line", "trace_ref", "field_position", "actual_visibility", "components", "source_count"]);
  if (dto.query_ref !== queryRef || dto.diagnostic_ref !== diagnosticRef || !Array.isArray(dto.components)) invalid();
  const sourceCount = unsigned(dto.source_count);
  const line = unsigned(dto.line);
  if (line === "0") invalid();
  const position = nullable(dto.field_position, value => {
    const range = versioned(value, ["schemaVersion", "start", "end", "units"]);
    const start = unsigned(range.start), end = unsigned(range.end);
    if (start === "0" || BigInt(end) < BigInt(start) || range.units !== "one_based_inclusive_bytes") invalid();
    return { schemaVersion: 1 as const, start, end, units: "one_based_inclusive_bytes" as const };
  });
  const seen = new Set<string>();
  const components = dto.components.map((value): DetailComponent => {
    const item = versioned(value, ["schemaVersion", "component_ref", "kind", "preview"]);
    const kind = oneOf(item.kind, ["code", "message", "expected", "field_name", "guide", "actual", "sioc_record_id", "fiscal_code", "episode_id"] as const);
    if (seen.has(kind)) invalid();
    seen.add(kind);
    return { schemaVersion: 1, component_ref: identifier(item.component_ref), kind, preview: readPreview(item.preview) };
  });
  const visibility = oneOf(dto.actual_visibility, ["available", "not_present", "local_report_only_record_scope"] as const);
  if (!seen.has("code") || !seen.has("message") || seen.has("actual") !== (visibility === "available")) invalid();
  return { schemaVersion: 1, selection_ref: identifier(dto.selection_ref), query_ref: queryRef, diagnostic_ref: diagnosticRef,
    run: readRun(dto.run), line, trace_ref: identifier(dto.trace_ref), field_position: position, actual_visibility: visibility,
    components, source_count: sourceCount };
}
// Domain sources are listed in pages of at most 64: their number never
// limits opening a diagnostic, and no complete list is kept by the client.
export async function resultsSources(selectionRef: string, offset = "0", limit = MAX_DETAIL_ENTRIES): Promise<SourcesPage> {
  identifier(selectionRef); unsigned(offset);
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX_DETAIL_ENTRIES) invalid();
  const dto = await exchange("results_sources", { schemaVersion: 1, selection_ref: selectionRef, offset, limit });
  exact(dto, ["schemaVersion", "selection_ref", "offset", "sources", "next_offset", "has_more"]);
  if (dto.selection_ref !== selectionRef || dto.offset !== offset || !Array.isArray(dto.sources)
      || dto.sources.length > limit || typeof dto.has_more !== "boolean") invalid();
  const sources = dto.sources.map(readSource);
  const next = unsigned(dto.next_offset);
  if (BigInt(next) !== BigInt(offset) + BigInt(sources.length) || (sources.length === 0 && dto.has_more)) invalid();
  return { schemaVersion: 1, selection_ref: selectionRef, offset, sources, next_offset: next, has_more: dto.has_more };
}
export async function resultsText(selectionRef: string, componentRef: string, offset = "0", limit = MAX_TEXT_BYTES): Promise<TextChunk> {
  identifier(selectionRef); identifier(componentRef); unsigned(offset);
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX_TEXT_BYTES) invalid();
  const dto = await exchange("results_text", { schemaVersion: 1, selection_ref: selectionRef, component_ref: componentRef, offset, limit });
  exact(dto, ["schemaVersion", "offset", "text", "next_offset", "has_more"]);
  if (dto.offset !== offset || typeof dto.text !== "string" || typeof dto.has_more !== "boolean") invalid();
  const size = new TextEncoder().encode(dto.text).byteLength;
  const next = unsigned(dto.next_offset);
  if (size > limit || BigInt(next) !== BigInt(offset) + BigInt(size) || (size === 0 && dto.has_more)) invalid();
  return { schemaVersion: 1, offset, text: dto.text, next_offset: next, has_more: dto.has_more };
}
export async function resultsContext(selectionRef: string, offset = "0", limit = MAX_DETAIL_ENTRIES): Promise<ContextPage> {
  identifier(selectionRef); unsigned(offset);
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX_DETAIL_ENTRIES) invalid();
  const dto = await exchange("results_context", { schemaVersion: 1, selection_ref: selectionRef, offset, limit });
  exact(dto, ["schemaVersion", "selection_ref", "offset", "entries", "next_offset", "has_more"]);
  if (dto.selection_ref !== selectionRef || dto.offset !== offset || !Array.isArray(dto.entries)
      || dto.entries.length > limit || typeof dto.has_more !== "boolean") invalid();
  const entries = dto.entries.map((value): ContextEntry => {
    const item = versioned(value, ["schemaVersion", "trace", "field", "component_ref", "value", "visibility"]);
    const visibility = oneOf(item.visibility, ["available", "local_report_only_record_scope"] as const);
    const available = visibility === "available";
    if ((item.component_ref !== null) !== available || (item.value !== null) !== available) invalid();
    return { schemaVersion: 1, trace: readPreview(item.trace), field: readPreview(item.field),
      component_ref: nullable(item.component_ref, identifier), value: nullable(item.value, readPreview), visibility };
  });
  const next = unsigned(dto.next_offset);
  if (BigInt(next) !== BigInt(offset) + BigInt(entries.length) || (entries.length === 0 && dto.has_more)) invalid();
  return { schemaVersion: 1, selection_ref: selectionRef, offset, entries, next_offset: next, has_more: dto.has_more };
}
function readDomain(value: unknown): DomainPage {
  const dto = versioned(value, ["schemaVersion", "kind", "conditional", "expected_sha256", "actual_sha256", "status", "entries", "next_cursor"]);
  const status = oneOf(dto.status, ["available", "available_empty", "degraded", "unavailable", "not_captured", "unsupported", "cancelled", "not_enumerable"] as const);
  if (typeof dto.conditional !== "boolean") invalid();
  const listed = status === "available" || status === "available_empty";
  if ((dto.entries !== null) !== listed || (!listed && dto.next_cursor !== null)) invalid();
  const entries = dto.entries === null ? null : (() => {
    if (!Array.isArray(dto.entries) || dto.entries.length > MAX_DETAIL_ENTRIES
        || (dto.entries.length === 0) !== (status === "available_empty")) invalid();
    return dto.entries.map(item => {
      const entry = versioned(item, ["schemaVersion", "component_ref", "preview"]);
      return { schemaVersion: 1 as const, component_ref: identifier(entry.component_ref), preview: readPreview(entry.preview) };
    });
  })();
  const cursor = nullable(dto.next_cursor, identifier);
  if (cursor !== null && entries !== null && entries.length === 0) invalid();
  return { schemaVersion: 1, kind: oneOf(dto.kind, ["allowed_values", "range", "fallback", "reference", "regex", "non_enumerable"] as const),
    conditional: dto.conditional, expected_sha256: nullable(dto.expected_sha256, sha256), actual_sha256: nullable(dto.actual_sha256, sha256),
    status, entries, next_cursor: cursor };
}
function readDomainAnswer(dto: ObjectDto, selectionRef: string, sourceRef: string | null): DomainAnswer {
  exact(dto, ["schemaVersion", "selection_ref", "source_ref", "state", "read_ref", "domain"]);
  const source = identifier(dto.source_ref);
  if (dto.selection_ref !== selectionRef || (sourceRef !== null && source !== sourceRef)) invalid();
  if (dto.state === "loading") {
    if (dto.domain !== null) invalid();
    return { schemaVersion: 1, selection_ref: selectionRef, source_ref: source, state: "loading", read_ref: identifier(dto.read_ref), domain: null };
  }
  if (dto.state !== "ready" || dto.read_ref !== null) invalid();
  return { schemaVersion: 1, selection_ref: selectionRef, source_ref: source, state: "ready", read_ref: null, domain: readDomain(dto.domain) };
}
export async function resultsDomain(selectionRef: string, sourceRef: string, cursorRef: string | null = null): Promise<DomainAnswer> {
  identifier(selectionRef); identifier(sourceRef);
  if (cursorRef !== null) identifier(cursorRef);
  const dto = await exchange("results_domain", { schemaVersion: 1, selection_ref: selectionRef, source_ref: sourceRef, cursor_ref: cursorRef });
  return readDomainAnswer(dto, selectionRef, sourceRef);
}
export async function resultsDomainState(selectionRef: string, readRef: string): Promise<DomainAnswer> {
  identifier(selectionRef); identifier(readRef);
  const dto = await exchange("results_domain_state", { schemaVersion: 1, selection_ref: selectionRef, read_ref: readRef });
  const answer = readDomainAnswer(dto, selectionRef, null);
  if (answer.state === "loading" && answer.read_ref !== readRef) invalid();
  return answer;
}

// Report provenance and native export (T-MIG-P4-10). The renderer sends only
// opaque handles and a format: the save dialog, the destination warning and
// the overwrite confirmation are native, and no path, file name or report
// content ever reaches this client.
export type ExportFormat = "jsonl" | "csv" | "xlsx";
export type ReportAbout = {
  schemaVersion: 1; report_ref: string; run: RunRef; app_version: string; validator_version: Preview;
  flow_id: Preview; schema_version: Preview; schema_hash: Preview; mode: "local_only" | "full";
  status: "completed_valid" | "completed_invalid" | "cancelled"; completeness: "complete" | "partial";
  truncated: boolean; exportable: boolean; trace_count: string; reference_dataset_count: string;
  bundle: BundleProvenance;
};
export type DestinationCounts = { schemaVersion: 1; local_files: string; remote_files: string; undetermined_files: string; warning_acknowledged: boolean };
export type ExportPlan =
  | { schemaVersion: 1; state: "ready"; export_ref: string; report_ref: string; run: RunRef; format: ExportFormat; destination: DestinationCounts }
  | { schemaVersion: 1; state: "cancelled"; reason: "native_selection_cancelled" | "native_confirmation_declined" }
  | { schemaVersion: 1; state: "rejected"; reason: "destination_not_allowed" };
export type ExportResult =
  | { schemaVersion: 1 | 2; export_ref: string; state: "writing" }
  | { schemaVersion: 2; export_ref: string; report_ref: string; run: RunRef; format: ExportFormat;
      state: "succeeded" | "failed" | "cancelled";
      /** null: the worker ended without a receipt, so what it published is not known (T-UR-114). */
      published_roles: ("report" | "summary")[] | null;
      cleanup_failed: boolean; durability_confirmed: boolean; destination: DestinationCounts;
      error: { schemaVersion: 1; category: "technical"; code: "IPC_TECHNICAL_FAILURE" } | null };

function readCounts(value: unknown): DestinationCounts {
  const dto = versioned(value, ["schemaVersion", "local_files", "remote_files", "undetermined_files", "warning_acknowledged"]);
  const local = unsigned(dto.local_files), remote = unsigned(dto.remote_files), undetermined = unsigned(dto.undetermined_files);
  // Exactly the report file and its summary sidecar are classified.
  if (BigInt(local) + BigInt(remote) + BigInt(undetermined) !== 2n || typeof dto.warning_acknowledged !== "boolean"
      || (dto.warning_acknowledged && remote === "0" && undetermined === "0")) invalid();
  return { schemaVersion: 1, local_files: local, remote_files: remote, undetermined_files: undetermined, warning_acknowledged: dto.warning_acknowledged };
}
function readProvenance(value: unknown): BundleProvenance {
  const dto = versioned(value, ["schemaVersion", "bundle_source", "bundle_version", "bundle_manifest_status"]);
  const source = oneOf(dto.bundle_source, ["embedded", "external"] as const);
  const manifest = oneOf(dto.bundle_manifest_status, ["present", "absent"] as const);
  if (dto.bundle_version !== null && typeof dto.bundle_version !== "string") invalid();
  return { schemaVersion: 1, bundle_source: source, bundle_version: dto.bundle_version as string | null, bundle_manifest_status: manifest };
}
export async function reportAbout(run: RunRef): Promise<ReportAbout> {
  readRun(run);
  const dto = await exchange("report_about", { schemaVersion: 1, run });
  exact(dto, ["schemaVersion", "report_ref", "run", "app_version", "validator_version", "flow_id", "schema_version", "schema_hash", "mode", "status", "completeness", "truncated", "exportable", "trace_count", "reference_dataset_count", "bundle"]);
  const current = readRun(dto.run);
  if (!sameRun(run, current) || typeof dto.app_version !== "string" || !/^[A-Za-z0-9.+-]{1,64}$/.test(dto.app_version)
      || typeof dto.truncated !== "boolean" || typeof dto.exportable !== "boolean") invalid();
  const status = oneOf(dto.status, ["completed_valid", "completed_invalid", "cancelled"] as const);
  const traces = unsigned(dto.trace_count);
  if (traces === "0" || (dto.exportable && (status === "cancelled" || dto.truncated))) invalid();
  return { schemaVersion: 1, report_ref: identifier(dto.report_ref), run: current, app_version: dto.app_version,
    validator_version: readPreview(dto.validator_version), flow_id: readPreview(dto.flow_id), schema_version: readPreview(dto.schema_version),
    schema_hash: readPreview(dto.schema_hash), mode: oneOf(dto.mode, ["local_only", "full"] as const), status,
    completeness: oneOf(dto.completeness, ["complete", "partial"] as const), truncated: dto.truncated, exportable: dto.exportable,
    trace_count: traces, reference_dataset_count: unsigned(dto.reference_dataset_count), bundle: readProvenance(dto.bundle) };
}
// Controls of a Full report (FULL.md, T-UR-115): one page of at most 64 from
// the handle of the report. Counts are Rust's; the client checks only that
// they add up and never derives an outcome from them.
const UNKNOWN_CONTROL = ["field_unavailable", "related_record_missing", "trace_input_unavailable", "ambiguous_join",
  "incomplete_related_context", "invalid_field_value", "reference_provisional", "reference_inconclusive"] as const;
export type ControlCause = {
  schemaVersion: 1; result: "unknown" | "not_applicable"; reason: typeof UNKNOWN_CONTROL[number] | null;
  relation: Preview | null; code: Preview | null; message: Preview | null; evaluations: string;
};
export type FullControl = {
  schemaVersion: 1; trace: Preview; rule: Preview; evaluations: string; satisfied: string; violations: string;
  not_applicable: string; unknown: string; skipped: string; causes: ControlCause[]; cause_count: string;
};
export type ControlsPage = {
  schemaVersion: 1; report_ref: string; run: RunRef; offset: string; controls: FullControl[];
  next_offset: string; has_more: boolean; total: string;
};
export async function reportControls(reportRef: string, offset = "0", limit = MAX_DETAIL_ENTRIES): Promise<ControlsPage> {
  identifier(reportRef); unsigned(offset);
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX_DETAIL_ENTRIES) invalid();
  const dto = await exchange("report_controls", { schemaVersion: 1, report_ref: reportRef, offset, limit });
  exact(dto, ["schemaVersion", "report_ref", "run", "offset", "controls", "next_offset", "has_more", "total"]);
  if (dto.report_ref !== reportRef || dto.offset !== offset || !Array.isArray(dto.controls) || dto.controls.length > limit) invalid();
  const controls = dto.controls.map((value): FullControl => {
    const item = versioned(value, ["schemaVersion", "trace", "rule", "evaluations", "satisfied", "violations", "not_applicable", "unknown", "skipped", "causes", "cause_count"]);
    if (!Array.isArray(item.causes)) invalid();
    const causes = item.causes.map((value): ControlCause => {
      const cause = versioned(value, ["schemaVersion", "result", "reason", "relation", "code", "message", "evaluations"]);
      const result = oneOf(cause.result, ["unknown", "not_applicable"] as const);
      if ((cause.reason !== null) !== (result === "unknown")) invalid();
      return { schemaVersion: 1, result, reason: cause.reason === null ? null : oneOf(cause.reason, UNKNOWN_CONTROL),
        relation: nullable(cause.relation, readPreview), code: nullable(cause.code, readPreview),
        message: nullable(cause.message, readPreview), evaluations: unsigned(cause.evaluations) };
    });
    const [evaluations, satisfied, violations, notApplicable, unknown] =
      [item.evaluations, item.satisfied, item.violations, item.not_applicable, item.unknown].map(unsigned) as [string, string, string, string, string];
    if (BigInt(evaluations) !== BigInt(satisfied) + BigInt(violations) + BigInt(notApplicable) + BigInt(unknown)
        || BigInt(unsigned(item.cause_count)) < BigInt(causes.length)) invalid();
    return { schemaVersion: 1, trace: readPreview(item.trace), rule: readPreview(item.rule), evaluations, satisfied, violations,
      not_applicable: notApplicable, unknown, skipped: unsigned(item.skipped), causes, cause_count: unsigned(item.cause_count) };
  });
  const next = unsigned(dto.next_offset), total = unsigned(dto.total);
  if (BigInt(next) !== BigInt(offset) + BigInt(controls.length) || dto.has_more !== BigInt(next) < BigInt(total)
      || (controls.length === 0 && dto.has_more)) invalid();
  return { schemaVersion: 1, report_ref: reportRef, run: readRun(dto.run), offset, controls, next_offset: next, has_more: dto.has_more as boolean, total };
}
export async function exportPrepare(reportRef: string, format: ExportFormat): Promise<ExportPlan> {
  identifier(reportRef); oneOf(format, ["jsonl", "csv", "xlsx"] as const);
  const dto = await exchange("export_prepare", { schemaVersion: 1, report_ref: reportRef, format });
  if (dto.state === "cancelled") {
    exact(dto, ["schemaVersion", "state", "reason"]);
    return { schemaVersion: 1, state: "cancelled", reason: oneOf(dto.reason, ["native_selection_cancelled", "native_confirmation_declined"] as const) };
  }
  if (dto.state === "rejected") {
    exact(dto, ["schemaVersion", "state", "reason"]);
    return { schemaVersion: 1, state: "rejected", reason: oneOf(dto.reason, ["destination_not_allowed"] as const) };
  }
  exact(dto, ["schemaVersion", "export_ref", "report_ref", "run", "format", "state", "destination"]);
  if (dto.state !== "ready" || dto.report_ref !== reportRef || dto.format !== format) invalid();
  return { schemaVersion: 1, state: "ready", export_ref: identifier(dto.export_ref), report_ref: reportRef, run: readRun(dto.run),
    format, destination: readCounts(dto.destination) };
}
function readExportResult(dto: ObjectDto, exportRef: string): ExportResult {
  if (dto.export_ref !== exportRef) invalid();
  if (dto.state === "writing") {
    exact(dto, ["schemaVersion", "export_ref", "state"]);
    return { schemaVersion: dto.schemaVersion as 1 | 2, export_ref: exportRef, state: "writing" };
  }
  exact(dto, ["schemaVersion", "export_ref", "report_ref", "run", "format", "state", "published_roles", "cleanup_failed", "durability_confirmed", "destination", "error"]);
  const state = oneOf(dto.state, ["succeeded", "failed", "cancelled"] as const);
  const known = dto.published_roles !== null;
  if ((known ? !Array.isArray(dto.published_roles) : state !== "failed" || dto.durability_confirmed !== false) || typeof dto.cleanup_failed !== "boolean" || typeof dto.durability_confirmed !== "boolean") invalid();
  const roles = known ? (dto.published_roles as unknown[]).map(role => oneOf(role, ["report", "summary"] as const)) : null;
  if (roles !== null && new Set(roles).size !== roles.length) invalid();
  // Success means both files published and durable, with nothing left over.
  if (state === "succeeded" && (roles?.length !== 2 || dto.cleanup_failed || !dto.durability_confirmed || dto.error !== null)) invalid();
  let error: { schemaVersion: 1; category: "technical"; code: "IPC_TECHNICAL_FAILURE" } | null = null;
  if (state === "failed") {
    const item = versioned(dto.error, ["schemaVersion", "category", "code"]);
    if (item.category !== "technical" || item.code !== "IPC_TECHNICAL_FAILURE") invalid();
    error = { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" };
  } else if (dto.error !== null) invalid();
  return { schemaVersion: 2, export_ref: exportRef, report_ref: identifier(dto.report_ref), run: readRun(dto.run),
    format: oneOf(dto.format, ["jsonl", "csv", "xlsx"] as const), state, published_roles: roles,
    cleanup_failed: dto.cleanup_failed, durability_confirmed: dto.durability_confirmed, destination: readCounts(dto.destination), error };
}
export async function exportExecute(exportRef: string): Promise<ExportResult> {
  identifier(exportRef);
  const dto = await exchange("export_execute", { schemaVersion: 1, export_ref: exportRef });
  const result = readExportResult(dto, exportRef);
  if (result.state !== "writing") invalid();
  return result;
}
export async function exportState(exportRef: string): Promise<ExportResult> {
  identifier(exportRef);
  return readExportResult(await exchange("export_state", { schemaVersion: 1, export_ref: exportRef }), exportRef);
}
export async function exportCancel(exportRef: string): Promise<"requested" | "already_requested" | "already_terminal"> {
  identifier(exportRef);
  const dto = await exchange("export_cancel", { schemaVersion: 1, export_ref: exportRef });
  exact(dto, ["schemaVersion", "export_ref", "disposition"]);
  if (dto.export_ref !== exportRef) invalid();
  return oneOf(dto.disposition, ["requested", "already_requested", "already_terminal"] as const);
}

export function errorText(error: unknown): string {
  if (error instanceof IpcError) {
    if (error.code === "IPC_UNSUPPORTED_VERSION") return "Le versioni dell’interfaccia e del servizio non coincidono. Chiudi Lintra e riapri l’applicazione installata.";
    if (error.code === "IPC_INVALID_MESSAGE" || error.code === "IPC_PAYLOAD_TOO_LARGE") return "La risposta del servizio non è compatibile. Chiudi Lintra e riapri l’applicazione installata.";
    if (error.code === "IPC_BUSY") return "Il servizio è occupato. Chiudi Lintra e riapri l’applicazione.";
  }
  return "Non è stato possibile avviare il servizio. Chiudi Lintra e riapri l’applicazione.";
}
// Historical CAD candidate (U-CAD-02, additive IPC v1 extension HISTORY.md).
// The candidate and its review stay in Rust; the renderer shows the review
// fields and returns only the opaque reference with the confirmation it
// displayed. Nothing here decides approvability: Rust publishes a candidate
// only for a Preview of the core.
export type CandidateRef = { schemaVersion: 1; instance_id: string; candidate_id: string };
export type CandidateReview = { schemaVersion: 1; base_generation: string | null; candidate_revision: string; confirmation: string };
export type CandidateState = "awaiting_decision" | "already_committed" | "approve_requested" | "abandon_requested";
export type HistoryCandidate =
  | { schemaVersion: 1; candidate: null; state: null; review: null }
  | { schemaVersion: 1; candidate: CandidateRef; state: CandidateState; review: CandidateReview };
function readCandidate(value: unknown): CandidateRef {
  const dto = versioned(value, ["schemaVersion", "instance_id", "candidate_id"]);
  const hex = (item: unknown) => { if (typeof item !== "string" || !/^[0-9a-f]{32}$/.test(item)) invalid(); return item; };
  return { schemaVersion: 1, instance_id: hex(dto.instance_id), candidate_id: hex(dto.candidate_id) };
}
function sameCandidate(left: CandidateRef, right: CandidateRef): boolean {
  return left.instance_id === right.instance_id && left.candidate_id === right.candidate_id;
}
function readReview(value: unknown): CandidateReview {
  const dto = versioned(value, ["schemaVersion", "base_generation", "candidate_revision", "confirmation"]);
  const revision = unsigned(dto.candidate_revision);
  const confirmation = text(dto.confirmation);
  // The confirmation names the revision shown next to it (core form, hex fingerprint).
  if (revision === "0" || !new RegExp(`^APPROVE ${revision} (?:[0-9a-f]{2}){1,64}$`).test(confirmation)) invalid();
  return { schemaVersion: 1, base_generation: nullable(dto.base_generation, unsigned), candidate_revision: revision, confirmation };
}
function readHistoryCandidate(value: unknown): HistoryCandidate {
  const dto = versioned(value, ["schemaVersion", "candidate", "state", "review"]);
  if (dto.candidate === null) {
    if (dto.state !== null || dto.review !== null) invalid();
    return { schemaVersion: 1, candidate: null, state: null, review: null };
  }
  return { schemaVersion: 1, candidate: readCandidate(dto.candidate),
    state: oneOf(dto.state, ["awaiting_decision", "already_committed", "approve_requested", "abandon_requested"] as const),
    review: readReview(dto.review) };
}
export async function historyCandidateState(candidate: CandidateRef | null = null): Promise<HistoryCandidate> {
  if (candidate !== null) readCandidate(candidate);
  const result = readHistoryCandidate(await exchange("history_candidate_state", { schemaVersion: 1, candidate }));
  if (candidate !== null && (result.candidate === null || !sameCandidate(candidate, result.candidate))) invalid();
  return result;
}
/** Abandons the candidate. Approval has its own operation (U-CAD-06). */
export async function historyCandidateDecide(candidate: CandidateRef, confirmation: string, decision: "abandon"): Promise<HistoryCandidate> {
  readCandidate(candidate); oneOf(decision, ["abandon"] as const);
  if (!/^[\x20-\x7e]{1,256}$/.test(confirmation)) invalid();
  const result = readHistoryCandidate(await exchange("history_candidate_decide", { schemaVersion: 1, candidate, confirmation, decision }));
  if (result.candidate === null || !sameCandidate(candidate, result.candidate)
      || result.state !== "abandon_requested" || result.review.confirmation !== confirmation) invalid();
  return result;
}
const APPROVAL_DISPOSITIONS = ["requested", "native_confirmation_declined", "native_selection_cancelled", "destination_not_allowed"] as const;
export type HistoryApprovalDisposition = typeof APPROVAL_DISPOSITIONS[number];
/** Asks Rust to approve the candidate (U-CAD-06): Rust opens the native
 * confirmation and save dialog and checks the destination; the renderer
 * sends only the format. `requested` means the worker publishes the four
 * files, then commits; the outcome arrives in `history_run_state`. */
export async function historyCandidateApprove(candidate: CandidateRef, confirmation: string, format: ExportFormat)
  : Promise<{ schemaVersion: 1; disposition: HistoryApprovalDisposition; candidate: HistoryCandidate }> {
  readCandidate(candidate); oneOf(format, ["jsonl", "csv", "xlsx"] as const);
  if (!/^[\x20-\x7e]{1,256}$/.test(confirmation)) invalid();
  const dto = versioned(await exchange("history_candidate_approve", { schemaVersion: 1, candidate, confirmation, format }),
    ["schemaVersion", "disposition", "candidate"]);
  const disposition = oneOf(dto.disposition, APPROVAL_DISPOSITIONS);
  const slot = readHistoryCandidate(dto.candidate);
  if (disposition === "requested" && (slot.candidate === null || !sameCandidate(candidate, slot.candidate)
      || slot.state !== "approve_requested" || slot.review.confirmation !== confirmation)) invalid();
  return { schemaVersion: 1, disposition, candidate: slot };
}

// Historical preflight (U-CAD-03, HISTORY.md). Key file and archive folder are
// chosen in native dialogs opened by Rust: the renderer sends the non-secret
// Key ID, opaque references and namespace values, and never handles a path.
// Every check (key, archive HMAC audit, namespace binding) is the core's.
const KEY_REJECTIONS = ["key_id_invalid", "key_source_invalid", "key_unavailable", "key_unsafe", "key_changed", "key_length", "key_is_input"] as const;
const STORAGE_REJECTIONS = ["archive_missing", "archive_unrecognized", "archive_corrupt", "archive_unsafe", "archive_filesystem",
  "archive_version", "archive_upgrade_required", "archive_busy", "archive_unavailable", "key_mismatch", "protection_incompatible"] as const;
const ARCHIVE_REJECTIONS = [...STORAGE_REJECTIONS, "key_inside_archive"] as const;
const CREATE_REJECTIONS = [...STORAGE_REJECTIONS, "archive_exists"] as const;
const BACKUP_REJECTIONS = [...STORAGE_REJECTIONS, "backup_exists", "backup_unverified", "backup_left"] as const;
const RESTORE_REJECTIONS = [...ARCHIVE_REJECTIONS, "restore_exists", "restore_unverified", "restore_left"] as const;
const NAMESPACE_REJECTIONS = [...STORAGE_REJECTIONS, "invalid_request", "not_historical", "invalid_binding"] as const;
/** M-FLUSSI-02 (D-09, D-10): the flow's archive of the account. */
const FLOW_REJECTIONS = [...RESTORE_REJECTIONS, "archive_exists", "key_missing", "account_unavailable", "not_historical",
  "settings_unsaved", "archive_other_flow", "import_declined", "import_interrupted", "import_undone", "import_left"] as const;
/** A schema whose own archive waits to be put back is bound to none (T-UR-120). */
const CHECK_REJECTIONS = [...NAMESPACE_REJECTIONS, "import_interrupted"] as const;
const HISTORY_KINDS = ["snapshot", "cross_run"] as const;
export type HistoryArchiveRejection = typeof KEY_REJECTIONS[number] | typeof ARCHIVE_REJECTIONS[number] | typeof CREATE_REJECTIONS[number]
  | typeof RESTORE_REJECTIONS[number] | typeof FLOW_REJECTIONS[number] | "key_reload_failed";
/** The flow's active archive (D-09): its folder name, never a path. */
export type FlowArchiveActive = { schemaVersion: 1; flow_id: string; name: string; default: boolean };
/** One line of an imported archive (D-10): organization, revisions, records, periods. */
export type ImportedLine = { schemaVersion: 1; organization: string; revisions: string; records: string; periods: string[] };
/** `lines` holds the first 32 and each line its first 32 periods; `line_count`
 * and `revisions` say how many there are (T-UR-127). */
export type FlowArchiveImport = { schemaVersion: 2; lines: ImportedLine[]; line_count: string; organizations_differ: boolean; replaced: string | null };
export type FlowArchiveState = { schemaVersion: 2; state: HistoryArchiveState; active: FlowArchiveActive | null; imported: FlowArchiveImport | null };
export type FlowArchiveOperation = "default" | "create_default" | "select" | "import";
/** What Rust verified in a restored archive (U-OPS-08): counts as decimal text. */
export type HistoryInventory = { schemaVersion: 1; name: string; namespaces: string; revisions: string; records: string; facts: string };
export type HistoryArchiveRestore = { schemaVersion: 2; state: HistoryArchiveState; restored: HistoryInventory | null };
export type HistoryBackupRejection = typeof BACKUP_REJECTIONS[number];
/** A verified backup Rust wrote in the account's `backups` (U-OPS-06): its folder name, never a path. */
export type HistoryArchiveBackup =
  | { schemaVersion: 2; backup: { schemaVersion: 1; name: string; storage_format: string }; rejection: null }
  | { schemaVersion: 2; backup: null; rejection: HistoryBackupRejection };
export type HistoryNamespaceRejection = typeof CHECK_REJECTIONS[number];
/** `name`: the archive folder's name when it is plain (letters, digits, `-`, `_`), else null; never a path (M-FLUSSI-07). */
export type HistoryArchiveState = { schemaVersion: 1; key: { schemaVersion: 1; key_id: string } | null;
  archive: { schemaVersion: 1; archive_ref: string; storage_format: string; name: string | null } | null; rejection: HistoryArchiveRejection | null };
/** `namespace`: the parameter names the history line (U-CAD-07); the others are a run's period. */
export type NamespaceParameter = { schemaVersion: 1; parameter_id: string; value_kind: "text" | "integer"; namespace: boolean };
/** How the schema runs historically: CAD snapshot or SIOC cross-run (U-NORM-04). */
export type HistoryKind = "snapshot" | "cross_run";
export type NamespaceParameters =
  | { schemaVersion: 1; schema_ref: string; kind: HistoryKind; parameters: NamespaceParameter[]; rejection: null }
  | { schemaVersion: 1; schema_ref: string; kind: null; parameters: null; rejection: "not_historical" };
export type NamespaceValue = { parameter_id: string; kind: "text" | "integer"; text: string };
/** The bound period: a CAD, SIAR, HOSPICE or COT quarter (`month` null) or a SIOC reporting month (`quarter` null). */
export type NamespacePreflight =
  | { schemaVersion: 2; preflight: { schemaVersion: 2; archive_ref: string; kind: HistoryKind; base_generation: string | null; year: number;
      quarter: number | null; month: number | null }; rejection: null }
  | { schemaVersion: 2; preflight: null; rejection: HistoryNamespaceRejection };
/** Key ID, submission ID or parameter ID: 1..128 UTF-8 bytes, no control character. */
function boundedText(value: string): string {
  // eslint-disable-next-line no-control-regex
  if (typeof value !== "string" || value === "" || new TextEncoder().encode(value).length > 128 || /[\u0000-\u001f\u007f-\u009f]/.test(value)) invalid();
  return value;
}
function hex32(value: unknown): string {
  if (typeof value !== "string" || !/^[0-9a-f]{32}$/.test(value)) invalid();
  return value;
}
function readArchiveState(value: unknown, rejections: readonly HistoryArchiveRejection[]): HistoryArchiveState {
  const dto = versioned(value, ["schemaVersion", "key", "archive", "rejection"]);
  const key = nullable(dto.key, item => {
    const key = versioned(item, ["schemaVersion", "key_id"]);
    return { schemaVersion: 1 as const, key_id: boundedText(key.key_id as string) };
  });
  const archive = nullable(dto.archive, item => {
    const archive = versioned(item, ["schemaVersion", "archive_ref", "storage_format", "name"]);
    const name = nullable(archive.name, text => {
      if (typeof text !== "string" || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$/.test(text)) invalid();
      return text;
    });
    return { schemaVersion: 1 as const, archive_ref: hex32(archive.archive_ref), storage_format: unsigned(archive.storage_format), name };
  });
  const rejection = nullable(dto.rejection, item => oneOf(item, rejections));
  // An archive exists only with the key that verified it.
  if (archive !== null && key === null) invalid();
  return { schemaVersion: 1, key, archive, rejection };
}
export async function historyArchiveState(): Promise<HistoryArchiveState> {
  // S-02: the key the account remembered could not be loaded again at start.
  return readArchiveState(await exchange("history_archive_state", { schemaVersion: 1 }), ["key_reload_failed"]);
}
/** Opens the native key-file dialog; a rejected or new key drops the archive. */
export async function historyKeyChoose(keyId: string): Promise<HistoryArchiveState> {
  boundedText(keyId);
  const result = readArchiveState(await exchange("history_key_choose", { schemaVersion: 1, key_id: keyId }), [...KEY_REJECTIONS, "settings_unsaved"]);
  // `settings_unsaved`: loaded for this session, not remembered (S-02).
  if (result.rejection === "settings_unsaved" ? result.key === null || result.archive !== null
    : result.rejection !== null && (result.key !== null || result.archive !== null)) invalid();
  return result;
}
/** Opens the native folder dialog and verifies the archive with the loaded key. */
export async function historyArchiveChoose(): Promise<HistoryArchiveState> {
  const result = readArchiveState(await exchange("history_archive_choose", { schemaVersion: 1 }), ARCHIVE_REJECTIONS);
  if (result.key === null || (result.rejection !== null && result.archive !== null)) invalid();
  return result;
}
/** M-FLUSSI-02: resolve, create, select (with the native folder dialog) or
 * import it (folder dialog, then native confirmation): the account's archive of
 * the schema's flow. The
 * active archive is held only with the key that verified it. */
export async function historyArchiveFlow(operation: FlowArchiveOperation, schemaRef: string): Promise<FlowArchiveState> {
  opaque(schemaRef);
  if (!["default", "create_default", "select", "import"].includes(operation)) invalid();
  const keys = operation === "import" ? ["schemaVersion", "state", "active", "imported"] : ["schemaVersion", "state", "active"];
  const dto = versioned(await exchange(`history_archive_${operation}` as `history_archive_${FlowArchiveOperation}`, { schemaVersion: 1, schema_ref: schemaRef }), keys, 2);
  const state = readArchiveState(dto.state, FLOW_REJECTIONS);
  const active = nullable(dto.active, item => {
    const active = versioned(item, ["schemaVersion", "flow_id", "name", "default"]);
    if (typeof active.default !== "boolean") invalid();
    return { schemaVersion: 1 as const, flow_id: boundedText(active.flow_id as string), name: boundedText(active.name as string), default: active.default };
  });
  const imported = nullable(dto.imported ?? null, item => {
    const imported = versioned(item, ["schemaVersion", "lines", "line_count", "organizations_differ", "replaced"], 2);
    const count = unsigned(imported.line_count);
    if (!Array.isArray(imported.lines) || imported.lines.length > 32 || BigInt(count) < BigInt(imported.lines.length) || typeof imported.organizations_differ !== "boolean") invalid();
    const lines = (imported.lines as unknown[]).map(entry => {
      const line = versioned(entry, ["schemaVersion", "organization", "revisions", "records", "periods"]);
      if (!Array.isArray(line.periods) || line.periods.length > 32) invalid();
      return { schemaVersion: 1 as const, organization: boundedText(line.organization as string), revisions: unsigned(line.revisions),
        records: unsigned(line.records), periods: (line.periods as unknown[]).map(period => boundedText(period as string)) };
    });
    return { schemaVersion: 2 as const, lines, line_count: count, organizations_differ: imported.organizations_differ,
      replaced: nullable(imported.replaced, name => boundedText(name as string)) };
  });
  // An active archive exists only while held, and only with its key.
  if (active !== null && (state.archive === null || state.key === null)) invalid();
  return { schemaVersion: 2, state, active, imported };
}
/** A new archive's folder name as Rust accepts it: 1–64 ASCII letters,
 * digits, `-` or `_`, starting with a letter or digit, not a Windows device
 * name. One plain folder name on both OSes, never a path. */
export function archiveNameValid(name: string): boolean {
  return /^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/.test(name) && !/^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i.test(name);
}
/** Creates the archive `name` in the per-account folder with the loaded key
 * and verifies it as the current archive (U-OPS-03). */
export async function historyArchiveCreate(name: string): Promise<HistoryArchiveState> {
  if (!archiveNameValid(name)) invalid();
  const result = readArchiveState(await exchange("history_archive_create", { schemaVersion: 1, name }), CREATE_REJECTIONS);
  if (result.key === null || (result.rejection !== null && result.archive !== null)) invalid();
  return result;
}
/** BACKUP-B (U-OPS-06): Rust copies the archive `archiveRef`, the one shown
 * (T-UR-119: refused as stale when it holds another by now), into a new folder
 * of the account's `backups`, reopens the copy with the key and checks it
 * holds the same content; an unverified copy is removed. The name is
 * `<archivio>-AAAAMMGG-hhmmss` (UTC). */
export async function historyArchiveBackup(archiveRef: string): Promise<HistoryArchiveBackup> {
  hex32(archiveRef);
  const dto = versioned(await exchange("history_archive_backup", { schemaVersion: 2, archive_ref: archiveRef }), ["schemaVersion", "backup", "rejection"], 2);
  const backup = nullable(dto.backup, item => {
    const backup = versioned(item, ["schemaVersion", "name", "storage_format"]);
    if (typeof backup.name !== "string" || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,63}-\d{8}-\d{6}$/.test(backup.name)) invalid();
    return { schemaVersion: 1 as const, name: backup.name, storage_format: unsigned(backup.storage_format) };
  });
  const rejection = nullable(dto.rejection, item => oneOf(item, BACKUP_REJECTIONS));
  if (backup !== null && rejection === null) return { schemaVersion: 2, backup, rejection };
  if (backup === null && rejection !== null) return { schemaVersion: 2, backup, rejection };
  invalid();
}
/** U-OPS-08: Rust opens the native folder dialog; the chosen backup is
 * copied into a new folder of the account's `archives`
 * (`<nome>-ripristino-AAAAMMGG-hhmmss`), its whole history verified, and it
 * becomes the current archive. A cancelled dialog changes nothing. */
export async function historyArchiveRestore(): Promise<HistoryArchiveRestore> {
  const dto = versioned(await exchange("history_archive_restore", { schemaVersion: 1 }), ["schemaVersion", "state", "restored"], 2);
  const state = readArchiveState(dto.state, RESTORE_REJECTIONS);
  const restored = nullable(dto.restored, item => {
    const inventory = versioned(item, ["schemaVersion", "name", "namespaces", "revisions", "records", "facts"]);
    if (typeof inventory.name !== "string" || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,63}-ripristino-\d{8}-\d{6}$/.test(inventory.name)) invalid();
    return { schemaVersion: 1 as const, name: inventory.name, namespaces: unsigned(inventory.namespaces),
      revisions: unsigned(inventory.revisions), records: unsigned(inventory.records), facts: unsigned(inventory.facts) };
  });
  // A restore needs the key; a restored archive is the current one, never next to a rejection.
  if (state.key === null || (restored !== null && (state.archive === null || state.rejection !== null))
    || (state.rejection !== null && state.archive !== null)) invalid();
  return { schemaVersion: 2, state, restored };
}
export async function historyNamespaceParameters(schemaRef: string): Promise<NamespaceParameters> {
  opaque(schemaRef);
  const dto = versioned(await exchange("history_namespace_parameters", { schemaVersion: 1, schema_ref: schemaRef }),
    ["schemaVersion", "schema_ref", "kind", "parameters", "rejection"]);
  if (dto.schema_ref !== schemaRef) invalid();
  if (dto.parameters === null) {
    if (dto.kind !== null) invalid();
    return { schemaVersion: 1, schema_ref: schemaRef, kind: null, parameters: null, rejection: oneOf(dto.rejection, ["not_historical"] as const) };
  }
  if (dto.rejection !== null || !Array.isArray(dto.parameters)) invalid();
  return { schemaVersion: 1, schema_ref: schemaRef, kind: oneOf(dto.kind, HISTORY_KINDS), rejection: null, parameters: dto.parameters.map(item => {
    const parameter = versioned(item, ["schemaVersion", "parameter_id", "value_kind", "namespace"]);
    if (typeof parameter.namespace !== "boolean") invalid();
    return { schemaVersion: 1 as const, parameter_id: boundedText(parameter.parameter_id as string),
      value_kind: oneOf(parameter.value_kind, ["text", "integer"] as const), namespace: parameter.namespace };
  }) };
}
type NamespaceWire = { schemaVersion: 1; parameter_id: string; value: { schemaVersion: 1; kind: "text" | "integer"; text: string } };
/** Namespace values as the wire carries them, each ID once; domains are Rust's. */
function namespaceWire(values: NamespaceValue[]): NamespaceWire[] {
  if (!Array.isArray(values) || values.length > 32 || new Set(values.map(v => v.parameter_id)).size !== values.length) invalid();
  return values.map(value => {
    exact(object(value), ["parameter_id", "kind", "text"]);
    boundedText(value.parameter_id);
    if ((value.kind !== "text" && value.kind !== "integer") || typeof value.text !== "string") invalid();
    if (value.kind === "integer" && !integerText(value.text)) invalid();
    return { schemaVersion: 1 as const, parameter_id: value.parameter_id, value: { schemaVersion: 1 as const, kind: value.kind, text: value.text } };
  });
}
export async function historyNamespaceCheck(schemaRef: string, archiveRef: string, submissionId: string, values: NamespaceValue[]): Promise<NamespacePreflight> {
  opaque(schemaRef); hex32(archiveRef); boundedText(submissionId);
  const wire = namespaceWire(values);
  const dto = versioned(await exchange("history_namespace_check", { schemaVersion: 1, schema_ref: schemaRef, archive_ref: archiveRef,
    submission_id: submissionId, values: wire }), ["schemaVersion", "preflight", "rejection"], 2);
  if (dto.preflight === null) return { schemaVersion: 2, preflight: null, rejection: oneOf(dto.rejection, CHECK_REJECTIONS) };
  if (dto.rejection !== null) invalid();
  const found = versioned(dto.preflight, ["schemaVersion", "archive_ref", "kind", "base_generation", "year", "quarter", "month"], 2);
  // Wire types u16 and u8; the period itself is validated by the core.
  const small = (item: unknown, max: number) => { if (typeof item !== "number" || !Number.isInteger(item) || item < 0 || item > max) invalid(); return item; };
  if (found.archive_ref !== archiveRef) invalid();
  const kind = oneOf(found.kind, HISTORY_KINDS);
  const quarter = nullable(found.quarter, item => small(item, 255));
  const month = nullable(found.month, item => small(item, 255));
  // A snapshot binds a quarter, a cross-run profile a month or a quarter: exactly one.
  if ((quarter !== null) === (month !== null) || (kind === "snapshot" && quarter === null)) invalid();
  return { schemaVersion: 2, rejection: null, preflight: { schemaVersion: 2, archive_ref: archiveRef, kind,
    base_generation: nullable(found.base_generation, unsigned), year: small(found.year, 65535), quarter, month } };
}

// U-CAD-04: C1 origins, omissions and PROCEED consent of the next run. An
// event is cited by an opaque origin_ref, the schema's join and trace IDs and
// the input lines; its correlation values never cross the IPC and appear only
// in the native confirmation Rust opens. Every check is the core's.
export type OriginAttestation = { schemaVersion: 1; year: number; quarter: number; reference: string; responsible: string; evidence_sha256: string };
export type MissingOrigin = { schemaVersion: 1; origin_ref: string; join_id: string; trace_id: string; lines: string[]; line_count: string;
  attestation: OriginAttestation | null };
export type OriginsPage = { schemaVersion: 1; archive_ref: string; period: { schemaVersion: 1; year: number; quarter: number } | null;
  offset: string; entries: MissingOrigin[]; next_offset: string; has_more: boolean };
const ATTEST_REJECTIONS = ["period_after_run", "document_is_key", "document_unavailable", "document_empty", "document_too_large", "evidence_mismatch"] as const;
export type OriginAnswer = { schemaVersion: 1; origin_ref: string } & (
  | { outcome: "attested" | "cancelled" | "withdrawn"; rejection: null }
  | { outcome: "rejected"; rejection: typeof ATTEST_REJECTIONS[number] });
export type Omissions = { schemaVersion: 1; archive_ref: string;
  omission: { schemaVersion: 1; omission_ref: string; traces: string[]; consent: boolean } | null; rejection: "confirmation_mismatch" | null };
/** Evidence reference or responsible: 1..256 UTF-8 bytes, not blank, no control character. */
function attestationText(value: unknown): string {
  // eslint-disable-next-line no-control-regex
  if (typeof value !== "string" || value.trim() === "" || new TextEncoder().encode(value).length > 256 || /[\u0000-\u001f\u007f-\u009f]/.test(value)) invalid();
  return value;
}
function period(value: unknown, min: number, max: number): number {
  if (typeof value !== "number" || !Number.isInteger(value) || value < min || value > max) invalid();
  return value;
}
function hex64(value: unknown): string {
  if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) invalid();
  return value;
}
function schemaId(value: unknown): string {
  if (typeof value !== "string") invalid();
  return boundedText(value);
}
export async function historyOriginsPage(archiveRef: string, offset = "0"): Promise<OriginsPage> {
  hex32(archiveRef); unsigned(offset);
  const dto = versioned(await exchange("history_origins_page", { schemaVersion: 1, archive_ref: archiveRef, offset }),
    ["schemaVersion", "archive_ref", "period", "offset", "entries", "next_offset", "has_more"]);
  if (dto.archive_ref !== archiveRef || dto.offset !== offset || !Array.isArray(dto.entries) || dto.entries.length > 64
      || typeof dto.has_more !== "boolean") invalid();
  const at = nullable(dto.period, item => {
    const found = versioned(item, ["schemaVersion", "year", "quarter"]);
    return { schemaVersion: 1 as const, year: period(found.year, 1, 9999), quarter: period(found.quarter, 1, 4) };
  });
  const seen = new Set<string>();
  const entries = dto.entries.map((value): MissingOrigin => {
    const item = versioned(value, ["schemaVersion", "origin_ref", "join_id", "trace_id", "lines", "line_count", "attestation"]);
    const reference = hex32(item.origin_ref);
    if (seen.has(reference) || !Array.isArray(item.lines) || item.lines.length < 1 || item.lines.length > 8) invalid();
    seen.add(reference);
    const lines = item.lines.map(line => { const text = unsigned(line); if (text === "0") invalid(); return text; });
    const count = unsigned(item.line_count);
    if (BigInt(count) < BigInt(lines.length)) invalid();
    const attestation = nullable(item.attestation, raw => {
      const a = versioned(raw, ["schemaVersion", "year", "quarter", "reference", "responsible", "evidence_sha256"]);
      return { schemaVersion: 1 as const, year: period(a.year, 1, 9999), quarter: period(a.quarter, 1, 4),
        reference: attestationText(a.reference), responsible: attestationText(a.responsible), evidence_sha256: hex64(a.evidence_sha256) };
    });
    return { schemaVersion: 1, origin_ref: reference, join_id: schemaId(item.join_id), trace_id: schemaId(item.trace_id), lines, line_count: count, attestation };
  });
  const next = unsigned(dto.next_offset);
  // Entries exist only for a run that published them.
  if ((at === null && (entries.length > 0 || dto.has_more)) || BigInt(next) !== BigInt(offset) + BigInt(entries.length)
      || (dto.has_more && entries.length === 0)) invalid();
  return { schemaVersion: 1, archive_ref: archiveRef, period: at, offset, entries, next_offset: next, has_more: dto.has_more };
}
function readOriginAnswer(value: unknown, originRef: string, outcomes: readonly string[]): OriginAnswer {
  const dto = versioned(value, ["schemaVersion", "origin_ref", "outcome", "rejection"]);
  const outcome = oneOf(dto.outcome, ["attested", "cancelled", "withdrawn", "rejected"] as const);
  if (dto.origin_ref !== originRef || !outcomes.includes(outcome)) invalid();
  if (outcome === "rejected") return { schemaVersion: 1, origin_ref: originRef, outcome, rejection: oneOf(dto.rejection, ATTEST_REJECTIONS) };
  if (dto.rejection !== null) invalid();
  return { schemaVersion: 1, origin_ref: originRef, outcome, rejection: null };
}
/** Opens the native document dialog, then the native confirmation that
 * shows the event; Rust builds the attestation from the listed event. */
export async function historyOriginAttest(archiveRef: string, originRef: string, attestation: Omit<OriginAttestation, "schemaVersion">): Promise<OriginAnswer> {
  hex32(archiveRef); hex32(originRef);
  exact(object(attestation), ["year", "quarter", "reference", "responsible", "evidence_sha256"]);
  const { year, quarter, reference, responsible, evidence_sha256 } = attestation;
  period(year, 1, 9999); period(quarter, 1, 4); attestationText(reference); attestationText(responsible); hex64(evidence_sha256);
  return readOriginAnswer(await exchange("history_origin_attest", { schemaVersion: 1, archive_ref: archiveRef, origin_ref: originRef,
    year, quarter, reference, responsible, evidence_sha256 }), originRef, ["attested", "cancelled", "rejected"]);
}
export async function historyOriginWithdraw(archiveRef: string, originRef: string): Promise<OriginAnswer> {
  hex32(archiveRef); hex32(originRef);
  return readOriginAnswer(await exchange("history_origin_withdraw", { schemaVersion: 1, archive_ref: archiveRef, origin_ref: originRef }),
    originRef, ["withdrawn"]);
}
function readOmissions(value: unknown, archiveRef: string, rejections: readonly "confirmation_mismatch"[]): Omissions {
  const dto = versioned(value, ["schemaVersion", "archive_ref", "omission", "rejection"]);
  if (dto.archive_ref !== archiveRef) invalid();
  const omission = nullable(dto.omission, item => {
    const o = versioned(item, ["schemaVersion", "omission_ref", "traces", "consent"]);
    if (!Array.isArray(o.traces) || o.traces.length === 0 || typeof o.consent !== "boolean") invalid();
    const traces = o.traces.map(schemaId);
    if (new Set(traces).size !== traces.length) invalid();
    return { schemaVersion: 1 as const, omission_ref: hex32(o.omission_ref), traces, consent: o.consent };
  });
  return { schemaVersion: 1, archive_ref: archiveRef, omission, rejection: nullable(dto.rejection, item => oneOf(item, rejections)) };
}
/** The traces the run found absent, as Rust computed them. */
export async function historyOmissionsState(archiveRef: string): Promise<Omissions> {
  hex32(archiveRef);
  return readOmissions(await exchange("history_omissions_state", { schemaVersion: 1, archive_ref: archiveRef }), archiveRef, []);
}
/** PROCEED for exactly those traces. The run stays Partial: never Complete. */
export async function historyOmissionsConsent(archiveRef: string, omissionRef: string, confirmation: string): Promise<Omissions> {
  hex32(archiveRef); hex32(omissionRef);
  if (typeof confirmation !== "string" || new TextEncoder().encode(confirmation).length > 256) invalid();
  const result = readOmissions(await exchange("history_omissions_consent", { schemaVersion: 1, archive_ref: archiveRef,
    omission_ref: omissionRef, confirmation }), archiveRef, ["confirmation_mismatch"]);
  if (result.omission?.omission_ref !== omissionRef || (result.rejection === null && !result.omission.consent)) invalid();
  return result;
}

// U-CAD-05: inputs, run, preview facts and gating of the historical run.
// Inputs come from the native picker Rust opens; the renderer names a trace
// of the schema and never handles a path. Gating is the core's: only a
// Preview is approvable, and approval itself arrives with U-CAD-06.
export type ReferencePolicy = "strict" | "continue_with_available_evidence";
export type HistoryTrace = { schemaVersion: 1; trace_id: string; input: InputPreviewDto | null };
export type HistoryTraces =
  | { schemaVersion: 1; schema_ref: string; traces: HistoryTrace[]; rejection: null }
  | { schemaVersion: 1; schema_ref: string; traces: null; rejection: "not_historical" };
export type HistoryInputChoice = { schemaVersion: 1; schema_ref: string; trace_id: string; disposition: "selected" | "cancelled"; input: InputPreviewDto | null };
/** `traces_required`: a cross-run (SIOC) run needs every trace of its profile (U-NORM-04). */
const START_REJECTIONS = [...NAMESPACE_REJECTIONS, "consent_required", "traces_required",
  // analysis_history_start (M-FLUSSI-02): the flow's archive is resolved first.
  "key_missing", "key_inside_archive", "account_unavailable", "destination_not_allowed", "import_interrupted"] as const;
export type HistoryStartRejection = typeof START_REJECTIONS[number];
export type HistoryRunStart = { schemaVersion: 2; run: RunRef; rejection: null } | { schemaVersion: 2; run: null; rejection: HistoryStartRejection };
const RUN_REJECTIONS = [...NAMESPACE_REJECTIONS, "generation_conflict", "submission_already_approved"] as const;
export type HistoryRunRejection = typeof RUN_REJECTIONS[number];
export type HistoryAudit = { schemaVersion: 1; inserted: string; updated: string; disappeared: string; reactivated: string; unchanged: string };
export type HistoryOriginReview = { schemaVersion: 1; year: number; quarter: number; reference: string; responsible: string; evidence_sha256: string; recorded_at: string };
export type HistoryCandidateFacts = { schemaVersion: 1; state: "validated" | "already_committed"; audit: HistoryAudit; origins: HistoryOriginReview[] };
export type HistoryTraceFacts = { schemaVersion: 1; trace_id: string; presence: "present" | "absent"; records: string | null };
/** Cross-run counts of one SIOC trace (U-NORM-04), as the core's summary reports them. */
export type HistoryCrossRunTrace = { schemaVersion: 1; trace_id: string; baseline_revision: string | null;
  carry_forward_identical: string; new_records: string; historical_key_content_mismatch: string; reused_records: string;
  missing_previous_records: string; indeterminate: boolean; unknown_reason: string | null };
export type HistoryCrossRun = { schemaVersion: 2; base_generation: string | null; reporting_year: string;
  /** Exactly one of month and quarter. */
  reporting_month: string | null; reporting_quarter: string | null;
  initial_baseline: boolean; unreported_errors: string; traces: HistoryCrossRunTrace[] };
export type HistoryOutcome = {
  schemaVersion: 1; approvable: boolean; status: "completed_valid" | "completed_invalid" | "cancelled"; completeness: "complete" | "partial";
  truncated: boolean; non_definitive: boolean; unknown_evaluations: string; skipped_evaluations: string;
  reference_completeness: "complete" | "partial" | null; missing_origins: string;
  /** Present for a cross-run (SIOC) run, null for a snapshot (CAD) one. */
  cross_run: HistoryCrossRun | null;
  traces: HistoryTraceFacts[];
  candidate: HistoryCandidateFacts | null;
};
/** Reporting year and month travel as decimal text (core i64). */
function signedText(value: unknown): string {
  if (typeof value !== "string" || !/^-?(0|[1-9][0-9]{0,18})$/.test(value)) invalid();
  return value;
}
function readCrossRun(value: unknown): HistoryCrossRun {
  const c = versioned(value, ["schemaVersion", "base_generation", "reporting_year", "reporting_month", "reporting_quarter", "initial_baseline",
    "unreported_errors", "traces"], 2);
  if (typeof c.initial_baseline !== "boolean" || !Array.isArray(c.traces) || (c.reporting_month === null) === (c.reporting_quarter === null)) invalid();
  const traces = c.traces.map(item => {
    const t = versioned(item, ["schemaVersion", "trace_id", "baseline_revision", "carry_forward_identical", "new_records",
      "historical_key_content_mismatch", "reused_records", "missing_previous_records", "indeterminate", "unknown_reason"]);
    if (typeof t.indeterminate !== "boolean") invalid();
    return { schemaVersion: 1 as const, trace_id: schemaId(t.trace_id), baseline_revision: nullable(t.baseline_revision, unsigned),
      carry_forward_identical: unsigned(t.carry_forward_identical), new_records: unsigned(t.new_records),
      historical_key_content_mismatch: unsigned(t.historical_key_content_mismatch), reused_records: unsigned(t.reused_records),
      missing_previous_records: unsigned(t.missing_previous_records), indeterminate: t.indeterminate,
      unknown_reason: nullable(t.unknown_reason, schemaId) };
  });
  if (new Set(traces.map(t => t.trace_id)).size !== traces.length) invalid();
  return { schemaVersion: 2, base_generation: nullable(c.base_generation, unsigned), reporting_year: signedText(c.reporting_year),
    reporting_month: nullable(c.reporting_month, signedText), reporting_quarter: nullable(c.reporting_quarter, signedText), initial_baseline: c.initial_baseline, unreported_errors: unsigned(c.unreported_errors), traces };
}
const DECISIONS = ["abandoned", "cancelled", "approved", "not_approved", "outcome_unknown"] as const;
export type HistoryDecision = typeof DECISIONS[number];
const APPROVAL_OUTCOMES = ["committed", "cancelled", "publication_failed", "generation_conflict", "commit_outcome_unknown", "technical_failure",
  // Automatic commit from Analisi (M-FLUSSI-02): the approval files could not go to the account folder.
  "destination_not_allowed", "destination_not_local"] as const;
const APPROVAL_ROLES = ["report", "summary", "audit", "audit_summary"] as const;
/** The last approval attempt, exactly as Rust settled the core's result. */
export type HistoryApproval = {
  schemaVersion: 1; outcome: typeof APPROVAL_OUTCOMES[number]; revision: string | null;
  resolution: "published" | "not_published" | "conflicting_submission" | "unavailable" | null;
  files: { schemaVersion: 1; published_roles: (typeof APPROVAL_ROLES[number])[];
    destination: { schemaVersion: 1; local_files: string; remote_files: string; undetermined_files: string; warning_acknowledged: boolean } } | null;
};
/** Files a native export published, by role, and where they went. */
export type HistoryPublication<R extends string> = { schemaVersion: 1; published_roles: R[];
  destination: { schemaVersion: 1; local_files: string; remote_files: string; undetermined_files: string; warning_acknowledged: boolean } };
function readPublication<R extends string>(value: unknown, allowed: readonly R[]): HistoryPublication<R> {
  const f = versioned(value, ["schemaVersion", "published_roles", "destination"]);
  const d = versioned(f.destination, ["schemaVersion", "local_files", "remote_files", "undetermined_files", "warning_acknowledged"]);
  if (!Array.isArray(f.published_roles) || typeof d.warning_acknowledged !== "boolean") invalid();
  const roles = f.published_roles.map(role => oneOf(role, allowed));
  // Roles come in publication order, each once.
  if (new Set(roles).size !== roles.length || roles.some((role, i) => role !== allowed[i])) invalid();
  return { schemaVersion: 1, published_roles: roles, destination: { schemaVersion: 1,
    local_files: unsigned(d.local_files), remote_files: unsigned(d.remote_files), undetermined_files: unsigned(d.undetermined_files),
    warning_acknowledged: d.warning_acknowledged } };
}
function readApproval(value: unknown): HistoryApproval {
  const dto = versioned(value, ["schemaVersion", "outcome", "revision", "resolution", "files"]);
  const outcome = oneOf(dto.outcome, APPROVAL_OUTCOMES);
  const revision = nullable(dto.revision, unsigned);
  const resolution = nullable(dto.resolution, item => oneOf(item, ["published", "not_published", "conflicting_submission", "unavailable"] as const));
  // Only a reconciliation follows an ambiguous commit; a revision is shown
  // only for a commit the core confirmed.
  if ((outcome === "commit_outcome_unknown") !== (resolution !== null)
      || (revision !== null) !== (outcome === "committed" || resolution === "published")) invalid();
  const files = nullable(dto.files, item => readPublication(item, APPROVAL_ROLES));
  // The callback publishes all four files before any commit.
  if ((outcome === "committed" || resolution === "published") && files?.published_roles.length !== APPROVAL_ROLES.length) invalid();
  return { schemaVersion: 1, outcome, revision, resolution, files };
}
export type HistoryRunState =
  | { schemaVersion: 1; run: null; archive_ref: null; phase: null; rejection: null; outcome: null; decision: null; approval: null; terminal: null }
  | { schemaVersion: 1; run: RunRef; archive_ref: string; phase: "running" | "awaiting_decision" | "finished";
      rejection: HistoryRunRejection | null; outcome: HistoryOutcome | null; decision: HistoryDecision | null;
      /** The last approval attempt (U-CAD-06); null before any. */
      approval: HistoryApproval | null;
      /** The job's terminal, as validation_state reports it; present exactly when finished. */
      terminal: RunOutcome | null };

/** Traces of the schema's historical profile and the input chosen for each. */
export async function historyRunTraces(schemaRef: string): Promise<HistoryTraces> {
  opaque(schemaRef);
  const dto = versioned(await exchange("history_run_traces", { schemaVersion: 1, schema_ref: schemaRef }),
    ["schemaVersion", "schema_ref", "traces", "rejection"]);
  if (dto.schema_ref !== schemaRef) invalid();
  if (dto.traces === null) return { schemaVersion: 1, schema_ref: schemaRef, traces: null, rejection: oneOf(dto.rejection, ["not_historical"] as const) };
  if (dto.rejection !== null || !Array.isArray(dto.traces) || dto.traces.length === 0) invalid();
  const traces = dto.traces.map(value => {
    const trace = versioned(value, ["schemaVersion", "trace_id", "input"]);
    return { schemaVersion: 1 as const, trace_id: schemaId(trace.trace_id), input: nullable(trace.input, readInputPreview) };
  });
  if (new Set(traces.map(t => t.trace_id)).size !== traces.length) invalid();
  return { schemaVersion: 1, schema_ref: schemaRef, traces, rejection: null };
}
/** Opens the native file dialog for one trace; Annulla keeps the earlier choice. */
export async function historyInputChoose(schemaRef: string, traceId: string): Promise<HistoryInputChoice> {
  opaque(schemaRef); boundedText(traceId);
  const dto = versioned(await exchange("history_input_choose", { schemaVersion: 1, schema_ref: schemaRef, trace_id: traceId }),
    ["schemaVersion", "schema_ref", "trace_id", "disposition", "input"]);
  if (dto.schema_ref !== schemaRef || dto.trace_id !== traceId) invalid();
  const disposition = oneOf(dto.disposition, ["selected", "cancelled"] as const);
  const input = disposition === "selected" ? readInputPreview(dto.input) : nullable(dto.input, () => invalid());
  return { schemaVersion: 1, schema_ref: schemaRef, trace_id: traceId, disposition, input };
}
/** Binds the run like the namespace check, then starts it in Rust. Absent
 * traces without the exact PROCEED consent start nothing: consent_required. */
export async function historyRunStart(schemaRef: string, archiveRef: string, submissionId: string, values: NamespaceValue[],
  policy: ReferencePolicy): Promise<HistoryRunStart> {
  opaque(schemaRef); hex32(archiveRef); boundedText(submissionId);
  if (policy !== "strict" && policy !== "continue_with_available_evidence") invalid();
  const dto = versioned(await exchange("history_run_start", { schemaVersion: 1, schema_ref: schemaRef, archive_ref: archiveRef,
    submission_id: submissionId, values: namespaceWire(values), reference_policy: policy }), ["schemaVersion", "run", "rejection"], 2);
  if (dto.run === null) return { schemaVersion: 2, run: null, rejection: oneOf(dto.rejection, START_REJECTIONS) };
  if (dto.rejection !== null) invalid();
  return { schemaVersion: 2, run: readRun(dto.run), rejection: null };
}
/** M-FLUSSI-02: Full of the prepared Analisi plan on the historical engine,
 * with the flow's archive and the automatic commit; answered as `history_run_start`. */
export async function analysisHistoryStart(planRef: string): Promise<HistoryRunStart> {
  opaque(planRef);
  const dto = versioned(await exchange("analysis_history_start", { schemaVersion: 1, plan_ref: planRef }), ["schemaVersion", "run", "rejection"], 2);
  if (dto.run === null) return { schemaVersion: 2, run: null, rejection: oneOf(dto.rejection, START_REJECTIONS) };
  if (dto.rejection !== null) invalid();
  return { schemaVersion: 2, run: readRun(dto.run), rejection: null };
}
function readHistoryOutcome(value: unknown): HistoryOutcome {
  const dto = versioned(value, ["schemaVersion", "approvable", "status", "completeness", "truncated", "non_definitive",
    "unknown_evaluations", "skipped_evaluations", "reference_completeness", "missing_origins", "cross_run", "traces", "candidate"]);
  if (typeof dto.approvable !== "boolean" || typeof dto.truncated !== "boolean" || typeof dto.non_definitive !== "boolean"
      || !Array.isArray(dto.traces) || dto.traces.length === 0) invalid();
  const traces = dto.traces.map(item => {
    const trace = versioned(item, ["schemaVersion", "trace_id", "presence", "records"]);
    const presence = oneOf(trace.presence, ["present", "absent"] as const);
    const records = nullable(trace.records, unsigned);
    if (presence === "absent" && records !== null) invalid();
    return { schemaVersion: 1 as const, trace_id: schemaId(trace.trace_id), presence, records };
  });
  const candidate = nullable(dto.candidate, item => {
    const c = versioned(item, ["schemaVersion", "state", "audit", "origins"]);
    const a = versioned(c.audit, ["schemaVersion", "inserted", "updated", "disappeared", "reactivated", "unchanged"]);
    if (!Array.isArray(c.origins)) invalid();
    return { schemaVersion: 1 as const, state: oneOf(c.state, ["validated", "already_committed"] as const),
      audit: { schemaVersion: 1 as const, inserted: unsigned(a.inserted), updated: unsigned(a.updated), disappeared: unsigned(a.disappeared),
        reactivated: unsigned(a.reactivated), unchanged: unsigned(a.unchanged) },
      origins: c.origins.map(raw => {
        const o = versioned(raw, ["schemaVersion", "year", "quarter", "reference", "responsible", "evidence_sha256", "recorded_at"]);
        return { schemaVersion: 1 as const, year: period(o.year, 1, 9999), quarter: period(o.quarter, 1, 4),
          reference: attestationText(o.reference), responsible: attestationText(o.responsible),
          evidence_sha256: hex64(o.evidence_sha256), recorded_at: attestationText(o.recorded_at) };
      }) };
  });
  // Only a core Preview is a candidate, and only a candidate is approvable.
  if (dto.approvable !== (candidate !== null)) invalid();
  return { schemaVersion: 1, approvable: dto.approvable,
    status: oneOf(dto.status, ["completed_valid", "completed_invalid", "cancelled"] as const),
    completeness: oneOf(dto.completeness, ["complete", "partial"] as const), truncated: dto.truncated,
    non_definitive: dto.non_definitive, unknown_evaluations: unsigned(dto.unknown_evaluations), skipped_evaluations: unsigned(dto.skipped_evaluations),
    reference_completeness: nullable(dto.reference_completeness, item => oneOf(item, ["complete", "partial"] as const)),
    missing_origins: unsigned(dto.missing_origins), cross_run: nullable(dto.cross_run, readCrossRun), traces, candidate };
}
/** The current historical run: phase, facts of its outcome and what ended it. */
export async function historyRunState(): Promise<HistoryRunState> {
  const dto = versioned(await exchange("history_run_state", { schemaVersion: 1 }),
    ["schemaVersion", "run", "archive_ref", "phase", "rejection", "outcome", "decision", "approval", "terminal"]);
  if (dto.run === null) {
    if (dto.archive_ref !== null || dto.phase !== null || dto.rejection !== null || dto.outcome !== null || dto.decision !== null
        || dto.approval !== null || dto.terminal !== null) invalid();
    return { schemaVersion: 1, run: null, archive_ref: null, phase: null, rejection: null, outcome: null, decision: null, approval: null, terminal: null };
  }
  const phase = oneOf(dto.phase, ["running", "awaiting_decision", "finished"] as const);
  const outcome = nullable(dto.outcome, readHistoryOutcome);
  const decision = nullable(dto.decision, item => oneOf(item, DECISIONS));
  const approval = nullable(dto.approval, readApproval);
  const terminal = nullable(dto.terminal, readOutcome);
  // The run ends with its job: finished exactly when the job is terminal.
  if ((phase === "finished") !== (terminal !== null)) invalid();
  // A decision ends a finished preview; a run awaits one only with a candidate.
  if ((decision !== null && (phase !== "finished" || outcome?.candidate == null))
      || (phase === "awaiting_decision" && outcome?.candidate == null)) invalid();
  // Approval only of a candidate; approved exactly when the core committed,
  // and an awaited decision after an attempt only once the core found it
  // not written (a new explicit decision, author 9/12).
  if (approval !== null && outcome?.candidate == null) invalid();
  if ((decision === "approved") !== (approval?.outcome === "committed")) invalid();
  if (decision === "outcome_unknown" && approval?.outcome !== "commit_outcome_unknown") invalid();
  // M-FLUSSI-02 (D-15): the automatic commit of Analisi also ends not approved
  // when its approval folder is refused, or when the read-only
  // reconciliation found the commit not written (it never retries).
  if (decision === "not_approved" && (approval === null || !(["publication_failed", "generation_conflict", "technical_failure",
    "destination_not_allowed", "destination_not_local"].includes(approval.outcome)
    || (approval.outcome === "commit_outcome_unknown" && approval.resolution === "not_published")))) invalid();
  if (phase === "awaiting_decision" && approval !== null && approval.resolution !== "not_published") invalid();
  // As the CLI and U-CAD-01 D-3: a commit closes the job as a validation;
  // no commit after an approval, or an uncertain one, as a technical failure.
  if (decision === "approved" && terminal?.kind !== "validation") invalid();
  if ((decision === "not_approved" || decision === "outcome_unknown") && terminal?.kind !== "technical_failure") invalid();
  return { schemaVersion: 1, run: readRun(dto.run), archive_ref: hex32(dto.archive_ref), phase,
    rejection: nullable(dto.rejection, item => oneOf(item, RUN_REJECTIONS)), outcome, decision, approval, terminal };
}

// History reads (U-CAD-07, HISTORY.md). A read names the archive verified now
// and only the namespace parameters; Rust binds them with the core. The
// renderer receives provenance, counts and revisions: never a record, a key
// value or a path. Diff rows leave only through Rust's native export.
const READ_REJECTIONS = CHECK_REJECTIONS;
export type HistoryReadRejection = typeof READ_REJECTIONS[number];
export type HistoryRevision = {
  schemaVersion: 1; revision: string; submission_id: string; created_at: string; validator_version: string;
  validation_mode: "full" | "local_only"; validation_status: "completed_valid" | "completed_invalid" | "cancelled";
  state: "draft" | "validated" | "approved_immutable"; proceed_consent: boolean;
  reference_data: { schemaVersion: 1; dataset_id: string; version: string }[];
  traces: { schemaVersion: 1; trace_id: string; presence: "present" | "absent"; record_count: string | null }[];
};
export type HistorySnapshotsPage =
  | { schemaVersion: 2; generation: string | null; snapshots: HistoryRevision[]; next: string | null; rejection: null }
  | { schemaVersion: 2; generation: null; snapshots: null; next: null; rejection: HistoryReadRejection };
function timestamp(value: unknown): string {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,9})?(Z|[+-]\d{2}:\d{2})$/.test(value)) invalid();
  return value;
}
function readRevision(value: unknown): HistoryRevision {
  const r = versioned(value, ["schemaVersion", "revision", "submission_id", "created_at", "validator_version", "validation_mode",
    "validation_status", "state", "proceed_consent", "reference_data", "traces"]);
  if (typeof r.proceed_consent !== "boolean" || !Array.isArray(r.reference_data) || !Array.isArray(r.traces)) invalid();
  return { schemaVersion: 1, revision: unsigned(r.revision), submission_id: schemaId(r.submission_id), created_at: timestamp(r.created_at),
    validator_version: schemaId(r.validator_version), validation_mode: oneOf(r.validation_mode, ["full", "local_only"] as const),
    validation_status: oneOf(r.validation_status, ["completed_valid", "completed_invalid", "cancelled"] as const),
    state: oneOf(r.state, ["draft", "validated", "approved_immutable"] as const), proceed_consent: r.proceed_consent,
    reference_data: r.reference_data.map(item => {
      const d = versioned(item, ["schemaVersion", "dataset_id", "version"]);
      return { schemaVersion: 1 as const, dataset_id: schemaId(d.dataset_id), version: schemaId(d.version) };
    }),
    traces: r.traces.map(item => {
      const t = versioned(item, ["schemaVersion", "trace_id", "presence", "record_count"]);
      const presence = oneOf(t.presence, ["present", "absent"] as const);
      const record_count = nullable(t.record_count, unsigned);
      if ((presence === "present") !== (record_count !== null)) invalid();
      return { schemaVersion: 1 as const, trace_id: schemaId(t.trace_id), presence, record_count };
    }) };
}
type Line = { schemaRef: string; archiveRef: string; values: NamespaceValue[] };
function lineWire(line: Line): ReadLineWire {
  opaque(line.schemaRef); hex32(line.archiveRef);
  return { schemaVersion: 1 as const, schema_ref: line.schemaRef, archive_ref: line.archiveRef, values: namespaceWire(line.values) };
}
/** One page of the line's revisions after `after`, oldest first (at most 128). */
export async function historyReadSnapshots(line: Line, after: string | null = null): Promise<HistorySnapshotsPage> {
  if (after !== null) unsigned(after);
  const dto = versioned(await exchange("history_read_snapshots", { ...lineWire(line), after }),
    ["schemaVersion", "generation", "snapshots", "next", "rejection"], 2);
  if (dto.rejection !== null) {
    if (dto.generation !== null || dto.snapshots !== null || dto.next !== null) invalid();
    return { schemaVersion: 2, generation: null, snapshots: null, next: null, rejection: oneOf(dto.rejection, READ_REJECTIONS) };
  }
  if (!Array.isArray(dto.snapshots) || dto.snapshots.length > 128) invalid();
  const generation = nullable(dto.generation, unsigned);
  const snapshots = dto.snapshots.map(readRevision);
  // Consecutive revisions after the cursor, never past the generation.
  let expected = BigInt(after ?? "0");
  for (const s of snapshots) if (BigInt(s.revision) !== ++expected) invalid();
  if (snapshots.length > 0 && (generation === null || expected > BigInt(generation))) invalid();
  const next = nullable(dto.next, unsigned);
  if (next !== null && (snapshots.length !== 128 || BigInt(next) !== expected)) invalid();
  return { schemaVersion: 2, generation, snapshots, next, rejection: null };
}

const DIFF_REASONS = [...STORAGE_REJECTIONS, "history_changed", "history_inconsistent", "no_comparable_baseline", "not_historical",
  "schema_incompatible", "revision_unknown", "technical_failure"] as const;
export type HistoryDiffReason = typeof DIFF_REASONS[number];
const DIFF_ROLES = ["audit", "audit_summary"] as const;
export type HistoryRevisionDiff = {
  schemaVersion: 1; archive_ref: string; revision: string; phase: "running" | "ready" | "failed" | "cancelled";
  reason: HistoryDiffReason | null; counts: HistoryAudit | null;
  traces: { schemaVersion: 1; trace_id: string; presence: "present" | "absent"; baseline_revision: string | null }[] | null;
  export: HistoryPublication<typeof DIFF_ROLES[number]> | null;
};
/** Asks Rust to compute the diff of a committed revision on its worker. */
export async function historyReadDiff(line: Line, revision: string)
  : Promise<{ schemaVersion: 2; started: boolean; rejection: HistoryReadRejection | "revision_unknown" | null }> {
  unsigned(revision);
  const dto = versioned(await exchange("history_read_diff", { ...lineWire(line), revision }), ["schemaVersion", "started", "rejection"], 2);
  if (typeof dto.started !== "boolean") invalid();
  const rejection = nullable(dto.rejection, item => oneOf(item, [...READ_REJECTIONS, "revision_unknown"] as const));
  if (dto.started !== (rejection === null)) invalid();
  return { schemaVersion: 2, started: dto.started, rejection };
}
function readDiff(value: unknown): HistoryRevisionDiff {
  const d = versioned(value, ["schemaVersion", "archive_ref", "revision", "phase", "reason", "counts", "traces", "export"]);
  const phase = oneOf(d.phase, ["running", "ready", "failed", "cancelled"] as const);
  const reason = nullable(d.reason, item => oneOf(item, DIFF_REASONS));
  const counts = nullable(d.counts, item => {
    const a = versioned(item, ["schemaVersion", "inserted", "updated", "disappeared", "reactivated", "unchanged"]);
    return { schemaVersion: 1 as const, inserted: unsigned(a.inserted), updated: unsigned(a.updated), disappeared: unsigned(a.disappeared),
      reactivated: unsigned(a.reactivated), unchanged: unsigned(a.unchanged) };
  });
  const traces = nullable(d.traces, item => {
    if (!Array.isArray(item)) invalid();
    return item.map(raw => {
      const t = versioned(raw, ["schemaVersion", "trace_id", "presence", "baseline_revision"]);
      return { schemaVersion: 1 as const, trace_id: schemaId(t.trace_id), presence: oneOf(t.presence, ["present", "absent"] as const),
        baseline_revision: nullable(t.baseline_revision, unsigned) };
    });
  });
  const exported = nullable(d.export, item => readPublication(item, DIFF_ROLES));
  // Counts exist exactly when ready; a reason exactly when failed; only a ready diff is exported.
  if ((phase === "ready") !== (counts !== null) || (phase === "ready") !== (traces !== null)
      || (phase === "failed") !== (reason !== null) || (exported !== null && phase !== "ready")) invalid();
  return { schemaVersion: 1, archive_ref: hex32(d.archive_ref), revision: unsigned(d.revision), phase, reason, counts, traces, export: exported };
}
async function diffState(operation: "history_read_diff_state" | "history_read_diff_cancel"): Promise<HistoryRevisionDiff | null> {
  const dto = versioned(await exchange(operation, { schemaVersion: 1 }), ["schemaVersion", "diff"]);
  return nullable(dto.diff, readDiff);
}
export function historyReadDiffState(): Promise<HistoryRevisionDiff | null> {
  return diffState("history_read_diff_state");
}
export function historyReadDiffCancel(): Promise<HistoryRevisionDiff | null> {
  return diffState("history_read_diff_cancel");
}
const DIFF_EXPORT_REASONS = ["native_selection_cancelled", "native_confirmation_declined", "destination_not_allowed"] as const;
export type HistoryDiffExport = { schemaVersion: 1; disposition: "published" | "failed" | "not_requested";
  reason: typeof DIFF_EXPORT_REASONS[number] | null; export: HistoryPublication<typeof DIFF_ROLES[number]> | null };
/** Native export of the ready diff's rows and summary; Rust asks every question. */
export async function historyReadDiffExport(archiveRef: string, revision: string): Promise<HistoryDiffExport> {
  hex32(archiveRef); unsigned(revision);
  const dto = versioned(await exchange("history_read_diff_export", { schemaVersion: 1, archive_ref: archiveRef, revision }),
    ["schemaVersion", "disposition", "reason", "export"]);
  const disposition = oneOf(dto.disposition, ["published", "failed", "not_requested"] as const);
  const reason = nullable(dto.reason, item => oneOf(item, DIFF_EXPORT_REASONS));
  const exported = nullable(dto.export, item => readPublication(item, DIFF_ROLES));
  if ((disposition === "not_requested") !== (reason !== null) || (disposition === "not_requested") !== (exported === null)
      || (disposition === "published" && exported?.published_roles.length !== DIFF_ROLES.length)) invalid();
  return { schemaVersion: 1, disposition, reason, export: exported };
}

const RECORD_INVALID = ["component_too_long", "component_missing", "component_not_ascii"] as const;
const RECORD_REJECTIONS = [...READ_REJECTIONS, "not_declared", "history_changed"] as const;
export type HistoryRecordLookup =
  | { schemaVersion: 2; disposition: "found"; reason: null; field_id: null; generation: string;
      occurrence: { schemaVersion: 1; revision: string; submission_id: string; created_at: string; current: boolean } }
  | { schemaVersion: 2; disposition: "not_found"; reason: null; field_id: null; generation: string | null; occurrence: null }
  | { schemaVersion: 2; disposition: "cancelled"; reason: null; field_id: null; generation: null; occurrence: null }
  | { schemaVersion: 2; disposition: "invalid"; reason: typeof RECORD_INVALID[number]; field_id: string; generation: null; occurrence: null }
  | { schemaVersion: 2; disposition: "rejected"; reason: typeof RECORD_REJECTIONS[number]; field_id: null; generation: null; occurrence: null };
/** Looks a record of `traceId` up by its key, typed in Rust's native dialog. */
export async function historyReadRecord(line: Line, traceId: string): Promise<HistoryRecordLookup> {
  boundedText(traceId);
  const dto = versioned(await exchange("history_read_record", { ...lineWire(line), trace_id: traceId }),
    ["schemaVersion", "disposition", "reason", "field_id", "occurrence", "generation"], 2);
  const disposition = oneOf(dto.disposition, ["found", "not_found", "cancelled", "invalid", "rejected"] as const);
  const generation = nullable(dto.generation, unsigned);
  const none = { schemaVersion: 2 as const, reason: null, field_id: null, occurrence: null };
  const quiet = dto.reason === null && dto.field_id === null && dto.occurrence === null;
  switch (disposition) {
    case "found": {
      if (dto.reason !== null || dto.field_id !== null || generation === null) invalid();
      const o = versioned(dto.occurrence, ["schemaVersion", "revision", "submission_id", "created_at", "current"]);
      if (typeof o.current !== "boolean") invalid();
      const revision = unsigned(o.revision);
      // The last occurrence is current exactly when it is the generation.
      if (BigInt(revision) > BigInt(generation) || o.current !== (revision === generation)) invalid();
      return { schemaVersion: 2, disposition, reason: null, field_id: null, generation,
        occurrence: { schemaVersion: 1, revision, submission_id: schemaId(o.submission_id), created_at: timestamp(o.created_at), current: o.current } };
    }
    case "not_found":
      if (!quiet) invalid();
      return { ...none, disposition, generation };
    case "cancelled":
      if (!quiet || generation !== null) invalid();
      return { ...none, disposition, generation: null };
    case "invalid":
      if (dto.occurrence !== null || generation !== null) invalid();
      return { schemaVersion: 2, disposition, reason: oneOf(dto.reason, RECORD_INVALID), field_id: schemaId(dto.field_id),
        generation: null, occurrence: null };
    case "rejected":
      if (dto.field_id !== null || dto.occurrence !== null || generation !== null) invalid();
      return { ...none, disposition, reason: oneOf(dto.reason, RECORD_REJECTIONS), generation: null };
  }
}

type XlsxTrace = { id: Preview; fields: string; bytes: string; keys: Preview };
export type XlsxState =
  | { phase: "cancelled" }
  | { phase: "working" | "saved"; token: string }
  | { phase: "failed"; token: string; message: string }
  | { phase: "preview"; token: string; sheet: Preview; cached: string; traces: XlsxTrace[]; traceCount: string;
      missing: { row: string; name: Preview }[]; missingOffset: string; missingCount: string }
  | { phase: "ready"; token: string; flow: string; version: string; existing: string[] };

/** No native path crosses the bridge. Only the current phase's reference
 * can authorize a transition; save cannot carry a modified schema. */
export async function xlsx<K extends "xlsx_choose" | "xlsx_state" | "xlsx_cancel" | "xlsx_prepare" | "xlsx_save">(operation: K, input: RequestPayloads[K]): Promise<XlsxState> {
  const dto = await exchange(operation, input);
  const phase = dto.phase;
  if (phase === "cancelled") {
    exact(dto, ["schemaVersion", "phase"]);
    if (operation !== "xlsx_choose" && operation !== "xlsx_cancel") invalid();
    return { phase };
  }
  const token = opaque(dto.import_ref);
  const base = ["schemaVersion", "phase", "import_ref"];
  if (operation === "xlsx_cancel" || (operation !== "xlsx_state" && phase !== "working")) invalid();
  if (operation === "xlsx_state" && "import_ref" in input && input.import_ref !== token) invalid();
  if (phase === "working" || phase === "saved") {
    exact(dto, base);
    return { phase, token };
  }
  if (phase === "failed") {
    exact(dto, [...base, "message"]);
    return { phase, token, message: text(dto.message) };
  }
  if (phase === "ready") {
    exact(dto, [...base, "flow", "version", "existing"]);
    if (!Array.isArray(dto.existing)) invalid();
    return { phase, token, flow: text(dto.flow), version: text(dto.version), existing: dto.existing.map(text) };
  }
  if (phase !== "preview") invalid();
  exact(dto, [...base, "sheet", "cached", "traces", "trace_count", "missing", "missing_offset", "missing_count"]);
  if (!Array.isArray(dto.traces) || !dto.traces.length || !Array.isArray(dto.missing)) invalid();
  const traceCount = unsigned(dto.trace_count), missingOffset = unsigned(dto.missing_offset), missingCount = unsigned(dto.missing_count);
  if (BigInt(traceCount) < BigInt(dto.traces.length) || BigInt(missingOffset) + BigInt(dto.missing.length) > BigInt(missingCount)
      || ("missing_offset" in input && input.missing_offset !== missingOffset)) invalid();
  return { phase, token, sheet: readPreview(dto.sheet), cached: unsigned(dto.cached), traceCount, missingOffset, missingCount,
    traces: dto.traces.map(item => {
      const trace = versioned(item, ["schemaVersion", "id", "fields", "bytes", "keys"], 2);
      return { id: readPreview(trace.id), fields: unsigned(trace.fields), bytes: unsigned(trace.bytes), keys: readPreview(trace.keys) };
    }),
    missing: dto.missing.map(item => {
      const field = versioned(item, ["schemaVersion", "row", "name"], 2);
      return { row: unsigned(field.row), name: readPreview(field.name) };
    }) };
}

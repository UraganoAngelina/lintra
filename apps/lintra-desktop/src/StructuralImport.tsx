import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { errorText, xlsx, IpcError, type XlsxState } from "./ipc";
import { PreviewText } from "./Results";
import { POLL_MS } from "./run";

/** Fields without a type in one page of the preview, as Rust pages them. */
const MISSING_PAGE = 64n;

/** A modal keeps the selection stable until publication. Only explicit
 * actions prepare or save; polling can never repeat a publication. */
export function StructuralImport({ held, refresh }: { held: boolean; refresh: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [state, setState] = useState<XlsxState | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  const [flow, setFlow] = useState("");
  const [date, setDate] = useState("");
  const [types, setTypes] = useState<Record<string, string>>({});
  const [confirmed, setConfirmed] = useState(false);
  const [saved, setSaved] = useState("");
  const progress = useRef<HTMLParagraphElement>(null);
  const visible = Boolean(error || state);
  useLayoutEffect(() => {
    const element = dialog.current;
    if (visible && element && !element.open) element.showModal();
    return () => { if (element?.open) element.close(); };
  }, [visible]);
  const request = async (work: Promise<XlsxState>) => {
    setPending(true);
    try {
      const result = await work;
      setState(result.phase === "cancelled" ? null : result);
    } catch (reason) { setError(errorText(reason)); }
    finally { setPending(false); }
  };
  const working = state?.phase === "working" ? state.token : null;
  useEffect(() => {
    if (!working) return;
    let live = true;
    let timer: ReturnType<typeof setTimeout>;
    const poll = async () => {
      try {
        const result = await xlsx("xlsx_state", { schemaVersion: 2, import_ref: working, missing_offset: "0" });
        if (!live) return;
        if (result.phase === "working") timer = setTimeout(poll, POLL_MS);
        else if (result.phase === "saved") {
          setSaved(`Schema ${flow} salvato. Scegli il flusso e la versione nell’elenco aggiornato.`);
          setState(null);
          refresh();
        } else setState(result);
      } catch (reason) {
        if (!live) return;
        // A busy gate is transient. Retry only the read, never the action.
        if (reason instanceof IpcError && reason.code === "IPC_BUSY") timer = setTimeout(poll, POLL_MS);
        else setError(errorText(reason));
      }
    };
    timer = setTimeout(poll, POLL_MS);
    return () => { live = false; clearTimeout(timer); };
  }, [working]);
  function close() {
    if (pending) return;
    if (error) { setError(""); setState(null); return; }
    if (!state || working || state.phase === "cancelled") return;
    void request(xlsx("xlsx_cancel", { schemaVersion: 1, import_ref: state.token }));
  }
  const collision = state?.phase === "ready" && state.existing.length > 0;
  const chosen = Object.values(types).filter(Boolean).length;
  const paged = state?.phase === "preview" && BigInt(state.missingCount) > MISSING_PAGE;
  // The choices of the other pages stay in `types`; the focus goes to the line
  // that says which fields are shown.
  const turn = async (offset: bigint) => {
    if (state?.phase !== "preview") return;
    await request(xlsx("xlsx_state", { schemaVersion: 2, import_ref: state.token, missing_offset: offset.toString() }));
    progress.current?.focus();
  };
  return <>
    <button className="secondary" type="button" disabled={held || pending} onClick={() => {
      setFlow(""); setDate(""); setTypes({}); setConfirmed(false); setSaved("");
      void request(xlsx("xlsx_choose", { schemaVersion: 1 }));
    }}>Importa XLSX</button>
    {saved && <p role="status">{saved}</p>}
    {visible && <dialog ref={dialog} className="budget-dialog xlsx-dialog" aria-labelledby="xlsx-title"
      onCancel={event => { event.preventDefault(); close(); }}>
      <h2 id="xlsx-title">Importa la struttura del flusso</h2>
      {error || state?.phase === "failed" ? <p role="alert">{error || (state?.phase === "failed" && state.message)}</p>
        : working ? <p role="status">Operazione in corso…</p> : <>
          <p>Lintra verifica lunghezze, posizioni, tipi e campi obbligatori. In Full verifica anche l’unicità delle chiavi per tracciato. I campi NBB sono facoltativi. Condizioni, regole normative e storico restano esclusi.</p>
          {state?.phase === "preview" && <>
            <h3>Foglio «<PreviewText preview={state.sheet} />»</h3>
            <table><thead><tr><th>Tracciato</th><th>Campi</th><th>Byte</th><th>Chiave</th></tr></thead>
              <tbody>{state.traces.map((t, index) => <tr key={index}><td><PreviewText preview={t.id} /></td><td>{t.fields}</td><td>{t.bytes}</td><td><PreviewText preview={t.keys} /></td></tr>)}</tbody>
            </table>
            {BigInt(state.traceCount) > BigInt(state.traces.length) && <p>Elenco dei primi {state.traces.length} tracciati su {state.traceCount}.</p>}
            {state.cached !== "0" && <p>Per {state.cached} coordinate Lintra usa il risultato salvato nel file, senza ricalcolare le formule.</p>}
            <div className="fields">
              <label className="field">Codice del flusso<input id="xlsx-flow" type="text" value={flow} maxLength={255} onChange={e => setFlow(e.target.value)} /></label>
              <label className="field">Data normativa<input id="xlsx-date" type="text" placeholder="AAAA-MM o AAAA-MM-GG" value={date} maxLength={10} onChange={e => setDate(e.target.value)} /></label>
              {state.missing.map(f => <label key={f.row} className="field"><span>Tipo mancante alla riga {f.row} (<PreviewText preview={f.name} />)</span>
                <select id={`xlsx-type-${f.row}`} value={types[f.row] ?? ""} onChange={e => setTypes({ ...types, [f.row]: e.target.value })}>
                  <option value="">Scegli il tipo</option><option value="AN">AN (testo)</option><option value="N">N (cifre)</option><option value="D">D (data GGMMAAAA)</option>
                </select></label>)}
            </div>
            {paged && <>
              <p role="status" ref={progress} tabIndex={-1}>Campi senza tipo {(BigInt(state.missingOffset) + 1n).toString()}–{(BigInt(state.missingOffset) + BigInt(state.missing.length)).toString()} di {state.missingCount}. Tipi scelti: {chosen}.</p>
              <div className="dialog-actions">
                <button type="button" disabled={pending || state.missingOffset === "0"} onClick={() => turn(BigInt(state.missingOffset) - MISSING_PAGE)}>Campi precedenti</button>
                <button type="button" disabled={pending || BigInt(state.missingOffset) + BigInt(state.missing.length) >= BigInt(state.missingCount)}
                  onClick={() => turn(BigInt(state.missingOffset) + MISSING_PAGE)}>Campi successivi</button>
              </div>
            </>}
          </>}
          {state?.phase === "ready" && <>
            <p>Salverai <strong>{state.flow}</strong> nella versione <strong>{state.version}</strong>.</p>
            {collision && <><p>Versioni già presenti per il flusso {state.flow} — {state.existing.join(", ")}.</p>
              <label><input type="checkbox" checked={confirmed} onChange={e => setConfirmed(e.target.checked)} /> Confermo l’aggiunta della nuova versione. Le precedenti restano disponibili.</label></>}
          </>}
        </>}
      <div className="dialog-actions">
        <button type="button" disabled={pending || Boolean(working && !error)} onClick={close}>{error || state?.phase === "failed" ? "Chiudi" : "Annulla"}</button>
        {!error && state?.phase === "preview" && <button className="primary" type="button"
          disabled={pending || !flow.trim() || !date || BigInt(chosen) !== BigInt(state.missingCount)}
          onClick={() => void request(xlsx("xlsx_prepare", { schemaVersion: 1, import_ref: state.token, flow, date,
            types: Object.entries(types).map(([row, kind]) => ({ schemaVersion: 1, row, kind })) }))}>Verifica schema</button>}
        {!error && state?.phase === "ready" && <button className="primary" type="button" disabled={pending || (collision && !confirmed)}
          onClick={() => void request(xlsx("xlsx_save", { schemaVersion: 1, import_ref: state.token, confirm_existing: confirmed }))}>Salva schema</button>}
      </div>
    </dialog>}
  </>;
}

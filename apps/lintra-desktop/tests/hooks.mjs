// The React hooks one function component needs, for driving a real hook in
// Node without a DOM (Codex R2-01 of M-FLUSSI-05): state and refs persist
// across renders, effects never run, so the test calls the actions itself.
export { Fragment } from "react";

let slots = [];
let cursor = 0;

export function useState(initial) {
  const slot = slots[cursor++] ??= { value: typeof initial === "function" ? initial() : initial };
  return [slot.value, update => { slot.value = typeof update === "function" ? update(slot.value) : update; }];
}
export function useRef(initial) {
  return slots[cursor++] ??= { current: initial };
}
export function useEffect() {}

/** A fresh component whose first `useState` starts at `state`: each call of
 * the returned function is one render. */
export function mount(hook, state) {
  slots = [{ value: state }];
  return () => { cursor = 0; return hook(); };
}

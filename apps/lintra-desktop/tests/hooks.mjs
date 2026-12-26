// The React hooks one function component needs, for driving a real hook in
// Node without a DOM (Codex R2-01 of M-FLUSSI-05): state and refs persist
// across renders. Under `mount` effects never run, so the test calls the
// actions itself; under `live` they run as React runs them (T-UR-099).
export { Fragment } from "react";

let slots = [];
let cursor = 0;

export function useState(initial) {
  const slot = slots[cursor++] ??= { value: typeof initial === "function" ? initial() : initial };
  return [slot.value, update => {
    const next = typeof update === "function" ? update(slot.value) : update;
    if (!Object.is(next, slot.value)) { slot.value = next; dirty = true; }
  }];
}
export function useRef(initial) {
  return slots[cursor++] ??= { current: initial };
}
let queue = null;
let dirty = false;
export function useEffect(effect, deps) {
  if (queue === null) return;
  const slot = slots[cursor++] ??= {};
  if (slot.deps && deps.every((value, index) => Object.is(value, slot.deps[index]))) return;
  slot.deps = deps;
  queue.push(() => { slot.cleanup?.(); slot.cleanup = effect(); });
}
export function useLayoutEffect() {}
export function useReducer(reduce, initial) {
  const slot = slots[cursor++] ??= { value: initial };
  return [slot.value, event => { slot.value = reduce(slot.value, event); dirty = true; }];
}

/** A fresh component with its effects: each call renders with `args` until
 * nothing changes and returns the last value; `live.end` unmounts it. */
export function live(hook) {
  slots = [];
  const own = slots;
  const render = (...args) => {
    slots = own;
    let value;
    do {
      dirty = false; cursor = 0; queue = [];
      value = hook(...args);
      const effects = queue;
      queue = null;
      effects.forEach(run => run());
    } while (dirty);
    return value;
  };
  render.end = () => own.forEach(slot => slot.cleanup?.());
  return render;
}

/** A fresh component whose first `useState` starts at `state`: each call of
 * the returned function is one render. */
export function mount(hook, state) {
  slots = [{ value: state }];
  return () => { cursor = 0; return hook(); };
}

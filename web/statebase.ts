/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The XTM (Ward-Beck XTM console)'s client of the STATEBASE (this repository's rust/, in the Tap as modules/Statebase.WBSps.ca, /api/statebase).
 *
 * Why: the user asked for one copy of the names and picks (user, 2026-12-09: "the channel names and selected
 * placement should be only 1 copy on the state a base", "the want and get", "a modules that just handles the state
 * the pipe growing thing... this is the statebase").
 *
 * What the user names and picks lives one time, in the Tap. Each window and each machine sees the same.
 * - The views still read the shared keys (SHARED) from this browser's localStorage.
 * - A write of a shared key is a WANT that goes to the statebase.
 * - The client reads the pipe (GET ?since=1) and writes each change into this window's localStorage. Then it sends
 *   STATE_EVENT (the keys in its detail), so that the views draw again.
 * - Without the Tap, the browser's own copy is used, as before. When the Tap comes, the Tap's copy wins. The client
 *   gives the Tap each key that only this browser has.
 *
 * The shell re-exports this file as src/state/statebase.ts. src/app.ts calls `startStatebase`; the views call
 * `onState`. index.ts (the face) reads `statebase`.
 */

/** The Tap's address. */
import { tapBase } from '../../src/core/tap-base';
const DAEMON = tapBase();
/** The keys that the statebase holds: the placement on the map, its inputs, the field picked in SPORTS and PLACES, each
 *  name and tape, the router's picks, the INTERCOM's key assignments, the POOL MANAGER's times. The picked field (user, 2026-12-13: "the
 *  placement changes but the sets dont move", "they mis align"): one place for the core, in every window. */
const SHARED = [/^xtm\.placement\.(v1|inputs)$/, /^xtm\.(sports|places)\.pick$/, /\.names$/, /\.(tapes|tapecols|tapeink)$/, /^wr\.(fallback|rowRx)$/, /^xtm\.coms\.keys$/, /^xtm\.pool\.(seen|touched)$/];
/** The window event for a change of shared keys (`detail.keys`). Why: the views listen for it (`onState`). */
export const STATE_EVENT = 'xtm-state';
/** Tells if key `key` is a shared key. Why: only shared keys go to the statebase; other keys stay in this browser. */
export const isShared = (key: string) => SHARED.some((pattern) => pattern.test(key));

/** The last revision that this window read. */
let revision = 0;
/** True while the Tap answers. */
let online = false;
/**
 * One change in the pipe as this window read it: the revision, the key, the value and the time (milliseconds) it came.
 *
 * Why: the STATE-A-BASE face shows the pipe as it grows.
 */
export interface PipeRow { rev: number; key: string; value: unknown; at: number }
/** The latest changes, newest first. */
const pipe: PipeRow[] = [];
/** The maximum number of rows kept in `pipe`. */
const PIPE_MOST_ROWS = 64;
/** The state that the face shows: the revision, the Tap's state, the pipe and the keys. Why: index.ts draws it. */
export const statebase = {
  get rev() { return revision; },
  get online() { return online; },
  get pipe(): readonly PipeRow[] { return pipe; },
  /** Gives the shared keys in this window's localStorage, sorted. */
  keys(): string[] { const sharedKeys: string[] = []; for (let storageIndex = 0; storageIndex < localStorage.length; storageIndex++) { const key = localStorage.key(storageIndex)!; if (isShared(key)) sharedKeys.push(key); } return sharedKeys.sort(); },
};
/** True while the client writes a change from the statebase. Why: that write must not go back as a want. */
let applying = false;
/** The browser's own setItem and removeItem. Why: `startStatebase` replaces them; `apply` writes with these. */
const setRaw = Storage.prototype.setItem, removeRaw = Storage.prototype.removeItem;

/** Reads stored text as JSON (JavaScript Object Notation), or keeps it as text. Why: localStorage holds text; the statebase holds JSON. */
const parse = (text: string): unknown => { try { return JSON.parse(text); } catch { return text; } };
/** Writes a value as stored text (a string stays as it is). Why: the reverse of `parse`. */
const raw = (value: unknown): string => (typeof value === 'string' ? value : JSON.stringify(value));

/**
 * Sends a want (keys to values, `null` removes) to the statebase. It does nothing while the Tap does not answer.
 *
 * Why: a write of a shared key in one window must reach every other window and machine.
 */
function want(body: Record<string, unknown>): void {
  if (!online) return;
  void fetch(`${DAEMON}/api/statebase`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
    .then((response) => response.json()).catch(() => {});
}

/**
 * Writes the statebase's values into this window's localStorage, then sends STATE_EVENT.
 *
 * Why: the views read localStorage. The event tells them to draw again. `applying` stops the writes from going back.
 */
function apply(values: Record<string, unknown>): void {
  const keys = Object.keys(values).filter(isShared);
  if (!keys.length) return;
  applying = true;
  try {
    for (const key of keys) {
      const value = values[key];
      if (value === null) removeRaw.call(localStorage, key);
      else if (localStorage.getItem(key) !== raw(value)) setRaw.call(localStorage, key, raw(value));
    }
  } catch { /* A private window can refuse the write. */ } finally { applying = false; }
  window.dispatchEvent(new CustomEvent(STATE_EVENT, { detail: { keys } }));
}

/** Adds each shared change to the top of `pipe` (at most PIPE_MOST_ROWS rows). Why: the face shows the pipe. */
function log(values: Record<string, unknown>, at: number): void {
  for (const [key, value] of Object.entries(values)) if (isShared(key)) pipe.unshift({ rev: at, key, value, at: Date.now() });
  pipe.length = Math.min(pipe.length, PIPE_MOST_ROWS);
}

/**
 * Reads the statebase one time and applies the changes.
 *
 * Why: this is how a change in another window or machine comes to this window. On the first read, the Tap's copy
 * wins, and the keys that only this browser has go to the Tap. A failed read sets `online` to false.
 */
async function pull(): Promise<void> {
  try {
    const first = !online;
    // Use one steady request on the page's flow. The Tap sends it only when it changes. since=1 carries the removed
    // keys as null. Do not hold a long poll: it took one of the browser's six connections to the Tap
    // (user, 2026-12-09: "no tap for a few seconds").
    const reply = await (await fetch(`${DAEMON}/api/statebase${first ? '' : '?since=1'}`)).json() as { rev: number; values: Record<string, unknown> };
    if (!first && reply.rev === revision) { online = true; return; }
    online = true;
    if (first) {
      // The Tap's copy wins. Give the Tap the keys that only this browser has.
      const mine: Record<string, unknown> = {};
      for (let storageIndex = 0; storageIndex < localStorage.length; storageIndex++) {
        const key = localStorage.key(storageIndex)!;
        if (isShared(key) && !(key in reply.values)) mine[key] = parse(localStorage.getItem(key)!);
      }
      if (Object.keys(mine).length) want(mine);
    }
    // Apply only the values that are not the same as this window's copy. The flow carries the full list at each change.
    const changed = Object.fromEntries(Object.entries(reply.values).filter(([key, value]) => isShared(key) && localStorage.getItem(key) !== (value === null ? null : raw(value))));
    if (reply.rev !== revision) log(changed, reply.rev);
    revision = reply.rev;
    apply(changed);
  } catch {
    online = false;
  }
}

/** The shared keys written in this window during this turn, or null. */
let local: Set<string> | null = null;
/**
 * Tells the other views of this window at once that key `key` changed. It sends one STATE_EVENT for each turn.
 *
 * Why: a change must show on each copy of a rack at once, as a fader's move does (user, 2026-12-10: "colour changes
 * needs to be pushed like fader changes"). Before, a tape coloured on one monitor's rack kept the old colour on the
 * other monitors until the Tap's next reply.
 */
function tell(key: string): void {
  if (!local) {
    local = new Set();
    queueMicrotask(() => { const keys = [...local!]; local = null; window.dispatchEvent(new CustomEvent(STATE_EVENT, { detail: { keys } })); });
  }
  local.add(key);
}

/**
 * Starts the client: each write of a shared key becomes a want, and the client reads the pipe each second.
 *
 * Why: src/app.ts calls this one time at start (through src/state/statebase.ts).
 */
export function startStatebase(): void {
  Storage.prototype.setItem = function (this: Storage, key: string, value: string) {
    setRaw.call(this, key, value);
    if (this === localStorage && !applying && isShared(key)) { want({ [key]: parse(value) }); tell(key); }
  };
  Storage.prototype.removeItem = function (this: Storage, key: string) {
    removeRaw.call(this, key);
    if (this === localStorage && !applying && isShared(key)) { want({ [key]: null }); tell(key); }
  };
  // Read the pipe each second. While the page is hidden, read it each 10 seconds.
  void pull();
  window.setInterval(() => { if (!document.hidden || Date.now() % 10_000 < 1000) void pull(); }, 1000);
}

/**
 * Calls `callback` when a key that `test` picks changes (from the statebase, another window or another machine).
 *
 * Why: a view that shows shared keys (the tapes, the placement, the names) must draw again after a change.
 * It returns true, so that a caller can use it in a field initializer.
 */
export function onState(test: (key: string) => boolean, callback: () => void): true {
  window.addEventListener(STATE_EVENT, (stateEvent) => { if ((stateEvent as CustomEvent).detail.keys.some(test)) callback(); });
  return true;
}

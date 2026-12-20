/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M749S STATE-A-BASE: the face of the statebase. It is one module, four modules wide, in TIMING → STATE-A-BASE
 * (it was in SCIENCE).
 *
 * Why: the user asked for a module that shows the state (user, 2026-12-09: "i would like a modules that just handles
 * the state the pipe growing thing... this is the statebase", "STATE-A-BASE").
 *
 * - The red screen shows the revision (REV) and the number of keys (KEYS).
 * - Under it, the pipe grows: each change as it came (its revision, its key, its value), newest on top.
 * - A window without the Tap shows NO TAP and keeps its own copy.
 *
 * src/app.ts builds this view in #statebaseStage. The state comes from statebase.ts.
 */

import { setDotName } from '../../src/views/xtm/lib/dot-name';
import { shownFrames } from '../../src/modules/visible-loop';
import { statebase } from './statebase';

/** The number of pipe rows on the screen. */
const ROWS = 10;
/** The number of characters in a row's key and value. */
const COLUMNS = 28;

/** Gives a value as short text (at most 40 characters; `null` is "— gone"). Why: a row has space for one short line. */
const short = (value: unknown): string => {
  const text = value === null ? '— gone' : typeof value === 'string' ? value : JSON.stringify(value);
  return text.length > 40 ? `${text.slice(0, 39)}…` : text;
};

/**
 * The STATE-A-BASE module.
 *
 * Why: src/app.ts needs one object that builds the module and draws it while it shows.
 */
export class StatebaseView {
  /** The last state drawn: the revision, or −2 for NO TAP. −1 before the first draw. */
  private seen = -1;
  constructor(private element: HTMLElement) {}

  /** Writes the module into the element and starts the draw loop. Why: src/app.ts calls it one time at start. */
  build(): this {
    this.element.innerHTML = `<div class="wbs-bay sb-bay">
      <section class="wbs-mod sb-mod" aria-label="M749S STATE-A-BASE: the console's one copy of names and picks">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M749S</span></div>
        <div class="sb-head"><span class="sb-lbl">REV</span><span class="sb-rev" data-sb="rev"></span><span class="sb-lbl">KEYS</span><span class="sb-rev" data-sb="keys"></span></div>
        <div class="sb-pipe">${Array.from({ length: ROWS }, (_, rowIndex) => `<div class="sb-row" data-sb-row="${rowIndex}"><span class="sb-n"></span><span class="sb-k"></span></div>`).join('')}</div>
        <div class="wbs-mod-does">STATE-A-BASE</div>
      </section></div>`;
    shownFrames(this.element, () => this.paint());
    return this;
  }

  /**
   * Draws the screen and the rows.
   *
   * Why: "lazy off screen". `shownFrames` calls this only while the module shows, and it draws only when the
   * revision or the Tap's state changed.
   */
  private paint(): void {
    const key = statebase.online ? statebase.rev : -2;
    if (key === this.seen) return;
    this.seen = key;
    setDotName(this.element.querySelector('[data-sb="rev"]'), statebase.online ? String(statebase.rev) : 'NO TAP', 8, statebase.online ? 'red' : 'yellow');
    setDotName(this.element.querySelector('[data-sb="keys"]'), String(statebase.keys().length), 4);
    this.element.querySelectorAll<HTMLElement>('[data-sb-row]').forEach((rowElement) => {
      const pipeRow = statebase.pipe[+rowElement.dataset.sbRow!];
      setDotName(rowElement.querySelector('.sb-n'), pipeRow ? String(pipeRow.rev) : '', 5, 'yellow');
      setDotName(rowElement.querySelector('.sb-k'), pipeRow ? `${pipeRow.key} ${short(pipeRow.value)}` : '', COLUMNS);
      rowElement.title = pipeRow ? `${pipeRow.key} = ${pipeRow.value === null ? '(gone)' : JSON.stringify(pipeRow.value)} · rev ${pipeRow.rev} · ${new Date(pipeRow.at).toLocaleTimeString()}` : '';
    });
  }
}

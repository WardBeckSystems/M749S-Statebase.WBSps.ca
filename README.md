# M749S STATE-A-BASE: the console's one copy of names and picks

Statebase.WBSps.ca is the Ward-Beck module that only handles state. What the user names and picks lives one time,
here. Each window and each machine on one Tap sees the same copy.

- The XTM shows it under **CAPTURE → STATE-A-BASE**.
- The number comes from the M749 Status Control and Memory Cancel module of the archive. S is for state.
- The Ward-Beck Audio Tap runs it (`/api/statebase`, crate `wbs-statebase`).
- The user asked for it (user, 2026-12-09: "the channel names and selected placement should be only 1 copy on the
  state a base", "the want and get", "i would like a modules that just handles the state the pipe growing thing...
  this is the statebase").

| Word | What it is |
|---|---|
| **want** | `POST /api/statebase {key: value \| null, …}` → `{rev}`. A change that a client asks for. `null` removes the key. |
| **get** | `GET /api/statebase` → `{rev, values}`: everything that is. |
| **the pipe** | `GET /api/statebase?since=<rev>` → only the changes after that revision. A removed key comes as `null`. |

These keys from the XTM are in the statebase today (`SHARED` in `web/statebase.ts`):

- The placement picked on the map, and its inputs (`xtm.placement.v1`, `xtm.placement.inputs`).
- Each masking tape: text, colour, ink (`*.tapes`, `*.tapecols`, `*.tapeink`).
- Each position name (`*.names`).
- The router's fall-backs and receiver picks (`wr.fallback`, `wr.rowRx`).

The Tap keeps the values in `statebase.json` beside its log. Thus a `.WBS` console file carries them.

## Controls

The M749S is four modules wide. It has no keys.

| Control | What it does |
|---|---|
| REV | Red screen: the last revision of the statebase. **NO TAP** (yellow) when the Tap does not answer. |
| KEYS | Red screen: the number of shared keys in this window. |
| The pipe | 10 rows: each change as it came (its revision, its key, its value), newest on top. A removed key shows `— gone`. Point at a row to see the full value and the time. |

Without the Tap, the XTM uses the browser's own copy, as before. When the Tap comes, the Tap's copy wins, and the
browser gives the Tap each key that only the browser has.

## API

```
GET  /api/statebase                    {rev, values: {key: value}}            everything
GET  /api/statebase?since=n            {rev, values: {key: value | null}}     only the changes after revision n
GET  /api/statebase?since=n&wait=ms    the same, held until a change comes (max. 30 s)
POST /api/statebase                    {key: value | null, …}  (the want)  →  {rev}
```

- One want gets one revision. A want that changes nothing gets no revision.
- The Tap ignores a key that is empty or longer than 200 bytes.
- `GET /api/plugins` lists one device: `store` (kind `state-store`), with `rev`, `keys` and `file`.

## Files

| File | Job |
|---|---|
| `rust/src/lib.rs` | The one shared copy, its file `statebase.json`, the long poll and the device |
| `rust/src/base.rs` | The pipe: the want and the get, with revisions (no file, no lock) |
| `rust/src/plugin.rs` | The plugin for the Tap host: the route `/api/statebase` and the device |
| `rust/build.rs` | Writes the plugin's endpoint catalogue |
| `web/statebase.ts` | The XTM's client: shared keys in localStorage become wants; the pipe comes back into each window |
| `web/index.ts` | The face: the STATE-A-BASE module |
| `web/statebase.css` | The face's styles |
| `rust/examples/use_it.rs` | The pipe alone, with no Tap: a want, then a get |
| `module.json` | The card of this module, for its board and its README |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |
| `.github/workflows/links.yml` | The weekly link check |

The XTM shell re-exports the client as `src/state/statebase.ts`. The views import it from there, not from this repo.

The repo is mounted in two places:

- In the Ward-Beck Audio Tap as `modules/Statebase.WBSps.ca` (the Rust crate).
- In the XTM as `Statebase.WBSps.ca/` (the face and the client).

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer
(i@like.audio). Ward-Beck Systems is a trademark.

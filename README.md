# M749S STATE-A-BASE: the console's one copy of names and picks

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M749S State-a-Base

```mermaid
flowchart LR
    M749S__write(["CLIENT WRITE"])
    M749S__want["POST /api/statebase"]
    M749S__compare{{"COMPARE"}}
    M749S__pipe[("REVISIONED MAP")]
    M749S__file[("STATEBASE FILE")]
    M749S__rewind(["CHANGE LOG"])
    M749S__read["GET /api/statebase"]
    M749S__client["WINDOW COPY"]
    M749S__face(["PIPE FACE"])
    M749S__write --> M749S__want
    M749S__want --> M749S__compare
    M749S__compare --> M749S__pipe
    M749S__pipe --> M749S__file
    M749S__file --> M749S__pipe
    M749S__pipe --> M749S__rewind
    M749S__pipe --> M749S__read
    M749S__read --> M749S__client
    M749S__client --> M749S__face
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M749S State-a-Base** | ONE COPY OF THE NAMES AND PICKS | [#statebase](https://xtm.wbsps.ca/#statebase) | new; from [M749](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M749-Status-Control-and-Memory-Cancel) | [wbs-statebase](https://github.com/WardBeckSystems/M749S-Statebase.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

Statebase.WBSps.ca is the Ward-Beck module that only handles state. What the user names and picks lives one time,
here. Each window and each machine on one Tap sees the same copy.

- The XTM shows it under **RECORDING → STATE-A-BASE**.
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
- The field picked in SPORTS and PLACES (`xtm.sports.pick`, `xtm.places.pick`).
- The INTERCOM key assignments (`xtm.coms.keys`).
- The times of the POOL MANAGER (`xtm.pool.seen`, `xtm.pool.touched`).

The client sends a want when the XTM writes one of these keys. It reads `?since=1` each second (each 10 s while the
page is hidden).

The Tap keeps the values in `statebase.json` beside its log. Thus a `.WBS` console file carries them.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M749S State-a-Base

#### What it is for

The M749S shows the one shared memory of the console: names, tapes and picks. Use it to see if a change in one window reaches the others.

#### How it works

The Audio Tap keeps one copy of what you name and pick, such as tape labels, the placement on the map and the intercom keys. Each window asks for changes each second. When you change a name, the Tap gives the change a new number and sends it to all windows. The module only shows this; it has no keys.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **REV** | Shows the number of the last change, in red. It shows NO TAP in yellow when the Tap does not answer. |
| 2 | **KEYS** | Shows how many shared names and picks this window has. |
| 3 | **Change rows** | Show the last ten changes, the newest at the top: the number, the key and its new value. The words — gone mean that the value was removed. Rest the pointer on a row to read all of it. |

#### How to check that two windows share their names

1. Open the console in two windows.
2. Write a new name on a tape in the first window.
3. Look at the top row of this module in the second window.

**Result:** The new name stands in the top row, and REV went up.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| REV shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. Until then each window keeps its own copy. |
| A name that you changed without the Tap is gone. | When the Tap comes back, its copy wins. | Write the name again while REV shows a number. |
| You change a setting, but no row comes. | This setting belongs to the browser and is not shared. | Set it in each browser, or use the .WBS file of the M748C. |

#### Good to know

- A window that is hidden reads the changes each 10 s.
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M749S State-a-Base" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: STATEBASE in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M749S for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#statebase](https://xtm.wbsps.ca/#statebase). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. TYPE this page's address in a second tab.
2. TYPE a name on any tape there.
3. WATCH REV count up by one.
4. WATCH the new change come on top.
<!-- /made:use -->

## Controls

The M749S is four modules wide. It has no keys.

| Control | What it does |
|---|---|
| REV | Red screen: the last revision of the statebase. **NO TAP** (yellow) when the Tap does not answer. |
| KEYS | Red screen: the number of shared keys in this window. |
| The pipe | 10 rows: each change as it came (its revision, its key, its value), newest on top. A removed key shows `— gone`. Point at a row to see the full value and the time. |

Without the Tap, the XTM uses the browser's own copy, as before. When the Tap comes, the Tap's copy wins, and the
browser gives the Tap each key that only the browser has.

## Ins and outs

<!-- made:io -->
In: data only, no audio; out: data only, no audio.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/statebase`**

```json
{ "rev": 2, "values": { "microcom.venues": [] } }
```

**`POST /api/statebase`**

```jsonc
{"demo.note":"HELLO"}
   → { "rev": 3 }
```
<!-- /made:api -->

```
GET  /api/statebase                    {rev, values: {key: value}}            everything
GET  /api/statebase?since=n            {rev, values: {key: value | null}}     only the changes after revision n
GET  /api/statebase?since=n&wait=ms    the same, held until a change comes (max. 30 s)
POST /api/statebase                    {key: value | null, …}  (the want)  →  {rev}
```

- One want gets one revision. A want that changes nothing gets no revision.
- The Tap ignores a key that is empty or longer than 200 bytes.
- `GET /api/plugins` lists one device: `store` (kind `state-store`), with `rev`, `keys` and `file`.

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-statebase`](https://github.com/WardBeckSystems/M749S-Statebase.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `struct Base` | The pipe: each key with its value and revision, and the last revision. |
| `fn new(values: Map<String, Value>) -> Base` (`Base`) | Makes a pipe from saved values, all at revision 1. |
| `fn get(&self, since: u64) -> Value` (`Base`) | Gives what is: everything (`since` = 0), or the changes after `since` (a gone key as `null`). |
| `fn want(&mut self, wanted: &Map<String, Value>) -> bool` (`Base`) | Sets each key (`null`: removes it). |
| `fn want_changes(&mut self, wanted: &Map<String, Value>) -> Vec<(String, Value, Value)>` (`Base`) | The want, giving each changed key with its old and new value (`Null`: no key). |
| `fn values(&self) -> Map<String, Value>` (`Base`) | Gives what is kept: the keys that have a value. |
| `fn rev(&self) -> u64` (`Base`) | Gives the last revision. |
| `fn plug()` | Registers the statebase with the host. |
| `fn get(since: u64) -> Value` | Gives what is, or the changes after `since`, at once. |
| `fn get_wait(since: u64, wait_milliseconds: u64) -> Value` | Gives the changes after `since` as soon as a change comes, or nothing after `wait_milliseconds` (at most 30 seconds). |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the store as a device: one statebase, its revision and the number of keys that it holds. |
| `fn want(wanted: &Map<String, Value>) -> Value` | Applies a want to the shared pipe. |

### Face

| Export | File | What it is |
|---|---|---|
| `class StatebaseView` | [web/index.ts](web/index.ts) | The STATE-A-BASE module. |
| `const STATE_EVENT` | [web/statebase.ts](web/statebase.ts) | The window event for a change of shared keys (`detail.keys`). |
| `const isShared` | [web/statebase.ts](web/statebase.ts) | Tells if key `key` is a shared key. |
| `const statebase` | [web/statebase.ts](web/statebase.ts) | The state that the face shows: the revision, the Tap's state, the pipe and the keys. |
| `startStatebase()` | [web/statebase.ts](web/statebase.ts) | Starts the client: each write of a shared key becomes a want, and the client reads the pipe each second. |
| `onState(test, callback)` | [web/statebase.ts](web/statebase.ts) | Calls `callback` when a key that `test` picks changes (from the statebase, another window or another machine). |

`data-*` handles (the code looks for them): `data-sb`, `data-sb-row`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-statebase` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/Statebase.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-statebase = { path = "../../Statebase.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! The pipe alone, with no Tap and no file: a want goes in, and the changes come out.

use serde_json::{json, Map};
use wbs_statebase::Base;

fn main() {
    let mut pipe = Base::new(Map::new());
    let seen = pipe.rev();
    pipe.want(json!({"tape.1": "HOST", "tape.2": "GUEST"}).as_object().unwrap());
    pipe.want(json!({"tape.2": null}).as_object().unwrap());
    // What changed after the revision that this client saw: tape.2 is gone.
    let news = pipe.get(seen);
    assert_eq!(news, json!({"rev": 3, "values": {"tape.1": "HOST", "tape.2": null}}));
    println!("{news}");
}
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-statebase
cargo run -p wbs-statebase --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-statebase` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `Statebase.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(statebaseStageElement, () => import('../Statebase.WBSps.ca/web'), (loaded, element) => new loaded.StatebaseView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Statebase.WBSps.ca
```
<!-- /made:test -->

## Install

The plugin is part of the Ward-Beck Audio Tap. To install the Tap, obey its
[Quick Start](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start).
The full Tap includes this plugin.

To use a change, commit it here, move the submodule pointer `modules/Statebase.WBSps.ca` in the Tap, and build the
Tap (`linux/install.sh` on Linux).

The face is part of the XTM. At [xtm.wbsps.ca](https://xtm.wbsps.ca) you install nothing.
To make a local build, run these commands in a clone of the XTM with its submodules:

```sh
npm install
npm run build
npm run preview
```

To publish a change:

1. Commit the change in this repository.
2. Move the submodule pointer in the XTM.
3. The owner of the site runs `deploy.sh` in the XTM.

## MIDI 2.0

MIDI (Musical Instrument Digital Interface) 2.0 profile: [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). The profile is a **draft**. It is not registered with the MIDI Association.
The plugin publishes no parameters. The profile gives only the identity, in bucket CONTROL (`7D 00 00 13 01`).
`tools/midi2_profiles.py` in the WBSps.ca workspace writes the two files. Do not edit them by hand.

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

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer
(i@like.audio). Ward-Beck Systems is a trademark.

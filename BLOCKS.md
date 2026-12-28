# Block diagrams: Statebase.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M749S State-a-Base

Read from: [rust/src/base.rs](rust/src/base.rs), [rust/src/lib.rs](rust/src/lib.rs), [rust/src/plugin.rs](rust/src/plugin.rs), [web/statebase.ts](web/statebase.ts), [web/index.ts](web/index.ts), [module.json](module.json)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| CLIENT WRITE | input | a window's write of a shared localStorage key: tapes, names, placement, picks | – |
| POST /api/statebase | processor | a want: a JSON object of keys to values, null removes a key | – |
| COMPARE | switch | keys empty or over 200 bytes ignored; an unchanged value gets no revision | – |
| REVISIONED MAP | store | one shared copy in memory; one revision per want that changes anything | – |
| STATEBASE FILE | store | statebase.json beside the log, written on each change and read at start | – |
| CHANGE LOG | output | each changed key with its old and new value goes to REWINDLE as state/key | – |
| GET /api/statebase | processor | everything, or the changes since a revision; wait holds the reply up to 30 s | – |
| WINDOW COPY | processor | reads each 1 s (10 s while hidden) and writes changes into localStorage | – |
| PIPE FACE | output | REV, KEYS and the newest 10 rows of at most 64 kept | – |

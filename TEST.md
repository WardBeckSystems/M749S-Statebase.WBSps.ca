# Test: M749S STATE-A-BASE

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a
submodule):

```sh
node tools/module-test.mjs Statebase.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | Each link in the Markdown and HTML of this repo goes to a file that git tracks. Each `#anchor` goes to a heading. |
| `cargo test -p wbs-statebase` | The want and the get: one revision for each want, no revision for a want that changes nothing, a removed key comes down the pipe as `null` and is not in "what is". The device: `store`, `state-store`, its keys and its revision. |
| The XTM, headless, on RECORDING → STATE-A-BASE | At least 1 module, the model M749S, a `.sb-row`, no part outside its module, no script error |
| `GET /api/statebase` (only when the Tap answers on :8467) | A 200 JSON reply with the keys `rev` and `values` |

Exit 0: each part passed or was skipped. A failure shows the reason under the summary table. The screenshot is in the
scratch folder. To check the outside links too, add `--external` to the command.

## Test by hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open RECORDING → STATE-A-BASE. Make sure that the red screen shows REV and KEYS.
2. Name an M494 line (INTERCOM) or a masking tape. Make sure that a new row (revision, key, value) comes on top of
   the pipe.
3. Open a second XTM window. Make sure that the same name shows there.
4. Stop the Tap. Make sure that the module shows NO TAP, and that the window keeps its names.
5. Run `curl http://localhost:8467/api/statebase`. Make sure that it lists each value. Add `?since=<rev>`. Make sure
   that it lists only the changes after that revision.

Last test by hand: not recorded.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks each Markdown link on each push, on each pull
request and each week. It sends two requests at a time. A 429 reply counts as a pass.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

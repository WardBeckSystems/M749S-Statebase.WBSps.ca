// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! STATEBASE: a module that only handles state.
//!
//! Why: the user asked for one copy of the names and picks (user, 2026-12-09: "the channel names and selected
//! placement should be only 1 copy on the state a base", "the want and get", "i would like a modules that just handles
//! the state the pipe growing thing... this is the statebase").
//!
//! The statebase holds one copy of each thing that the user names and picks in the XTM (Ward-Beck XTM console): the tapes, the names of the
//! positions, the placement on the map. Each window and each machine on this Tap sees the same copy.
//! - A client sends a WANT (POST: these keys to these values).
//! - A client GETS what is.
//! - The changes go down one growing pipe, each with its revision. A client asks only for the changes after the last
//!   revision that it saw.
//!
//! API (Application Programming Interface):
//! - `GET  /api/statebase`: `{rev, values: {key: value}}`, everything.
//! - `GET  /api/statebase?since=n`: `{rev, values: {key: value | null}}`, only the changes after revision `n`
//!   (`null`: the key is gone).
//! - `GET  /api/statebase?since=n&wait=ms`: the same. The Tap holds the reply until a change comes (at most 30 seconds).
//! - `POST /api/statebase`: `{key: value | null, …}` (the want). The reply is `{rev}`.
//!
//! The Tap keeps the values in statebase.json beside the log. Thus a .WBS file carries them (/api/settings).
//!
//! This file holds the one shared copy, its file, the long poll and the device. Other files:
//! - base.rs: the pipe (the want and the get), with no file and no lock.
//! - plugin.rs: the plugin that connects the crate to the Tap host.

mod base;
mod plugin;
pub use base::Base;
pub use plugin::plug;

use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};

/// Gives the path of statebase.json, beside the Tap's log.
///
/// Why: the values must stay when the Tap stops. A .WBS console file reads the file from beside the log.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("statebase.json")
}

/// Gives the one shared pipe. The first call loads statebase.json.
///
/// Why: all windows and all machines must see one copy. Each API function locks this pipe.
fn base() -> &'static Mutex<Base> {
    static SHARED_PIPE: OnceLock<Mutex<Base>> = OnceLock::new();
    SHARED_PIPE.get_or_init(|| {
        let saved = std::fs::read_to_string(file()).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value.as_object().cloned()).unwrap_or_default();
        Mutex::new(Base::new(saved))
    })
}

/// Gives what is, or the changes after `since`, at once. Why: `GET /api/statebase` without `wait` (plugin.rs).
pub fn get(since: u64) -> Value {
    base().lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(since)
}

/// Gives the bell that rings on each change.
///
/// Why: a long poll waits on this bell. `want` rings it when the pipe changes.
fn bell() -> &'static Condvar {
    static BELL: OnceLock<Condvar> = OnceLock::new();
    BELL.get_or_init(Condvar::new)
}

/// Gives the changes after `since` as soon as a change comes, or nothing after `wait_milliseconds` (at most 30 seconds).
///
/// Why: a long poll lets a window ask once, not two times each second (user, 2026-12-09: "why so many calls").
/// With `since` = 0, the reply comes at once.
pub fn get_wait(since: u64, wait_milliseconds: u64) -> Value {
    let mut pipe = base().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let until = std::time::Instant::now() + std::time::Duration::from_millis(wait_milliseconds.min(30_000));
    while since > 0 && pipe.rev() <= since {
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() { break; }
        pipe = bell().wait_timeout(pipe, left).unwrap_or_else(|poisoned| poisoned.into_inner()).0;
    }
    pipe.get(since)
}

/// Gives the store as a device: one statebase, its revision and the number of keys that it holds.
///
/// Why: `GET /api/plugins` lists each plugin's devices (plugin.rs calls this from `Plugin::devices`).
pub fn devices() -> Vec<wbs_plugin::Device> {
    vec![device(&base().lock().unwrap_or_else(|poisoned| poisoned.into_inner()))]
}

/// Makes the device record of pipe `pipe`. Why: `devices` and the test use it without the shared copy.
fn device(pipe: &Base) -> wbs_plugin::Device {
    wbs_plugin::Device {
        id: "store".into(),
        label: "STATEBASE".into(),
        kind: "state-store".into(),
        on: true,
        writes: Vec::new(),
        reads: Vec::new(),
        endpoints: vec!["/api/statebase#store".into()],
        extra: json!({"rev": pipe.rev(), "keys": pipe.keys.values().filter(|entry| !entry.value.is_null()).count(), "file": "statebase.json"}),
    }
}

/// Applies a want to the shared pipe. On a change, it rings the bell, saves statebase.json and puts each changed key
/// into the Tap's change log (REWINDLE: `state/<key>`, old, new, the client of the POST).
///
/// Why: `POST /api/statebase` (plugin.rs). A failed save writes a warning to the log and keeps the change in memory.
/// The change log makes a name or a pick undoable (XTM issue #63).
pub fn want(wanted: &Map<String, Value>) -> Value {
    let mut pipe = base().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let changes = pipe.want_changes(wanted);
    for (key, old, new) in &changes {
        wbs_plugin::rewindle::record_state(key, old, new);
    }
    if !changes.is_empty() {
        bell().notify_all();
        if let Err(write_error) = std::fs::write(file(), serde_json::to_string_pretty(&pipe.values()).unwrap_or_default()) {
            wbs_log::warn("statebase", &format!("could not save {}: {write_error}", file().display()));
        }
    }
    json!({"rev": pipe.rev()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_the_store() {
        let mut pipe = Base::new(Map::new());
        pipe.want(serde_json::from_str::<Value>(r#"{"a": 1, "b": null}"#).unwrap().as_object().unwrap());
        let store = device(&pipe);
        assert_eq!((store.id.as_str(), store.kind.as_str(), store.extra["keys"].as_u64(), store.extra["rev"].as_u64()), ("store", "state-store", Some(1), Some(2)));
        assert_eq!(store.endpoints, ["/api/statebase#store"]);
    }
}

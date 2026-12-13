// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! STATEBASE: a module that only handles state.
//!
//! Why: the user asked for one copy of the names and picks (user, 2026-12-09: "the channel names and selected
//! placement should be only 1 copy on the state a base", "the want and get", "i would like a modules that just handles
//! the state the pipe growing thing... this is the statebase").
//!
//! The statebase holds one copy of each thing that the user names and picks in the XTM: the tapes, the names of the
//! positions, the placement on the map. Each window and each machine on this Tap sees the same copy.
//! - A client sends a WANT (POST: these keys to these values).
//! - A client GETS what is.
//! - The changes go down one growing pipe, each with its revision. A client asks only for the changes after the last
//!   revision that it saw.
//!
//! API:
//! - `GET  /api/statebase`: `{rev, values: {key: value}}`, everything.
//! - `GET  /api/statebase?since=n`: `{rev, values: {key: value | null}}`, only the changes after revision n
//!   (`null`: the key is gone).
//! - `GET  /api/statebase?since=n&wait=ms`: the same. The Tap holds the reply until a change comes (max. 30 s).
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
use std::sync::{Mutex, OnceLock};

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
    static S: OnceLock<Mutex<Base>> = OnceLock::new();
    S.get_or_init(|| {
        let v = std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default();
        Mutex::new(Base::new(v))
    })
}

/// Gives what is, or the changes after `since`, at once. Why: `GET /api/statebase` without `wait` (plugin.rs).
pub fn get(since: u64) -> Value {
    base().lock().unwrap_or_else(|e| e.into_inner()).get(since)
}

/// Gives the bell that rings on each change.
///
/// Why: a long poll waits on this bell. `want` rings it when the pipe changes.
fn bell() -> &'static std::sync::Condvar {
    static C: OnceLock<std::sync::Condvar> = OnceLock::new();
    C.get_or_init(std::sync::Condvar::new)
}

/// Gives the changes after `since` as soon as a change comes, or nothing after `wait_ms` (max. 30 s).
///
/// Why: a long poll lets a window ask once, not two times each second (user, 2026-12-09: "why so many calls").
/// With `since` = 0, the reply comes at once.
pub fn get_wait(since: u64, wait_ms: u64) -> Value {
    let mut b = base().lock().unwrap_or_else(|e| e.into_inner());
    let until = std::time::Instant::now() + std::time::Duration::from_millis(wait_ms.min(30_000));
    while since > 0 && b.rev() <= since {
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() { break; }
        b = bell().wait_timeout(b, left).unwrap_or_else(|e| e.into_inner()).0;
    }
    b.get(since)
}

/// Gives the store as a device: one statebase, its revision and the number of keys that it holds.
///
/// Why: `GET /api/plugins` lists each plugin's devices (plugin.rs calls this from `Plugin::devices`).
pub fn devices() -> Vec<wbs_plugin::Device> {
    vec![device(&base().lock().unwrap_or_else(|e| e.into_inner()))]
}

/// Makes the device record of pipe `b`. Why: `devices` and the test use it without the shared copy.
fn device(b: &Base) -> wbs_plugin::Device {
    wbs_plugin::Device {
        id: "store".into(),
        label: "STATEBASE".into(),
        kind: "state-store".into(),
        on: true,
        writes: Vec::new(),
        reads: Vec::new(),
        endpoints: vec!["/api/statebase#store".into()],
        extra: json!({"rev": b.rev(), "keys": b.keys.values().filter(|e| !e.value.is_null()).count(), "file": "statebase.json"}),
    }
}

/// Applies a want to the shared pipe. On a change, it rings the bell, saves statebase.json and puts each changed key
/// into the Tap's change log (REWINDLE: `state/<key>`, old, new, the client of the POST).
///
/// Why: `POST /api/statebase` (plugin.rs). A failed save writes a warning to the log and keeps the change in memory.
/// The change log makes a name or a pick undoable (XTM #63).
pub fn want(d: &Map<String, Value>) -> Value {
    let mut b = base().lock().unwrap_or_else(|e| e.into_inner());
    let changes = b.want_changes(d);
    for (k, old, new) in &changes {
        wbs_plugin::rewindle::record_state(k, old, new);
    }
    if !changes.is_empty() {
        bell().notify_all();
        if let Err(e) = std::fs::write(file(), serde_json::to_string_pretty(&b.values()).unwrap_or_default()) {
            wbs_log::warn("statebase", &format!("could not save {}: {e}", file().display()));
        }
    }
    json!({"rev": b.rev()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_the_store() {
        let mut b = Base::new(Map::new());
        b.want(serde_json::from_str::<Value>(r#"{"a": 1, "b": null}"#).unwrap().as_object().unwrap());
        let d = device(&b);
        assert_eq!((d.id.as_str(), d.kind.as_str(), d.extra["keys"].as_u64(), d.extra["rev"].as_u64()), ("store", "state-store", Some(1), Some(2)));
        assert_eq!(d.endpoints, ["/api/statebase#store"]);
    }
}

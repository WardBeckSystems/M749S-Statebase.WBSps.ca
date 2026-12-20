// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The pipe: a revisioned map of keys to values. Each change gets a new revision, and a client asks only for the
//! changes after the last revision that it saw.
//!
//! Why a separate file: the pipe is pure data with no file, lock or thread. lib.rs keeps the one shared copy, saves it
//! and wakes the long polls. This file only does the want and the get, so that the tests can use it alone.
//! lib.rs uses `Base`.

use serde_json::{json, Map, Value};

/// One key's value (`Null`: the key is gone) and the revision that set it.
pub(crate) struct Entry {
    pub(crate) value: Value,
    pub(crate) rev: u64,
}

/// The pipe: each key with its value and revision, and the last revision.
///
/// Why: the statebase must send a client only what changed. A removed key stays as `Null` with its revision, so that
/// a client that asks `since` an older revision learns that the key is gone.
pub struct Base {
    rev: u64,
    pub(crate) keys: std::collections::BTreeMap<String, Entry>,
}

impl Base {
    /// Makes a pipe from saved values, all at revision 1.
    ///
    /// Why: lib.rs loads statebase.json when the Tap starts. A client that asks for revision 0 then gets everything.
    pub fn new(values: Map<String, Value>) -> Base {
        Base { rev: 1, keys: values.into_iter().map(|(key, value)| (key, Entry { value, rev: 1 })).collect() }
    }
    /// Gives what is: everything (`since` = 0), or the changes after `since` (a gone key as `null`).
    ///
    /// Why: this is the "get" of `GET /api/statebase` and of `?since=<rev>`.
    pub fn get(&self, since: u64) -> Value {
        let values: Map<String, Value> = self.keys.iter().filter(|(_, entry)| entry.rev > since && (since > 0 || !entry.value.is_null())).map(|(key, entry)| (key.clone(), entry.value.clone())).collect();
        json!({"rev": self.rev, "values": values})
    }
    /// Sets each key (`null`: removes it). Returns true when anything changed.
    ///
    /// Why: this is the "want" of `POST /api/statebase`. One want gets one revision. A want that changes nothing
    /// gets no revision, so that the clients do not draw again.
    /// Keys that are empty or longer than 200 bytes are ignored.
    pub fn want(&mut self, wanted: &Map<String, Value>) -> bool {
        !self.want_changes(wanted).is_empty()
    }
    /// The want, giving each changed key with its old and new value (`Null`: no key).
    ///
    /// Why: lib.rs puts each change into the Tap's change log (REWINDLE, XTM (Ward-Beck XTM console) #63), so that a renamed tape or a moved
    /// placement is undoable too.
    pub fn want_changes(&mut self, wanted: &Map<String, Value>) -> Vec<(String, Value, Value)> {
        let mut changes = Vec::new();
        let mut changed = false;
        for (key, value) in wanted {
            if key.is_empty() || key.len() > 200 {
                continue;
            }
            let same = self.keys.get(key).is_some_and(|entry| entry.value == *value) || (value.is_null() && !self.keys.contains_key(key));
            if same {
                continue;
            }
            if !changed {
                self.rev += 1;
                changed = true;
            }
            let old = self.keys.insert(key.clone(), Entry { value: value.clone(), rev: self.rev }).map(|entry| entry.value).unwrap_or(Value::Null);
            changes.push((key.clone(), old, value.clone()));
        }
        changes
    }
    /// Gives what is kept: the keys that have a value.
    ///
    /// Why: lib.rs writes this map to statebase.json. Removed keys are not saved.
    pub fn values(&self) -> Map<String, Value> {
        self.keys.iter().filter(|(_, entry)| !entry.value.is_null()).map(|(key, entry)| (key.clone(), entry.value.clone())).collect()
    }
    /// Gives the last revision. Why: the long poll waits until this is larger than the client's revision.
    pub fn rev(&self) -> u64 {
        self.rev
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wants_and_gets_down_the_pipe() {
        let mut pipe = Base::new(Map::new());
        let wanted = |text: &str| serde_json::from_str::<Value>(text).unwrap().as_object().unwrap().clone();
        assert!(pipe.want(&wanted(r#"{"xtm.placement.v1": "badminton", "xtm.faders.tapes": {"1": "FAR"}}"#)));
        let first_revision = pipe.rev();
        assert_eq!(pipe.get(0)["values"]["xtm.placement.v1"], "badminton");
        assert!(!pipe.want(&wanted(r#"{"xtm.placement.v1": "badminton"}"#)), "the same again: no change");
        assert!(pipe.want(&wanted(r#"{"xtm.placement.v1": "tennis", "xtm.faders.tapes": null}"#)));
        let since = pipe.get(first_revision);
        assert_eq!(since["values"]["xtm.placement.v1"], "tennis");
        assert!(since["values"]["xtm.faders.tapes"].is_null(), "a gone key comes down the pipe as null");
        assert!(pipe.get(0)["values"].get("xtm.faders.tapes").is_none(), "and is not in what is");
        assert_eq!(pipe.get(pipe.rev())["values"].as_object().unwrap().len(), 0, "nothing after the last");
        assert!(!pipe.values().contains_key("xtm.faders.tapes"));
        let changes = pipe.want_changes(&wanted(r#"{"xtm.placement.v1": "golf", "new.key": 1}"#));
        assert_eq!(changes, vec![("xtm.placement.v1".to_string(), json!("tennis"), json!("golf")), ("new.key".to_string(), Value::Null, json!(1))]);
    }
}

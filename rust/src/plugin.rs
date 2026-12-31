// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin that connects the STATEBASE to the Tap host: the route /api/statebase and the device.
//!
//! Why a separate file: the host's plugin contract (wbs-plugin) is one job, apart from the store (lib.rs, base.rs).
//! The Tap host calls `plug` when it starts.

use wbs_plugin::reply::{loads_object, query_integer};
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The STATEBASE plugin. Why: the host routes /api/statebase to the `Plugin` that this type implements.
struct Statebase;

impl Plugin for Statebase {
    wbs_plugin::endpoints!();
    /// Gives the plugin's name, "statebase". Why: the host lists and logs the plugin by this name.
    fn name(&self) -> &'static str {
        "statebase"
    }
    /// Gives the store as one device. Why: GET /api/plugins lists it.
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }
    /// `GET /api/statebase`: what is, or the pipe after `since`. With `wait` (milliseconds), a long poll.
    fn get(&self, path: &str, query: &str) -> Option<RouteResult> {
        (path == "/api/statebase").then(|| {
            let since = query_integer(query, "since", 0)?.max(0) as u64;
            let wait = query_integer(query, "wait", 0)?.max(0) as u64;
            Ok(json_reply(&if wait > 0 { crate::get_wait(since, wait) } else { crate::get(since) }))
        })
    }
    /// `POST /api/statebase`: a want (a JSON (JavaScript Object Notation) object of keys to values).
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/statebase").then(|| loads_object(body).map(|wanted| json_reply(&crate::want(&wanted))))
    }
}

/// Registers the statebase with the host. Why: the Tap host calls this when it starts, so that the route works.
pub fn plug() {
    wbs_plugin::register(&Statebase);
}

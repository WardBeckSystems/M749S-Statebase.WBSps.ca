// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The build step: writes this plugin's endpoint catalogue.
//!
//! Why: `wbs_plugin::endpoints!()` in plugin.rs reads the catalogue that this step writes.

/// Writes the endpoint catalogue. Why: Cargo runs this before it builds the crate.
fn main() {
    wbs_plugin_build::endpoints();
}

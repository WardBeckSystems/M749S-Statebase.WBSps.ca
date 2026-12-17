// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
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

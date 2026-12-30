//! The answers of `hale-design` in the made-up world.

use hale_center::model::{Design, Whose};

/// What `hale-design` prints on a computer with its ready designs.
pub const SHOW: &str = include_str!("show.json");
pub const LOOKS: &str = include_str!("list.json");
pub const CHANGES: &str = include_str!("history.json");
pub const NEWS: &str = include_str!("news.json");
/// The same while one of the desktops is being tried.
pub const TRYING: &str = include_str!("trying.json");

/// A look that the person has made their own.
pub fn design() -> Design {
    Design::read(SHOW, LOOKS, CHANGES, r#"{"ok":true,"themes":[]}"#).unwrap()
}

/// Nothing was changed, and the desktops have just come with an update.
pub fn newcomer() -> Design {
    let list = LOOKS.replace(r#""name":"ufuk","#, r#""name":"ufuk","present":true,"#);
    let mut d = Design::read(r#"{"style":"line"}"#, &list, "{}", NEWS).unwrap();
    d.ready.retain(|r| r.kind != Whose::Own);
    d
}

/// The person has just tapped Tan, and their own design was kept under a name.
pub fn trying() -> Design {
    let mut list: serde_json::Value = serde_json::from_str(LOOKS).unwrap();
    let all = list["designs"].as_array_mut().unwrap();
    let preview = serde_json::from_str::<serde_json::Value>(SHOW).unwrap()["result"].take();
    all.iter_mut().find(|d| d["name"] == "tan").unwrap()["present"] = true.into();
    all.insert(1, serde_json::json!({"name": "Kendi tasarımım", "kind": "own", "mood": "night", "preview": preview}));
    Design::read(TRYING, &list.to_string(), CHANGES, "").unwrap()
}

/// What a system from before the desktops says.
pub fn older() -> Design {
    let list: serde_json::Value = serde_json::from_str(LOOKS).unwrap();
    let mut all = list["designs"].as_array().unwrap().clone();
    all.retain(|d| d["kind"] == "colors");
    for d in &mut all {
        let d = d.as_object_mut().unwrap();
        d.remove("kind");
        d.remove("style");
    }
    let mut show: serde_json::Value = serde_json::from_str(SHOW).unwrap();
    show.as_object_mut().unwrap().remove("style");
    Design::read(&show.to_string(), &serde_json::json!({ "designs": all }).to_string(), CHANGES, "").unwrap()
}

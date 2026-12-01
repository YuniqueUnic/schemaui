//! Run with `cargo run --example host_command`. Ctrl+G changes the focused review
//! flag, Ctrl+S saves, and Ctrl+Q closes the terminal and prints the saved JSON.
use schemaui::prelude::*;
use serde_json::{Value, json};

fn main() -> anyhow::Result<()> {
    let schema = json!({
        "title":"Review flags", "type":"object", "required":["archived","notes"],
        "properties":{
            "archived": { "title":"Archived", "type":"boolean", "default":false },
            "notes": { "title":"Notes", "type":"string", "default":"Keep this note" }
        }
    });
    let mut keys: Vec<Value> = serde_json::from_str(UiOptions::builtin_keymap_json())?;
    keys.push(json!({
        "id":"review.archive", "description":"Toggle the review archive flag",
        "contexts":["default"], "combos":["Ctrl+G"],
        "action":{"kind":"host", "name":"host:toggleArchived"}
    }));
    let options = UiOptions::default()
        .with_keymap_json(&serde_json::to_string(&keys)?)?
        .with_host_command("host:toggleArchived", |pointer, current| {
            if pointer != "/archived" {
                return CommandOutcome::Reject("Focus Archived to use this shortcut".into());
            }
            CommandOutcome::Replace(json!(!current.and_then(Value::as_bool).unwrap_or(false)))
        })?;
    if let SessionOutcome::Completed(value) =
        SchemaUI::from_schema(schema).run(FrontendOptions::Tui(options))?
    {
        println!("{}", serde_json::to_string(&value)?);
    }
    Ok(())
}

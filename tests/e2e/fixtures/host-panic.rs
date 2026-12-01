use schemaui::prelude::*;
use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = json!({
        "type": "object",
        "properties": {"reviewed": {"type": "boolean", "title": "Reviewed"}}
    });
    let mut keys: Vec<Value> = serde_json::from_str(UiOptions::builtin_keymap_json())?;
    keys.push(json!({
        "id": "review.fail",
        "description": "Run reviewer",
        "contexts": ["default"],
        "combos": ["Ctrl+G"],
        "action": {"kind": "host", "name": "host:review"}
    }));
    let options = UiOptions::default()
        .with_keymap_json(&serde_json::to_string(&keys)?)?
        .with_host_command("host:review", |_, _| panic!("test handler failure"))?;
    if let SessionOutcome::Completed(value) =
        SchemaUI::from_schema_and_data(schema, json!({"reviewed": false}))
            .run(FrontendOptions::Tui(options))?
    {
        std::fs::write("saved.json", serde_json::to_vec(&value)?)?;
    }
    Ok(())
}

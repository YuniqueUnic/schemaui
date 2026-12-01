use serde_json::json;

fn main() -> anyhow::Result<()> {
    let schema = json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Service Config",
        "description": "Edit service configuration interactively",
        "type": "object",
        "required": ["host", "port"],
        "properties": {
            "host": {
                "type": "string",
                "description": "Server listening address",
                "default": "127.0.0.1"
            },
            "port": {
                "type": "integer",
                "description": "Server port",
                "default": 8080
            },
            "log": {
                "type": "object",
                "description": "Logging configuration",
                "properties": {
                    "level": {
                        "type": "string",
                        "enum": ["trace", "debug", "info", "warn", "error"],
                        "default": "info"
                    }
                }
            },
            "features": {
                "type": "array",
                "description": "Enabled feature flags",
                "items": { "type": "string" }
            },
            "public": {
                "type": "boolean",
                "description": "Expose service publicly",
                "default": false
            },
            "tags": {
                "type": "array",
                "description": "Service tags",
                "items": { "type": "string" }
            }
        }
    });

    let options = schemaui::UiOptions::default();
    let result =
        schemaui::SchemaUI::from_schema(schema).run(schemaui::FrontendOptions::Tui(options))?;

    match result {
        schemaui::SessionOutcome::Completed(value) => {
            let json = serde_json::to_string_pretty(&value)?;
            println!("{}", json);
        }
        schemaui::SessionOutcome::Cancelled => {
            eprintln!("demo: session cancelled");
        }
        schemaui::SessionOutcome::TimedOut => {
            eprintln!("demo: session timed out");
        }
    }
    Ok(())
}

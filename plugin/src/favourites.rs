use super::{craft::plugin::user_storage, invalid, PluginError};
use serde_json::{json, Value};

const PREFIX: &str = "preset/";
fn names() -> Result<Vec<String>, PluginError> {
    Ok(user_storage::list()?
        .into_iter()
        .filter_map(|k| k.strip_prefix(PREFIX).map(str::to_owned))
        .collect())
}

pub fn patch(inputs: &Value, patch: &mut Value, create: bool) -> Result<(), PluginError> {
    let names = names()?;
    let choices = |prompt: &str| {
        let mut options = vec![json!({"const":"","title":prompt})];
        options.extend(names.iter().map(|name| json!({"const":name,"title":name})));
        options
    };
    patch["favourite_target"] = json!({"choices":choices("Choose a favourite")});
    if matches!(
        inputs["favourite_action"].as_str(),
        Some("Replace" | "Delete")
    ) {
        patch["favourite_action"]["hint"] =
            json!("Applies with the sign. Undo will not restore the favourite.");
    }
    if !create {
        return Ok(());
    }
    let selected = inputs["favourite"].as_str().unwrap_or("");
    patch["favourite"] = json!({"choices":choices(if names.is_empty() {"No favourites yet"} else {"No preset"}),
        "enabled":selected.is_empty() && !names.is_empty()});
    patch["loaded_favourite"] = json!({"visible":false});
    if !selected.is_empty() {
        let raw = user_storage::get(&format!("{PREFIX}{selected}"))?.ok_or_else(|| {
            invalid(
                "favourite",
                "This favourite was removed. Reopen Create Sign.",
            )
        })?;
        patch["loaded_favourite"]["value"] = json!(selected);
        if inputs["loaded_favourite"].as_str().unwrap_or("").is_empty() {
            let settings: serde_json::Map<String, Value> = serde_json::from_str(&raw)
                .map_err(|_| invalid("favourite", "Cannot read this favourite."))?;
            for (key, value) in settings {
                patch[key]["default"] = value;
            }
        }
    }
    Ok(())
}

pub struct Request {
    action: String,
    name: String,
}

impl Request {
    // Remove all transient controls before writing settings to either store.
    pub fn take(settings: &mut Value) -> Result<Self, PluginError> {
        let fields = settings
            .as_object_mut()
            .ok_or_else(|| invalid("inputs", "Expected sign settings."))?;
        let mut take = |key| {
            fields
                .remove(key)
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default()
        };
        let selected = take("favourite");
        if take("loaded_favourite") != selected {
            return Err(invalid(
                "favourite",
                "Wait for the favourite to load or reopen Create Sign.",
            ));
        }
        let action = take("favourite_action");
        let name = take("favourite_name");
        let target = take("favourite_target");
        Ok(Self {
            name: if action == "Save new" {
                name.trim().into()
            } else {
                target
            },
            action,
        })
    }

    pub fn commit(self, settings: &Value) -> Result<(), PluginError> {
        let key = format!("{PREFIX}{}", self.name);
        match self.action.as_str() {
            "" | "No change" => return Ok(()),
            "Save new" => {
                if self.name.is_empty()
                    || self.name.chars().any(char::is_control)
                    || key.len() > 128
                {
                    return Err(invalid(
                        "favourite_name",
                        "Enter a short, non-empty name without control characters.",
                    ));
                }
                if names()?
                    .iter()
                    .any(|n| n.to_lowercase() == self.name.to_lowercase())
                {
                    return Err(invalid(
                        "favourite_name",
                        "Name already used. Choose Replace or enter a new name.",
                    ));
                }
            }
            "Replace" | "Delete" => {
                if self.name.is_empty() || user_storage::get(&key)?.is_none() {
                    return Err(invalid("favourite_target", "Choose an existing favourite."));
                }
                if self.action == "Delete" {
                    return user_storage::remove(&key).map(|_| ());
                }
            }
            _ => return Err(invalid("favourite_action", "Unknown favourite action.")),
        }
        user_storage::set(&key, &settings.to_string())
    }
}

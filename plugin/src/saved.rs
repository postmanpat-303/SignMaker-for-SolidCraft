use super::{active_component, invalid, run, timeline, PluginError};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Deserialize, Serialize)]
pub struct SavedSign {
    pub settings: Value,
    features: Vec<u64>,
    component: u64,
}

impl SavedSign {
    // Rebuilding issues a fresh ID so a stale open form cannot replace a newer sign.
    pub fn id(&self) -> Result<String, PluginError> {
        self.features
            .last()
            .map(u64::to_string)
            .ok_or_else(|| invalid("sign_id", "The saved sign has no features."))
    }

    fn range(&self, rows: &[u64]) -> Option<std::ops::Range<usize>> {
        let first = self.features.first()?;
        let start = rows.iter().position(|v| v == first)?;
        let end = start + self.features.len();
        (rows.get(start..end) == Some(self.features.as_slice())).then_some(start..end)
    }

    fn label(&self) -> Result<String, PluginError> {
        let text = self.settings["d_wording"].as_str().unwrap_or("Untitled");
        let kind = self.settings["sign_type"].as_str().unwrap_or("Sign");
        Ok(format!("{} · {} · #{}", text, kind, self.id()?))
    }
}

#[derive(Default, Deserialize, Serialize)]
pub struct Signs {
    signs: Vec<SavedSign>,
}

impl Signs {
    pub fn load() -> Result<Self, PluginError> {
        let data = run("storage.get", json!({}))?;
        if data["read_only"] == true {
            return Err(invalid(
                "sign_id",
                "This design needs a newer Sign Maker version.",
            ));
        }
        let doc = &data["document"];
        if doc.is_null() || doc == &json!({}) {
            return Ok(Self::default());
        }
        // Format 1 stored only the most recent sign.
        let parsed = if doc.get("signs").is_some() {
            serde_json::from_value(doc.clone())
        } else {
            serde_json::from_value(doc.clone()).map(|one| Self { signs: vec![one] })
        };
        parsed.map_err(|_| {
            invalid(
                "sign_id",
                "Cannot read the saved signs. The design has not been changed.",
            )
        })
    }

    // A normal edit dialog starts with live preview. forms.open would force
    // Preview off. The hook supplies saved values until the user edits them.
    pub fn edit_fields(&self, inputs: &Value) -> Result<String, PluginError> {
        let rows = timeline()?;
        let active = active_component()?;
        let mut choices = Vec::new();
        let mut selected = None;
        let id = inputs["sign_id"].as_str().unwrap_or("");
        for sign in self.signs.iter().rev() {
            if sign.component == active && sign.range(&rows).is_some() {
                let key = sign.id()?;
                if id == key || (id.is_empty() && choices.is_empty()) {
                    selected = Some(sign);
                }
                choices.push(json!({"const":key,"title":sign.label()?}));
            }
        }
        let mut patch = json!({"loaded_sign":{"visible":false}});
        if choices.is_empty() {
            patch["sign_id"] = json!({"choices":[{"const":"","title":"No editable signs"}],"default":"","enabled":false,"hint":"Create a sign or activate the component containing it."});
        } else if id.is_empty() && choices.len() > 1 {
            if choices.len() < 256 {
                choices.insert(0, json!({"const":"","title":"Choose a sign"}));
                patch["sign_id"] = json!({"choices":choices,"default":""});
            } else {
                patch["sign_id"] = json!({"choices":choices});
            }
        } else if let Some(sign) = selected {
            let key = sign.id()?;
            // SolidCraft retains user edits across hook replies. Lock the target
            // so changing signs cannot transfer edits to another sign.
            patch["sign_id"] = json!({"choices":choices,"default":key,"enabled":false});
            patch["loaded_sign"]["value"] = json!(key);
            // During submission the form already contains the edited values.
            // Avoid restoring an optional line that the user deliberately cleared.
            if inputs["loaded_sign"].as_str().unwrap_or("").is_empty() {
                if let Some(settings) = sign.settings.as_object() {
                    for (name, value) in settings {
                        patch[name] = json!({"default":value});
                    }
                }
            }
        } else {
            return Err(invalid(
                "sign_id",
                "Reopen Edit Sign to select an available sign.",
            ));
        }
        Ok(patch.to_string())
    }

    pub fn selected(&self, params: &Value, rows: &[u64]) -> Result<&SavedSign, PluginError> {
        let active = active_component()?;
        let id = params["sign_id"].as_str().unwrap_or("");
        let sign = self
            .signs
            .iter()
            .find(|s| s.id().ok().as_deref() == Some(id))
            .ok_or_else(|| {
                invalid(
                    "sign_id",
                    "No editable sign with this ID. Open Edit Sign again or create a sign first.",
                )
            })?;
        if sign.component != active || sign.range(rows).is_none() {
            return Err(invalid(
                "sign_id",
                "Activate the sign's component and check that its features are still together.",
            ));
        }
        Ok(sign)
    }

    pub fn remove_selected(
        &mut self,
        params: &Value,
        rows: &mut Vec<u64>,
    ) -> Result<(), PluginError> {
        let sign = self.selected(params, rows)?;
        let range = sign
            .range(rows)
            .ok_or_else(|| invalid("sign_id", "The sign has changed."))?;
        let removed = run("timeline.delete", json!({"features":sign.features}))?;
        rows.drain(range);
        // Any refusal rolls back the full host transaction, including deletion.
        if timeline()? != *rows
            || ["failing", "failing_joints", "joints", "groups"]
                .iter()
                .any(|k| removed[*k].as_array().is_some_and(|v| !v.is_empty()))
        {
            return Err(invalid(
                "sign_id",
                "Other features or joints depend on this sign. Edit its native features instead.",
            ));
        }
        self.signs
            .retain(|s| s.id().ok().as_deref() != params["sign_id"].as_str());
        Ok(())
    }

    pub fn append(
        &mut self,
        settings: Value,
        features: &[u64],
        rows: &[u64],
    ) -> Result<String, PluginError> {
        let saved = SavedSign {
            settings,
            features: features.to_vec(),
            component: active_component()?,
        };
        let id = saved.id()?;
        self.signs
            .retain(|s| s.features.iter().any(|id| rows.contains(id)));
        if self.signs.len() >= 256 {
            return Err(invalid(
                "sign_id",
                "Sign Maker can store 256 signs per design.",
            ));
        }
        self.signs.push(saved);
        run("storage.set", json!({"document":self}))?;
        Ok(id)
    }
}

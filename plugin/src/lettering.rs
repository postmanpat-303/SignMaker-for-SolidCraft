use super::{invalid, run, start_sketch, PluginError, Sign};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
pub(super) enum Style {
    Raised,
    Engraved,
    #[serde(rename = "Flush inlay")]
    Inlay,
    #[serde(rename = "Mirrored stamp")]
    Stamp,
}

impl Style {
    pub(super) fn cuts(self) -> bool {
        matches!(self, Self::Engraved | Self::Inlay)
    }
}

impl Sign {
    pub(super) fn create_with_style(mut self) -> Result<Value, PluginError> {
        let style = self.lettering_style;
        let mut result = self.create()?;
        result["lettering_style"] = json!(style);
        result["plate_thickness_mm"] = json!(self.thickness);
        Ok(result)
    }

    pub(super) fn cut_depth(&self) -> f64 {
        if self.lettering_style.cuts() {
            self.relief
        } else {
            0.0
        }
    }

    // Reflect the sketch across the plate centre, keeping the frame centred
    // and mounting holes on the chosen side. Reversing X also reverses Z.
    pub(super) fn letter_sketch(&self) -> Result<Value, PluginError> {
        if self.lettering_style != Style::Stamp {
            return start_sketch(self.thickness);
        }
        let result = run(
            "sketch.create",
            json!({
                "plane":{"origin":[0,0,self.thickness],"x_dir":[-1,0,0],"y_dir":[0,1,0]},
                "frame":"component"
            }),
        )?;
        result
            .get("sketch")
            .filter(|id| id.is_number())
            .cloned()
            .ok_or_else(|| invalid("sketch", "Missing stamp sketch"))
    }

    pub(super) fn form_letters(
        &self,
        sketch: &Value,
        plate: &[String],
    ) -> Result<Vec<String>, PluginError> {
        let style = self.lettering_style;
        let distance = if style == Style::Raised {
            self.relief
        } else {
            -self.relief
        };
        if style.cuts() {
            run(
                "solid.extrude",
                json!({
                    "sketch": sketch, "distance": distance, "operation": "cut", "targets": plate
                }),
            )?;
            if style == Style::Engraved {
                return Ok(Vec::new());
            }
        }
        // Reuse the exact cut profiles. Keeping the removed pieces instead
        // would create a separate body per disconnected glyph.
        let name = if self.edit_preview {
            "Sign preview text"
        } else {
            "Text"
        };
        let result = run(
            "solid.extrude",
            json!({
                "sketch": sketch, "distance": distance, "operation": "new",
                "body_name": name, "touching": "one_body"
            }),
        )?;
        let bodies: Vec<String> = serde_json::from_value(result["created_bodies"].clone())
            .map_err(|error| invalid("extrude", error.to_string()))?;
        if bodies.len() != 1 {
            return Err(invalid("wording", "Could not create one lettering body"));
        }
        Ok(bodies)
    }
}

pub(super) fn colour(bodies: &[String], color: &str) -> Result<(), PluginError> {
    if !bodies.is_empty() {
        run("appearance.assign", json!({"bodies":bodies,"color":color}))?;
    }
    Ok(())
}

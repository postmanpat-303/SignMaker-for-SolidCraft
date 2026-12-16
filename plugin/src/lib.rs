use serde::Deserialize;
use serde_json::{json, Value};

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::{
    commands,
    types::{FieldFailure, PluginError},
};
use exports::craft::plugin::entry::Guest;

mod borders;
mod contour;

struct Plugin;

#[derive(Deserialize)]
enum Border {
    None,
    #[serde(rename = "Single Line")]
    Single,
    #[serde(rename = "Double Line")]
    Double,
    #[serde(rename = "Bold Frame")]
    Bold,
    #[serde(rename = "Rounded Frame")]
    Rounded,
    #[serde(rename = "Chamfered Frame")]
    Chamfered,
    #[serde(rename = "Capsule Frame")]
    Capsule,
    #[serde(rename = "Gallery Corners")]
    GalleryCorners,
    #[serde(rename = "Split Frame")]
    SplitFrame,
    #[serde(rename = "Twin Rails")]
    TwinRails,
    #[serde(rename = "Side Brackets")]
    SideBrackets,
    #[serde(rename = "Dash Frame")]
    DashFrame,
    #[serde(rename = "Offset Corners")]
    OffsetCorners,
    #[serde(rename = "Rivet Frame")]
    RivetFrame,
    #[serde(rename = "Art Deco")]
    ArtDeco,
}

#[derive(Deserialize, PartialEq)]
enum Backing {
    Rectangle,
    Contour,
}

#[derive(Deserialize)]
#[serde(default)]
struct Sign {
    #[serde(rename = "d_wording", alias = "wording")]
    wording: String,
    #[serde(rename = "b_plate_width", alias = "width")]
    width: f64,
    #[serde(rename = "a_plate_height", alias = "height")]
    height: f64,
    #[serde(rename = "c_plate_thickness", alias = "thickness")]
    thickness: f64,
    #[serde(rename = "j_relief", alias = "relief")]
    relief: f64,
    #[serde(rename = "e_font", alias = "font_preset")]
    font_preset: String,
    #[serde(rename = "e_font_family", alias = "h_custom_font", alias = "font")]
    font: String,
    #[serde(rename = "f_bold", alias = "bold")]
    bold: bool,
    #[serde(rename = "g_font_height", alias = "font_height")]
    font_height: f64,
    #[serde(rename = "l_plate_hex", alias = "plate_color")]
    plate_color: String,
    #[serde(rename = "n_accent_hex", alias = "accent_color")]
    accent_color: String,
    #[serde(rename = "k_plate_preset", alias = "plate_choice")]
    plate_choice: String,
    #[serde(rename = "m_accent_preset", alias = "accent_choice")]
    accent_choice: String,
    #[serde(rename = "i_border", alias = "border")]
    border: Border,
    #[serde(rename = "h_backing", alias = "backing")]
    backing: Backing,
    #[serde(rename = "h_outline_width", alias = "outline_width")]
    outline_width: f64,
    #[serde(rename = "h_join_backing", alias = "join_backing")]
    join_backing: bool,
    #[serde(rename = "h_bridge_width", alias = "bridge_width")]
    bridge_width: f64,
}

impl Default for Sign {
    fn default() -> Self {
        Self {
            wording: "Welcome".into(),
            width: 63.0,
            height: 15.0,
            thickness: 0.8,
            relief: 1.0,
            font_preset: "SolidCraft Default".into(),
            font: String::new(),
            bold: false,
            font_height: 0.0,
            plate_color: "#FFFFFF".into(),
            accent_color: "#000000".into(),
            plate_choice: "custom".into(),
            accent_choice: "custom".into(),
            border: Border::None,
            backing: Backing::Rectangle,
            outline_width: 2.0,
            join_backing: true,
            bridge_width: 0.0,
        }
    }
}

// Each pair is the distance from the plate edge to the two sides of a ring,
// as a fraction of the shorter side. The final value is the text clearance.
impl Border {
    fn layout(&self) -> (&'static [(f64, f64)], f64) {
        match self {
            Self::None => (&[], 0.10),
            Self::Single | Self::Rounded => (&[(0.06, 0.10)], 0.16),
            Self::Double => (&[(0.05, 0.085), (0.12, 0.155)], 0.21),
            Self::Bold => (&[(0.05, 0.14)], 0.20),
            Self::Capsule => (&[(0.06, 0.11)], 0.24),
            Self::Chamfered | Self::ArtDeco => (&[], 0.23),
            Self::GalleryCorners
            | Self::SplitFrame
            | Self::TwinRails
            | Self::SideBrackets
            | Self::DashFrame
            | Self::OffsetCorners
            | Self::RivetFrame => (&[], 0.18),
        }
    }
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        if entry != "create-sign" {
            return Err(invalid("entry", "Unknown Sign Maker entry"));
        }
        let sign: Sign =
            serde_json::from_str(&params).map_err(|error| invalid("inputs", error.to_string()))?;
        sign.create().map(|result| result.to_string())
    }
}

impl Sign {
    fn create(&self) -> Result<Value, PluginError> {
        for (field, value, min, max) in [
            ("width", self.width, 5.0, 1000.0),
            ("height", self.height, 5.0, 1000.0),
            ("thickness", self.thickness, 0.2, 100.0),
            ("relief", self.relief, 0.1, 50.0),
            ("font_height", self.font_height, 0.0, 1000.0),
        ] {
            if !(min..=max).contains(&value) {
                return Err(invalid(
                    field,
                    format!("Enter a size between {min} and {max} mm"),
                ));
            }
        }
        let wording = self.wording.trim();
        if wording.is_empty()
            || wording.chars().count() > 80
            || wording.chars().any(char::is_control)
        {
            return Err(invalid("wording", "Enter one line of 1 to 80 characters"));
        }
        let font = if self.font.trim().eq_ignore_ascii_case("Liberation Sans") {
            ""
        } else if self.font.trim().is_empty() {
            match self.font_preset.as_str() {
                "SolidCraft Default" => "",
                family @ ("Arial" | "Georgia" | "Tahoma" | "Times New Roman" | "Verdana") => family,
                _ => return Err(invalid("font_preset", "Choose a font from the list")),
            }
        } else {
            self.font.trim()
        };
        if font.contains(['/', '\\', ':']) {
            return Err(invalid(
                "font",
                "Enter an installed font family, such as Arial",
            ));
        }
        let plate_color = selected_color("plate", &self.plate_choice, &self.plate_color)?;
        let accent_color = selected_color("accent", &self.accent_choice, &self.accent_color)?;

        // The desktop draws plugin solid previews, not standalone sketch overlays.
        let preview = run("plugin.preview", json!({}))?["preview"]
            .as_bool()
            .ok_or_else(|| invalid("preview", "SolidCraft did not return preview state"))?;
        if self.backing == Backing::Contour {
            return self.create_contour(wording, font, plate_color, accent_color, preview);
        }

        let shorter = self.width.min(self.height);
        let (rings, clearance) = self.border.layout();
        let margin = clearance * shorter;
        let available = [self.width - 2.0 * margin, self.height - 2.0 * margin];
        let plate = start_sketch(0.0)?;
        self.rectangle(0.0, 0.0)?;
        let plate_bodies = finish_and_extrude(&plate, "Plate", self.thickness)?;

        let mut border_bodies = Vec::new();
        for &(outer, inner) in rings {
            let sketch = start_sketch(self.thickness)?;
            let radius = shorter
                * match self.border {
                    Border::Rounded => 0.20,
                    Border::Capsule => 0.49,
                    _ => 0.0,
                };
            self.rectangle(outer * shorter, radius - outer * shorter)?;
            self.rectangle(inner * shorter, radius - inner * shorter)?;
            border_bodies.extend(finish_and_extrude(&sketch, "Border", self.relief)?);
        }
        let modern_rings = if self.border.uses_segments() {
            let sketch = start_sketch(self.thickness)?;
            let count = self.border.draw_segments(self.width, self.height)?;
            border_bodies.extend(finish_and_extrude(&sketch, "Border", self.relief)?);
            count
        } else {
            0
        };
        let border_pieces = border_bodies.len();

        let (sketch, _) = self.fitted_text(wording, font, available)?;
        let mut accent_bodies = finish_and_extrude(&sketch, "Text", self.relief)?;
        accent_bodies.extend(border_bodies);
        if preview {
            return preview_result(wording, "Rectangle", &plate_bodies, &accent_bodies,
                plate_color, accent_color, json!({"border_rings":rings.len()+modern_rings}));
        }
        let (accent, other_bodies) = accent_bodies
            .split_first()
            .ok_or_else(|| invalid("wording", "No lettering bodies were created"))?;
        if !other_bodies.is_empty() {
            run(
                "solid.combine",
                json!({
                    "target": accent, "tools": other_bodies, "operation": "join", "touching": "one_body"
                }),
            )?;
        }
        run(
            "appearance.assign",
            json!({"bodies": plate_bodies, "color": plate_color}),
        )?;
        run(
            "appearance.assign",
            json!({"bodies": [accent], "color": accent_color}),
        )?;
        Ok(json!({
            "wording": wording,
            "border_rings": rings.len() + modern_rings,
            "border_pieces": border_pieces
        }))
    }

    fn fitted_text(
        &self,
        wording: &str,
        font: &str,
        available: [f64; 2],
    ) -> Result<(Value, String), PluginError> {
        let sketch = start_sketch(self.thickness)?;
        let initial_height = available[1];
        let mut params = json!({
            "text": wording, "at": [0, 0], "height": initial_height, "bold": self.bold
        });
        if !font.is_empty() {
            params["font"] = json!(font);
        }
        let text = run("sketch.text", params)?;
        let link = text["link"]
            .as_str()
            .ok_or_else(|| invalid("wording", "The text has no sketch link"))?;
        let (low, high) = text_bounds(&sketch, link)?;
        let mut scale = (available[0] / (high[0] - low[0])).min(available[1] / (high[1] - low[1]));
        if self.font_height > 0.0 {
            scale = scale.min(self.font_height / initial_height);
        }
        run(
            "sketch.edit_text",
            json!({
                "link": link,
                "height": initial_height * scale,
                "at": [
                    -(low[0] + high[0]) * scale / 2.0,
                    -(low[1] + high[1]) * scale / 2.0
                ]
            }),
        )?;
        Ok((sketch, link.to_string()))
    }

    fn create_contour(
        &self,
        wording: &str,
        font: &str,
        plate_color: &str,
        accent_color: &str,
        preview: bool,
    ) -> Result<Value, PluginError> {
        if !(0.5..=30.0).contains(&self.outline_width) {
            return Err(invalid(
                "h_outline_width",
                "Outline width must be 0.5–30 mm",
            ));
        }
        if self.join_backing
            && self.bridge_width != 0.0
            && !(0.8..=20.0).contains(&self.bridge_width)
        {
            return Err(invalid(
                "h_bridge_width",
                "Join width must be 0 (auto) or 0.8–20 mm",
            ));
        }
        let margin = self.outline_width
            + if self.join_backing {
                self.bridge_width / 2.0
            } else {
                0.0
            };
        let available = [self.width - 2.0 * margin, self.height - 2.0 * margin];
        if available[0] < 1.0 || available[1] < 1.0 {
            return Err(invalid(
                "h_outline_width",
                "Increase plate dimensions or reduce outline/bridge width",
            ));
        }
        let (sketch, link) = self.fitted_text(wording, font, available)?;
        let geometry = run("sketch.inspect", json!({"sketch": sketch}))?;
        let paths = contour::backing(
            &geometry,
            &link,
            self.outline_width,
            self.join_backing,
            self.bridge_width,
        )
        .map_err(|e| invalid("h_backing", e))?;
        if preview {
            let accent_bodies = finish_and_extrude(&sketch, "Text", self.relief)?;
            let mut plate_bodies = Vec::new();
            // Keep each island and approximate only the backing's curved outline.
            // Native linked lettering remains exact. Full-quality backing is used on Create Sign.
            let tolerance = (self.outline_width * 0.12).min(0.20);
            let mut vertex_count = 0;
            for path in &paths {
                let simplified = clipper2_rust::simplify_path(path, tolerance, true);
                let outline = if simplified.len() >= 3 && clipper2_rust::area(&simplified) > 1e-6 {
                    &simplified
                } else {
                    path
                };
                let plate = start_sketch(0.0)?;
                let points: Vec<_> = outline.iter().map(|p| [p.x, p.y]).collect();
                vertex_count += points.len();
                run("sketch.line", json!({"points":points,"closed":true,"infer":false,"connect":false}))?;
                plate_bodies.extend(finish_and_extrude(&plate, "Plate", self.thickness)?);
            }
            return preview_result(wording, "Contour", &plate_bodies, &accent_bodies,
                plate_color, accent_color, json!({"backing_pieces":paths.len(),"outline_vertices":vertex_count}));
        }
        let accent_bodies = finish_and_extrude(&sketch, "Text", self.relief)?;
        let (accent, others) = accent_bodies
            .split_first()
            .ok_or_else(|| invalid("wording", "No lettering bodies were created"))?;
        if !others.is_empty() {
            run(
                "solid.combine",
                json!({"target":accent,"tools":others,"operation":"join","touching":"one_body"}),
            )?;
        }
        let mut plate_bodies = Vec::new();
        // One independent native sketch/extrusion per backing island.
        for path in &paths {
            let plate = start_sketch(0.0)?;
            let points: Vec<_> = path.iter().map(|p| [p.x, p.y]).collect();
            run(
                "sketch.line",
                json!({"points":points,"closed":true,"infer":false,"connect":false}),
            )?;
            plate_bodies.extend(finish_and_extrude(&plate, "Plate", self.thickness)?);
        }
        run(
            "appearance.assign",
            json!({"bodies":plate_bodies,"color":plate_color}),
        )?;
        run(
            "appearance.assign",
            json!({"bodies":[accent],"color":accent_color}),
        )?;
        Ok(
            json!({"wording":wording,"backing":"Contour","backing_pieces":paths.len(),"outline_width":self.outline_width,"border_rings":0,"border_pieces":0}),
        )
    }

    fn rectangle(&self, inset: f64, radius: f64) -> Result<(), PluginError> {
        let x = self.width / 2.0 - inset;
        let y = self.height / 2.0 - inset;
        let mut args = json!({"p0": [-x, -y], "p1": [x, y], "connect": false});
        let command = if radius > 0.0 {
            args["radius"] = json!(radius);
            "sketch.rectangle.rounded"
        } else {
            "sketch.rectangle.two_point"
        };
        run(command, args)?;
        Ok(())
    }
}

fn start_sketch(offset: f64) -> Result<Value, PluginError> {
    let result = run("sketch.create", json!({"plane": "XY", "offset": offset}))?;
    result
        .get("sketch")
        .filter(|id| id.is_number())
        .cloned()
        .ok_or_else(|| invalid("sketch", "SolidCraft did not return a sketch ID"))
}

fn text_bounds(sketch: &Value, link: &str) -> Result<([f64; 2], [f64; 2]), PluginError> {
    let result = run("sketch.inspect", json!({"sketch": sketch}))?;
    // Text curves are lines and rational conics. The bounds of their linked
    // endpoints and control points conservatively enclose the printed outlines.
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for point in result["points"].as_array().into_iter().flatten() {
        if point["link"].as_str() == Some(link) {
            if let (Some(x), Some(y)) = (point["at"][0].as_f64(), point["at"][1].as_f64()) {
                for (axis, coordinate) in [x, y].into_iter().enumerate() {
                    low[axis] = low[axis].min(coordinate);
                    high[axis] = high[axis].max(coordinate);
                }
            }
        }
    }
    if high[0] <= low[0] || high[1] <= low[1] {
        return Err(invalid(
            "wording",
            "The selected font produced no printable outline",
        ));
    }
    Ok((low, high))
}

// Keep the preview's bodies separate, avoiding the costly Boolean joins.
// The host discards them after drawing. Fit is applied only once per open dialog.
fn preview_result(
    wording: &str,
    backing: &str,
    plate: &[String],
    accent: &[String],
    plate_color: &str,
    accent_color: &str,
    mut result: Value,
) -> Result<Value, PluginError> {
    if plate.is_empty() || accent.is_empty() {
        return Err(invalid("preview", "No preview bodies were created"));
    }
    run("appearance.assign", json!({"bodies":plate,"color":plate_color}))?;
    run("appearance.assign", json!({"bodies":accent,"color":accent_color}))?;
    run("view.fit", json!({}))?;
    result["wording"] = json!(wording);
    result["backing"] = json!(backing);
    result["preview"] = json!(true);
    result["geometry"] = json!("solid");
    result["preview_bodies"] = json!(plate.len() + accent.len());
    Ok(result)
}

fn finish_and_extrude(
    sketch: &Value,
    name: &str,
    distance: f64,
) -> Result<Vec<String>, PluginError> {
    run("sketch.finish", json!({}))?;
    let result = run(
        "solid.extrude",
        json!({
            "sketch": sketch, "operation": "new", "distance": distance, "body_name": name
        }),
    )?;
    serde_json::from_value(result["created_bodies"].clone())
        .map_err(|error| invalid("extrude", error.to_string()))
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|error| invalid(command, error.to_string()))
}

fn selected_color<'a>(
    field: &str,
    choice: &'a str,
    custom: &'a str,
) -> Result<&'a str, PluginError> {
    let (field, color) = if choice == "custom" {
        (format!("{field}_color"), custom.trim())
    } else {
        (format!("{field}_choice"), choice)
    };
    if color
        .strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|digit| digit.is_ascii_hexdigit()))
    {
        Ok(color)
    } else {
        Err(invalid(
            &field,
            "Choose a preset or enter a colour in #RRGGBB format",
        ))
    }
}

fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.into(),
    })
}

export!(Plugin);

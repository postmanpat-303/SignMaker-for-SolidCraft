use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

use craft::plugin::{
    commands,
    types::{FieldFailure, PluginError},
};
use exports::craft::plugin::entry::Guest;
use exports::craft::plugin::dialog_provider;

mod borders;
mod presets;
mod round;
mod round_layout;
mod contour;
use contour::Quality;

struct Plugin;

mod favourites;
mod saved;
use saved::Signs;

struct MagnetPockets {
    centers: Vec<[f64; 2]>,
    diameter: f64,
    depth: f64,
    floor: f64,
    pause_height: f64,
}

struct PlateLayout {
    holes: Vec<[f64; 2]>,
    text_low: [f64; 2],
    text_high: [f64; 2],
}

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
    Round,
    Rectangle,
    Contour,
}

#[derive(Default, Deserialize, Serialize, PartialEq, Clone, Copy)]
enum SignType {
    #[default]
    Sign,
    Keyring,
    #[serde(rename = "Garden marker")]
    GardenMarker,
}

#[derive(Default, Deserialize)]
enum RingSide {
    #[default]
    Left,
    Right,
}

mod lettering;
use lettering::Style;

#[derive(Deserialize)]
#[serde(default)]
struct Sign {
    #[serde(skip)]
    edit_preview: bool,
    sign_type: SignType,
    ring_side: RingSide,
    ring_diameter: f64,
    stake_width: f64,
    stake_length: f64,
    #[serde(rename = "d_wording", alias = "wording")]
    wording: String,
    d_line_2: String,
    d_line_3: String,
    e_font_2: String,
    e_font_3: String,
    d_alignment: String,
    d_spacing: f64,
    #[serde(rename = "b_plate_width", alias = "width")]
    width: f64,
    #[serde(rename = "a_plate_height", alias = "height")]
    height: f64,
    #[serde(rename = "c_plate_thickness", alias = "thickness")]
    thickness: f64,
    #[serde(rename = "j_relief", alias = "relief")]
    relief: f64,
    lettering_style: Style,
    #[serde(rename = "e_font", alias = "font_preset")]
    font_preset: String,
    #[serde(rename = "e_font_family", alias = "h_custom_font", alias = "font")]
    font: String,
    #[serde(rename = "f_bold", alias = "bold")]
    bold: bool,
    #[serde(rename = "g_font_height", alias = "font_height")]
    font_height: f64,
    auto_fit: bool,
    line_1_size: f64,
    line_2_size: f64,
    line_3_size: f64,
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
    round_diameter: f64,
    round_layout: round::Layout,
    h_contour_quality: Quality,
    #[serde(rename = "h_outline_width", alias = "outline_width")]
    outline_width: f64,
    #[serde(rename = "h_join_backing", alias = "join_backing")]
    join_backing: bool,
    #[serde(rename = "h_bridge_width", alias = "bridge_width")]
    bridge_width: f64,
    #[serde(rename = "c_screw_hole_count", alias = "screw_hole_count")]
    screw_hole_count: usize,
    #[serde(default)]
    c_screw_hole_placement: MountPlacement,
    #[serde(rename = "c_screw_hole_diameter", alias = "screw_hole_diameter")]
    screw_hole_diameter: f64,
    c_screw_hole_1: HolePosition,
    c_screw_hole_2: HolePosition,
    c_screw_hole_3: HolePosition,
    c_screw_hole_4: HolePosition,
    magnet_count: usize,
    magnet_size: String,
    magnet_diameter: f64,
    magnet_thickness: f64,
    magnet_pause_height: Option<f64>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum MountPlacement {
    #[default]
    Inside,
    Outside,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum HolePosition {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl HolePosition {
    fn direction(self) -> [f64; 2] {
        match self {
            Self::Left => [-1.0, 0.0],
            Self::Right => [1.0, 0.0],
            Self::Top => [0.0, 1.0],
            Self::Bottom => [0.0, -1.0],
            Self::TopLeft => [-1.0, 1.0],
            Self::TopRight => [1.0, 1.0],
            Self::BottomLeft => [-1.0, -1.0],
            Self::BottomRight => [1.0, -1.0],
        }
    }
}

impl Default for Sign {
    fn default() -> Self {
        Self {
            edit_preview: false,
            sign_type: SignType::Sign,
            ring_side: RingSide::Left,
            ring_diameter: 5.0,
            stake_width: 10.0,
            stake_length: 90.0,
            wording: "Welcome".into(),
            d_line_2: String::new(),
            d_line_3: String::new(),
            e_font_2: String::new(),
            e_font_3: String::new(),
            d_alignment: "Centre".into(),
            d_spacing: 1.5,
            width: 63.0,
            height: 15.0,
            thickness: 0.8,
            relief: 1.0,
            lettering_style: Style::Raised,
            font_preset: "SolidCraft Default".into(),
            font: String::new(),
            bold: false,
            font_height: 0.0,
            auto_fit: true,
            line_1_size: 6.0,
            line_2_size: 6.0,
            line_3_size: 6.0,
            plate_color: "#FFFFFF".into(),
            accent_color: "#000000".into(),
            plate_choice: "custom".into(),
            accent_choice: "custom".into(),
            border: Border::None,
            backing: Backing::Rectangle,
            round_diameter: 100.0,
            round_layout: round::Layout::Curved,
            h_contour_quality: Quality::Automatic,
            outline_width: 2.0,
            join_backing: true,
            bridge_width: 0.0,
            screw_hole_count: 0,
            screw_hole_diameter: 3.5,
            c_screw_hole_placement: MountPlacement::Inside,
            c_screw_hole_1: HolePosition::Left,
            c_screw_hole_2: HolePosition::Right,
            c_screw_hole_3: HolePosition::Top,
            c_screw_hole_4: HolePosition::Bottom,
            magnet_count: 0,
            magnet_size: "6x2".into(),
            magnet_diameter: 6.0,
            magnet_thickness: 2.0,
            magnet_pause_height: None,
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

// Full-width choices stay accessible when the host expands its floating scrollbar.
// Retain the boolean storage and script interface used by earlier builds.
const SWITCHES: [(&str, &str, &str); 3] = [
    ("auto_fit", "sizing", "Auto fit"),
    ("f_bold", "weight", "Bold"),
    ("h_join_backing", "pieces", "Joined"),
];

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let mut settings: Value = serde_json::from_str(&params)
            .map_err(|error| invalid("inputs", error.to_string()))?;
        if let Some(fields) = settings.as_object_mut() {
            for (key, choice, yes) in SWITCHES {
                if let Some(value) = fields.remove(choice) {
                    fields.insert(key.into(), json!(value == yes));
                }
            }
        }
        match entry.as_str() {
            "edit-sign" => {
                let id = settings["sign_id"].as_str().unwrap_or("");
                if id.is_empty() {
                    if run("plugin.preview", json!({}))?["preview"] == true {
                        return Ok("{}".into());
                    }
                    return Err(invalid("sign_id", "No editable sign selected. Choose a sign first."));
                }
                if settings["loaded_sign"] != id {
                    return Err(invalid("sign_id", "Reopen Edit Sign to load this sign's settings."));
                }
                // A partial CLI edit without its shape controller can have a supplied
                // diameter stripped by the host before conditional defaults resolve.
                if settings["h_backing"] == "Round"
                    && (settings.get("round_diameter").is_none() || settings.get("round_layout").is_none())
                {
                    return Err(invalid("round_diameter", "Include h_backing set to Round when editing the diameter or lettering layout."));
                }
                // A partial CLI edit can lose size fields before the dialog hook
                // restores the saved wording. Never substitute 6 mm in that case.
                if settings["auto_fit"] == false {
                    for (i, key) in ["d_wording", "d_line_2", "d_line_3"].iter().enumerate() {
                        if !settings[*key].as_str().unwrap_or("").trim().is_empty()
                            && settings.get(format!("line_{}_size", i + 1)).is_none() {
                            return Err(Sign::size_error(i, "Include both the wording and size when editing manually."));
                        }
                    }
                }
                if let Some(fields) = settings.as_object_mut() { fields.remove("loaded_sign"); }
                save_sign(settings, true).map(|result| result.to_string())
            }
            "create-sign" | "apply-sign-changes" => {
                save_sign(settings, entry == "apply-sign-changes").map(|result| result.to_string())
            }
            _ => Err(invalid("entry", "Unknown Sign Maker entry")),
        }
    }
}

impl dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        let inputs: Value = serde_json::from_str(&values)
            .map_err(|error| invalid("inputs", error.to_string()))?;
        let mut patch = if entry == "edit-sign" {
            Signs::load()?.edit_fields(&inputs)?
        } else {
            let sign: Sign = serde_json::from_str(&values)
                .map_err(|error| invalid("inputs", error.to_string()))?;
            sign.dialog_hints()?
        };
        if entry != "apply-sign-changes" {
            favourites::patch(&inputs, &mut patch, entry == "create-sign")?;
        }
        // The schema derives the dropdown defaults from the saved boolean
        // controls. A second hook default would override explicit CLI edits.
        for (key, _, _) in SWITCHES {
            patch[key]["visible"] = json!(false);
        }
        Ok(patch.to_string())
    }
}

impl Sign {
    fn dialog_hints(&self) -> Result<Value, PluginError> {
        let sign = self;
        if sign.backing == Backing::Round && sign.round_layout == round::Layout::Curved {
            return Ok(json!({"round_layout":{"hint":"Line 1 follows the top arc, line 2 the bottom arc. Line 3 goes straight across the centre."}}));
        }
        if sign.sign_type == SignType::GardenMarker {
            let hint = format!("Overall height {:.1} mm including the stake.", sign.height + sign.stake_length);
            return Ok(json!({"stake_length": {"hint": hint}}));
        }
        if sign.sign_type != SignType::Sign || sign.backing != Backing::Rectangle || sign.magnet_count == 0 {
            return Ok(json!({}));
        }
        let (_, depth, pause) = sign.magnet_dimensions()?;
        let hint = if pause < depth + MAGNET_WALL - 1e-8 {
            format!("Set 0 for automatic, or enter at least {:.2} mm.", depth + MAGNET_WALL)
        } else {
            let plate = sign.thickness.max(pause + MAGNET_WALL + sign.cut_depth());
            format!("Pocket ceiling Z {pause:.2} mm · Finished backing {plate:.2} mm")
        };
        let (_, clearance) = sign.border.layout();
        let directions = sign.hole_directions()?;
        let layout = sign.plate_layout(&directions, clearance);
        let pockets = layout.and_then(|layout| sign.magnet_pockets(&layout.holes, sign.screw_hole_diameter / 2.0));
        let fit_hint = match pockets {
            Ok(Some(pockets)) if pockets.centers.len() == 1 => "One pocket fits with these settings.".into(),
            Ok(Some(pockets)) => format!("{} pockets fit with these settings.", pockets.centers.len()),
            Err(PluginError::InvalidInput(error)) if error.field == "magnet_count" => error.reason,
            _ => String::new(),
        };
        let mut patches = json!({"magnet_pause_height":{"hint":hint}});
        if !fit_hint.is_empty() {
            patches["magnet_count"] = json!({"hint":fit_hint});
        }
        Ok(patches)
    }
}

const MAGNET_WALL: f64 = 0.8;
const MAX_MAGNET_POCKETS: usize = 32;

fn backing_height(requested: f64, ceiling: f64, cut: f64) -> Result<f64, PluginError> {
    let height = if cut > 0.0 || ceiling > 0.0 {
        requested.max(ceiling + MAGNET_WALL + cut)
    } else {
        requested
    };
    if height > 100.0 {
        return Err(invalid("j_relief", "Reduce lettering depth or magnet pause height to keep the backing within 100 mm."));
    }
    Ok(height)
}

fn timeline() -> Result<Vec<u64>, PluginError> {
    let document = run("document.inspect", json!({"timeline": "summary", "bodies": false}))?;
    let rows = document["timeline"].as_array()
        .ok_or_else(|| invalid("sign_id", "Could not read the design timeline."))?;
    if document["marker"].as_u64() != Some(rows.len() as u64) || !document["active_sketch"].is_null() {
        return Err(invalid("sign_id", "Finish the active sketch and move the timeline marker to the end."));
    }
    rows.iter().map(|row| row["id"].as_u64()
        .ok_or_else(|| invalid("sign_id", "Could not identify a timeline feature."))).collect()
}

fn active_component() -> Result<u64, PluginError> {
    run("component.list", json!({}))?["active"].as_u64()
        .ok_or_else(|| invalid("sign_id", "Could not identify the active component."))
}

fn save_sign(mut settings: Value, editing: bool) -> Result<Value, PluginError> {
    // Direct commands do not receive the dialog's conditional defaults.
    // Persist resolved values so Edit Sign reopens the same dimensions.
    let defaults = match settings["sign_type"].as_str() {
        Some("Keyring") => Some((55, 20, "Keys")),
        Some("Garden marker") => Some((80, 26, "Basil")),
        _ => None,
    };
    if let Some((width, height, text)) = defaults {
        for (key, alias, value) in [
            ("b_plate_width", "width", json!(width)),
            ("a_plate_height", "height", json!(height)),
            ("c_plate_thickness", "thickness", json!(3)),
            ("d_wording", "wording", json!(text)),
        ] {
            if settings.get(key).is_none() && settings.get(alias).is_none() {
                settings[key] = value;
            }
        }
    }
    let favourite = favourites::Request::take(&mut settings)?;
    let mut sign: Sign = serde_json::from_value(settings.clone())
        .map_err(|error| invalid("inputs", error.to_string()))?;
    let preview = run("plugin.preview", json!({}))?["preview"] == true;
    if preview && !editing {
        return sign.create_with_style();
    }
    let mut previous = timeline()?;
    let mut signs = Signs::load()?;
    if editing {
        signs.remove_selected(&settings, &mut previous)?;
        sign.edit_preview = preview;
    }

    let mut result = sign.create_with_style()?;
    if !preview {
        let current = timeline()?;
        let features = current.strip_prefix(previous.as_slice())
            .ok_or_else(|| invalid("sign_id", "Sign Maker could not identify the new features."))?;
        if let Some(fields) = settings.as_object_mut() {
            fields.remove("sign_id");
        }
        favourite.commit(&settings)?;
        result["sign_id"] = json!(signs.append(settings, features, &current)?);
    }
    Ok(result)
}

impl Sign {
    fn line_size(&self, index: usize) -> f64 {
        [self.line_1_size, self.line_2_size, self.line_3_size][index]
    }

    fn size_error(index: usize, reason: &str) -> PluginError {
        invalid(&format!("line_{}_size", index + 1), format!("Line {}: {reason}", index + 1))
    }

    // SolidCraft colours new bodies from their appearance, but tints changed
    // bodies by name. Use unique names only in the discarded edit preview.
    fn plate_name(&self) -> &'static str {
        if self.edit_preview { "Sign preview plate" } else { "Plate" }
    }

    fn create(&mut self) -> Result<Value, PluginError> {
        if self.sign_type != SignType::Sign {
            self.backing = Backing::Rectangle;
            self.border = Border::None;
            self.screw_hole_count = 0;
            self.magnet_count = 0;
        }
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
        self.thickness = backing_height(self.thickness, 0.0, self.cut_depth())?;
        let wording = self.wording.trim();
        if !self.auto_fit {
            for (i, line) in [wording, self.d_line_2.trim(), self.d_line_3.trim()].iter().enumerate() {
                if !line.is_empty() && !(0.1..=1000.0).contains(&self.line_size(i)) {
                    return Err(Self::size_error(i, "Enter a font size from 0.1 to 1000 mm."));
                }
            }
        }
        for (field, line) in [("d_wording", wording), ("d_line_2", self.d_line_2.trim()),
                              ("d_line_3", self.d_line_3.trim())] {
            if (field == "d_wording" && line.is_empty()) || line.chars().count() > 80
                || line.chars().any(char::is_control) {
                return Err(invalid(field, "Enter up to 80 printable characters per line. Line 1 is required."));
            }
        }
        if !(0.1..=100.0).contains(&self.d_spacing) {
            return Err(invalid("d_spacing", "Choose a gap from 0.1 to 100 mm."));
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
        let full_text = [wording, self.d_line_2.trim(), self.d_line_3.trim()]
            .into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
        if self.backing == Backing::Round {
            return self.create_round(&full_text, font, plate_color, accent_color, preview);
        }
        if self.backing == Backing::Contour {
            return self.create_contour(wording, font, plate_color, accent_color, preview).map(|mut result| {
                result["wording"] = json!(full_text);
                result["sign_type"] = json!(self.sign_type);
                result
            });
        }

        let shorter = self.width.min(self.height);
        let (rings, clearance) = self.border.layout();
        let positions = self.hole_directions()?;
        let external = matches!(self.c_screw_hole_placement, MountPlacement::Outside);
        let radius = if self.sign_type == SignType::Keyring {
            self.ring_diameter / 2.0
        } else {
            self.screw_hole_diameter / 2.0
        };
        let mut stake = None;
        let PlateLayout { holes, text_low, text_high } = match self.sign_type {
            SignType::Sign => self.plate_layout(&positions, clearance)?,
            SignType::Keyring => {
                let [x, y, left, bottom, right, top] = presets::keyring(
                    self.width, self.height, self.ring_diameter, matches!(self.ring_side, RingSide::Right),
                ).ok_or_else(|| invalid("ring_diameter",
                    "Allow the hole diameter plus 4 mm in height and 10.5 mm in width."))?;
                PlateLayout {
                    holes: vec![[x, y]], text_low: [left, bottom], text_high: [right, top],
                }
            }
            SignType::GardenMarker => {
                let [left, right, bottom, taper, end, margin] =
                    presets::marker(self.width, self.height, self.stake_width, self.stake_length)
                    .ok_or_else(|| invalid("stake_width", "Make the label at least 8 mm wider than the stake."))?;
                let x = self.width / 2.0;
                // One closed profile with sloping shoulders and a 1 mm flat tip.
                stake = Some([
                    [-x, -bottom], [x, -bottom], [x, bottom], [right + 3.0, bottom],
                    [right, bottom - 3.0], [right, taper], [0.5, end], [-0.5, end],
                    [left, taper], [left, bottom - 3.0], [left - 3.0, bottom], [-x, bottom],
                ]);
                PlateLayout {
                    holes: Vec::new(), text_low: [-x + margin, bottom + margin],
                    text_high: [x - margin, -bottom - margin],
                }
            }
        };
        let available = [text_high[0] - text_low[0], text_high[1] - text_low[1]];
        if available.iter().any(|size| *size < 1.0) {
            return Err(invalid(
                "screw holes",
                "Use a larger plate or move the holes to leave room for the lettering",
            ));
        }
        let text_center = [
            (text_low[0] + text_high[0]) / 2.0,
            (text_low[1] + text_high[1]) / 2.0,
        ];
        let magnets = self.magnet_pockets(&holes, radius)?;
        if let Some(pockets) = &magnets {
            self.thickness = backing_height(self.thickness, pockets.pause_height, self.cut_depth())?;
        }
        let plate_bodies = if external && self.screw_hole_count > 0 {
            use clipper2_rust::PointD;
            let x = self.width / 2.0;
            let y = self.height / 2.0;
            let rectangle = vec![PointD::new(-x, -y), PointD::new(x, -y), PointD::new(x, y), PointD::new(-x, y)];
            self.mounted_backing(vec![rectangle], &positions, Quality::Standard)?.0
        } else {
            let plate = start_sketch(0.0)?;
            if let Some(points) = stake {
                run("sketch.line", json!({
                    "points": points, "closed": true, "infer": false, "connect": false
                }))?;
            } else if self.sign_type == SignType::Keyring {
                self.rectangle(0.0, 3.0)?;
            } else {
                self.rectangle(0.0, 0.0)?;
            }
            for center in &holes {
                run(
                    "sketch.circle.center",
                    json!({"center": center, "radius": radius, "connect": false}),
                )?;
            }
            let plate_profile = (!holes.is_empty()).then_some(text_center);
            extrude_profile(&plate, self.plate_name(), self.thickness, plate_profile)?
        };
        if let Some(pockets) = &magnets {
            for &[x, y] in &pockets.centers {
                run("solid.cylinder", json!({
                    "base": [x, y, pockets.floor], "diameter": pockets.diameter,
                    "height": pockets.depth, "operation": "cut", "targets": &plate_bodies,
                    "name": format!("Magnet pocket (pause at Z {:.2} mm)", pockets.pause_height)
                }))?;
            }
        }

        // Draw the frame first so each dash doesn't trigger another font evaluation.
        // Text fitting measures only the points belonging to each text link.
        let mut sketch = self.letter_sketch()?;
        // Reserve the same physical space for asymmetric holes on the reversed plane.
        let local_center = if self.lettering_style == Style::Stamp {
            [-text_center[0], text_center[1]]
        } else {
            text_center
        };
        for &(outer, inner) in rings {
            let radius = shorter
                * match self.border {
                    Border::Rounded => 0.20,
                    Border::Capsule => 0.49,
                    _ => 0.0,
                };
            self.rectangle(outer * shorter, radius - outer * shorter)?;
            self.rectangle(inner * shorter, radius - inner * shorter)?;
        }
        let (modern_rings, segments) = if self.border.uses_segments() {
            self.border.draw_segments(self.width, self.height)?
        } else {
            (0, 0)
        };
        let border_pieces = rings.len() + segments;
        let mut accent_bodies = Vec::new();
        if self.lettering_style.cuts() && border_pieces > 0 {
            accent_bodies = extrude(&sketch, json!({
                "distance": self.relief, "touching": "one_body",
                "body_name": if self.edit_preview { "Sign preview border" } else { "Border" }
            }))?;
            sketch = self.letter_sketch()?;
        }
        if let Err(error) = self.fitted_text(&sketch, wording, font, available, local_center) {
            return self.fit_warning(error, preview, &plate_bodies, available, text_center);
        }
        run("sketch.finish", json!({}))?;
        accent_bodies.extend(self.form_letters(&sketch, &plate_bodies)?);
        let mut result = json!({
            "wording": full_text, "border_rings": rings.len() + modern_rings,
            "border_pieces": border_pieces, "screw_holes": self.screw_hole_count
        });
        result["sign_type"] = json!(self.sign_type);
        match self.sign_type {
            SignType::Keyring => {
                result["ring_center_mm"] = json!(holes[0]);
                result["ring_diameter_mm"] = json!(self.ring_diameter);
            }
            SignType::GardenMarker => {
                result["overall_height_mm"] = json!(self.height + self.stake_length);
            }
            SignType::Sign => {}
        }
        if let Some(pockets) = magnets {
            result["magnet_pockets"] = json!(pockets.centers.len());
            result["magnet_centers_mm"] = json!(pockets.centers);
            result["slicer_pause_height_mm"] = json!(pockets.pause_height);
        }
        if preview {
            return preview_result(&full_text, "Rectangle", &plate_bodies, &accent_bodies,
                plate_color, accent_color, result);
        }
        run(
            "appearance.assign",
            json!({"bodies": plate_bodies, "color": plate_color}),
        )?;
        lettering::colour(&accent_bodies, accent_color)?;
        Ok(result)
    }

    fn magnet_dimensions(&self) -> Result<(f64, f64, f64), PluginError> {
        let (diameter, thickness) = match self.magnet_size.as_str() {
            "6x2" => (6.0, 2.0),
            "8x3" => (8.0, 3.0),
            "10x3" => (10.0, 3.0),
            "custom" => (self.magnet_diameter, self.magnet_thickness),
            _ => return Err(invalid("magnet_size", "Choose a disc magnet size")),
        };
        if !(2.0..=25.0).contains(&diameter) || !(0.5..=10.0).contains(&thickness) {
            return Err(invalid("magnet_size", "Enter a diameter of 2–25 mm and thickness of 0.5–10 mm"));
        }
        let diameter = diameter + 0.4;
        let depth = thickness + 0.2;
        let pause_height = match self.magnet_pause_height {
            None | Some(0.0) => 1.0 + depth,
            Some(height) => height,
        };
        Ok((diameter, depth, pause_height))
    }

    fn magnet_pockets(&self, screw_holes: &[[f64; 2]], screw_radius: f64) -> Result<Option<MagnetPockets>, PluginError> {
        if self.magnet_count == 0 {
            return Ok(None);
        }
        if self.magnet_count > MAX_MAGNET_POCKETS {
            return Err(invalid("magnet_count", "Choose up to 32 magnet pockets."));
        }
        let (diameter, depth, pause_height) = self.magnet_dimensions()?;
        let floor = pause_height - depth;
        if !pause_height.is_finite() || floor < MAGNET_WALL - 1e-8 || pause_height + MAGNET_WALL > 100.0 {
            return Err(invalid("magnet_pause_height", format!(
                "Use a pause height between {:.2} and 99.2 mm for this magnet.",
                depth + MAGNET_WALL
            )));
        }
        let radius = diameter / 2.0;
        let pitch = diameter + MAGNET_WALL;
        let usable = [self.width - diameter - 2.0 * MAGNET_WALL, self.height - diameter - 2.0 * MAGNET_WALL];
        if usable.iter().any(|&span| span < -1e-8) {
            return Err(invalid("magnet_count", "This magnet is too large for the plate dimensions."));
        }
        let usable = usable.map(|span| span.max(0.0));
        let capacity = usable.map(|span| ((span / pitch + 1e-8).floor() as usize + 1).min(MAX_MAGNET_POCKETS));
        let clear = |[x, y]: [f64; 2]| screw_holes.iter().all(|hole|
            (x - hole[0]).hypot(y - hole[1]) >= radius + screw_radius + MAGNET_WALL);
        let center = |index: usize, count: usize, span: f64| {
            if count == 1 { 0.0 } else { (index as f64 / (count - 1) as f64 - 0.5) * span }
        };
        // Full mirrored rows with an optional centre. Try the long axis first.
        let n = self.magnet_count;
        let long = usize::from(usable[1] > usable[0]);
        for axis in [long, 1 - long] {
            for rows in 2..=capacity[1 - axis].min(n / 2) {
                let cols = n / rows;
                let remainder = n % rows;
                let separate_center = rows % 2 == 0 && remainder % 2 == 1;
                if cols + usize::from(remainder >= 2 || (remainder == 1 && !separate_center)) > capacity[axis] {
                    continue;
                }
                let mut centers = Vec::with_capacity(n);
                for i in 0..rows {
                    // Allocate extra pairs to opposite outer rows, then the middle.
                    let extra = i.min(rows - 1 - i) < remainder / 2
                        || (2 * i + 1 == rows && remainder % 2 == 1);
                    let count = cols + usize::from(extra);
                    for j in 0..count {
                        let mut p = [0.0; 2];
                        p[axis] = center(j, count, usable[axis]);
                        p[1 - axis] = center(i, rows, usable[1 - axis]);
                        centers.push(p);
                    }
                }
                if separate_center {
                    if centers.iter().any(|p| p[0].hypot(p[1]) < pitch - 1e-8) { continue; }
                    centers.push([0.0, 0.0]);
                }
                if centers.iter().copied().all(clear) {
                    return Ok(Some(MagnetPockets { centers, diameter, depth, floor, pause_height }));
                }
            }
        }
        let mut max_fit = 0;
        // Prefer a single row, then try taller layouts and avoid existing screw holes.
        for rows in 1..=capacity[1] {
            for columns in 1..=capacity[0] {
                let compact = [pitch * (columns - 1) as f64, pitch * (rows - 1) as f64];
                for [span_x, span_y] in [usable, compact, [compact[0], usable[1]], [usable[0], compact[1]]] {
                    let mut centers = Vec::new();
                    for row in 0..rows {
                        for column in 0..columns {
                            let x = center(column, columns, span_x);
                            let y = center(row, rows, span_y);
                            if clear([x, y]) {
                                centers.push([x, y]);
                            }
                        }
                    }
                    max_fit = max_fit.max(centers.len());
                    if centers.len() >= self.magnet_count {
                        let distributed = (0..self.magnet_count)
                            .map(|index| centers[(2 * index + 1) * centers.len() / (2 * self.magnet_count)])
                            .collect();
                        return Ok(Some(MagnetPockets { centers: distributed, diameter, depth, floor, pause_height }));
                    }
                }
            }
        }
        Err(invalid("magnet_count", format!(
            "The layout fits up to {max_fit} pockets with these dimensions and screw holes. Reduce the count or choose smaller magnets."
        )))
    }

    fn hole_directions(&self) -> Result<Vec<[f64; 2]>, PluginError> {
        if self.screw_hole_count > 0 && !(1.0..=50.0).contains(&self.screw_hole_diameter) {
            return Err(invalid("screw holes", "Enter a hole diameter between 1 and 50 mm"));
        }
        let positions = [self.c_screw_hole_1, self.c_screw_hole_2, self.c_screw_hole_3, self.c_screw_hole_4];
        positions.get(..self.screw_hole_count)
            .map(|positions| positions.iter().map(|position| position.direction()).collect())
            .ok_or_else(|| invalid("screw holes", "Choose between zero and four holes"))
    }

    fn plate_layout(&self, directions: &[[f64; 2]], clearance: f64) -> Result<PlateLayout, PluginError> {
        let margin = clearance * self.width.min(self.height);
        let half = [self.width / 2.0 - margin, self.height / 2.0 - margin];
        let mut layout = PlateLayout { holes: Vec::new(), text_low: [-half[0], -half[1]], text_high: half };
        if directions.is_empty() || matches!(self.c_screw_hole_placement, MountPlacement::Outside) {
            return Ok(layout);
        }
        let radius = self.screw_hole_diameter / 2.0;
        let gap = 1.0;
        if half.iter().any(|side| *side < radius + gap) {
            return Err(invalid("screw holes", "Use a larger plate or a smaller hole diameter"));
        }
        for &[x, y] in directions {
            let center = [x * (half[0] - radius - gap), y * (half[1] - radius - gap)];
            if layout.holes.iter().any(|other| {
                (center[0] - other[0]).hypot(center[1] - other[1]) < 2.0 * radius + gap
            }) {
                return Err(invalid("screw holes", "Move the holes farther apart or use a smaller diameter"));
            }
            layout.holes.push(center);
            // Reserve the closest side for each hole when fitting the lettering.
            let axis = usize::from(x == 0.0);
            if center[axis] < 0.0 {
                layout.text_low[axis] = layout.text_low[axis].max(center[axis] + radius + gap);
            } else {
                layout.text_high[axis] = layout.text_high[axis].min(center[axis] - radius - gap);
            }
        }
        Ok(layout)
    }

    fn mounted_backing(
        &self,
        paths: clipper2_rust::PathsD,
        directions: &[[f64; 2]],
        quality: Quality,
    ) -> Result<(Vec<String>, usize), PluginError> {
        let radius = self.screw_hole_diameter / 2.0;
        let (paths, tabs) = contour::mounting_tabs(paths, directions, radius, quality)
            .map_err(|error| invalid("screw holes", error))?;
        self.extrude_backing(paths, &tabs, quality)
    }

    fn extrude_backing(
        &self,
        paths: clipper2_rust::PathsD,
        tabs: &[contour::MountingTab],
        quality: Quality,
    ) -> Result<(Vec<String>, usize), PluginError> {
        let mut splines = 0;
        let radius = self.screw_hole_diameter / 2.0;
        let mut bodies = Vec::new();
        let limit: usize = if quality == Quality::Smooth { 192 } else { 128 };
        let mut budget = limit.saturating_sub(paths.len() * 4);
        for path in paths {
            let spans = contour::plan(&path, quality, budget);
            budget = budget.saturating_sub(spans.len() - 1);
            let plate = start_sketch(0.0)?;
            for span in spans {
                if span.spline {
                    run("sketch.spline.fit_tolerance", json!({
                        "points":span.points, "periodic":span.closed, "tolerance":0.012
                    }))?;
                    splines += 1;
                } else {
                    run("sketch.line", json!({"points":span.points, "closed":span.closed,
                        "infer":false,"connect":false}))?;
                }
            }
            let mut profile = None;
            for tab in tabs.iter().filter(|tab| contour::contains(&path, tab.center)) {
                run("sketch.circle.center", json!({"center":[tab.center.x,tab.center.y],"radius":radius,"connect":false}))?;
                profile = Some([tab.anchor.x, tab.anchor.y]);
            }
            bodies.extend(extrude_profile(&plate, self.plate_name(), self.thickness, profile)?);
        }
        Ok((bodies, splines))
    }

    // A failed preview inserts a banner above the host's scroll area. Show
    // fit feedback in the disposable CAD scene instead. Never commit a notice.
    fn fit_warning(&self, error: PluginError, preview: bool, plate: &[String],
                   area: [f64; 2], center: [f64; 2]) -> Result<Value, PluginError> {
        let PluginError::InvalidInput(problem) = &error else { return Err(error) };
        if !preview { return Err(error); }
        let notice = match problem.field.as_str() {
            "line_1_size" => "Line 1 too big",
            "line_2_size" => "Line 2 too big",
            "line_3_size" => "Line 3 too big",
            "sizing" => "Text too tall",
            "d_spacing" => "Gap too big",
            _ => return Err(error),
        };
        run("sketch.finish", json!({}))?;
        let sketch = start_sketch(self.thickness)?;
        let text = run("sketch.text", json!({"text":notice, "height":10.0, "at":[0,0]}))?;
        let link = text["link"].as_str().ok_or_else(|| invalid("preview", "Missing warning text"))?;
        let (lo, hi) = text_bounds(&sketch, link)?;
        let scale = (area[0] * 0.9 / (hi[0] - lo[0])).min(area[1] * 0.55 / (hi[1] - lo[1]));
        let at = [center[0] - (lo[0]+hi[0])*scale/2.0, center[1] - (lo[1]+hi[1])*scale/2.0];
        run("sketch.edit_text", json!({"link":link,"height":10.0*scale,"at":at}))?;
        let warning = extrude_text(&sketch, 0.3, true)?;
        if !plate.is_empty() {
            run("appearance.assign", json!({"bodies":plate,"color":"#FFF0D0"}))?;
        }
        run("appearance.assign", json!({"bodies":warning,"color":"#B42717"}))?;
        run("view.fit", json!({}))?;
        Ok(json!({"preview":true, "geometry":"fit_warning", "warning":problem.reason,
                  "field":problem.field, "notice":notice}))
    }

    // The unnamed embedded face is regular only. Resolve bold before measuring
    // so the layout, clearance checks and extrusion all use the same outlines.
    fn line_text(&self, family: &str, mut args: Value) -> Result<Value, PluginError> {
        let builtin = family.is_empty() || family.eq_ignore_ascii_case("Liberation Sans");
        args["bold"] = json!(self.bold);
        if !builtin {
            args["font"] = json!(family);
        } else if self.bold {
            // A failed sketch command aborts the transaction, so do not probe
            // unavailable faces by issuing speculative geometry commands.
            args["font"] = json!("Arial");
        }
        run("sketch.text", args)
    }

    fn fitted_text(
        &self,
        sketch: &Value,
        wording: &str,
        font: &str,
        available: [f64; 2],
        text_center: [f64; 2],
    ) -> Result<Vec<String>, PluginError> {
        let align = match self.d_alignment.as_str() {
            "Left" => 0.0, "Centre" => 0.5, "Right" => 1.0,
            _ => return Err(invalid("d_alignment", "Choose Left, Centre or Right.")),
        };
        let mut lines = Vec::new();
        let mut width: f64 = 0.0;
        let mut height = 0.0;
        for (index, (line, family)) in [(wording, font), (self.d_line_2.trim(), self.e_font_2.trim()),
                               (self.d_line_3.trim(), self.e_font_3.trim())].into_iter().enumerate() {
            if line.is_empty() { continue; }
            let initial = if self.auto_fit { available[1] } else { self.line_size(index) };
            let family = if family.is_empty() { font } else { family };
            if family.contains(['/', '\\', ':']) {
                return Err(invalid("wording", "Choose an installed font family."));
            }
            let text = self.line_text(family, json!({"text":line, "at":[0,0], "height":initial}))?;
            let link = text["link"].as_str().ok_or_else(|| invalid("wording", "Missing text link"))?;
            let (lo, hi) = text_bounds(sketch, link)?;
            width = width.max(hi[0] - lo[0]);
            height += hi[1] - lo[1];
            if !self.auto_fit && width > available[0] + 1e-6 {
                return Err(Self::size_error(index, "Too wide. Reduce the size, shorten the text or enable Auto fit."));
            }
            lines.push((link.to_owned(), lo, hi, initial));
        }
        let gaps = self.d_spacing * (lines.len() - 1) as f64;
        if gaps >= available[1] {
            return Err(invalid("d_spacing", "Reduce the line gap or increase the sign height."));
        }
        let mut scale = 1.0;
        if self.auto_fit {
            scale = (available[0] / width).min((available[1] - gaps) / height);
            if self.font_height > 0.0 { scale = scale.min(self.font_height / available[1]); }
        } else if height + gaps > available[1] + 1e-6 {
            return Err(invalid("sizing", format!(
                "Lettering needs {:.2} mm of height, {:.2} mm available. Reduce the sizes or gap, or enable Auto fit.",
                height + gaps, available[1])));
        }
        let mut top = text_center[1] + (height * scale + gaps) / 2.0;
        let mut links = Vec::new();
        for (link, lo, hi, initial) in lines {
            let slack = available[0] - (hi[0] - lo[0]) * scale;
            let left = text_center[0] - available[0] / 2.0 + align * slack;
            run("sketch.edit_text", json!({
                "link":link, "height":initial * scale,
                "at":[left - lo[0] * scale, top - hi[1] * scale]
            }))?;
            top -= (hi[1] - lo[1]) * scale + self.d_spacing;
            links.push(link);
        }
        Ok(links)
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
        let sketch = self.letter_sketch()?;
        let links = match self.fitted_text(&sketch, wording, font, available, [0.0; 2]) {
            Ok(links) => links,
            Err(error) => return self.fit_warning(error, preview, &[], available, [0.0; 2]),
        };
        let geometry = run("sketch.inspect", json!({"sketch": sketch}))?;
        let mut quality = self.h_contour_quality;
        let outline = |quality| contour::backing(
            &geometry,
            &links,
            self.outline_width,
            self.join_backing,
            self.bridge_width,
            quality,
        );
        let paths = outline(quality).or_else(|error| {
            if quality != Quality::Automatic { return Err(error); }
            // Dense offsets can exceed the sketch vertex limit or fail to
            // join. Retry locally before issuing any sketch commands.
            quality = Quality::Standard;
            outline(quality)
        }).map_err(|e| invalid("h_backing", e))?;
        let directions = self.hole_directions()?;
        run("sketch.finish", json!({}))?;
        let mut paths = paths;
        if self.lettering_style == Style::Stamp {
            for path in &mut paths {
                for point in path.iter_mut() { point.x = -point.x; }
                path.reverse();
            }
        }
        let paths = if quality == Quality::Standard && preview && directions.is_empty() {
            // Simplify the viewport outline while keeping the linked text exact.
            let tolerance = (self.outline_width * 0.12).min(0.20);
            paths.into_iter().map(|path| {
                let simplified = clipper2_rust::simplify_path(&path, tolerance, true);
                if simplified.len() >= 3 && clipper2_rust::area(&simplified) > 1e-6 {
                    simplified
                } else {
                    path
                }
            }).collect()
        } else {
            paths
        };
        let vertex_count: usize = paths.iter().map(Vec::len).sum();
        let (plate_bodies, splines) = if directions.is_empty() {
            self.extrude_backing(paths, &[], quality)?
        } else {
            self.mounted_backing(paths, &directions, quality)?
        };
        let accent_bodies = self.form_letters(&sketch, &plate_bodies)?;
        let backing_pieces = plate_bodies.len();
        if preview {
            return preview_result(wording, "Contour", &plate_bodies, &accent_bodies,
                plate_color, accent_color, json!({
                    "backing_pieces": backing_pieces, "outline_vertices": vertex_count,
                    "contour_quality":quality, "spline_count":splines,
                    "screw_holes": directions.len()
                }));
        }
        run("appearance.assign", json!({"bodies":plate_bodies,"color":plate_color}))?;
        lettering::colour(&accent_bodies, accent_color)?;
        Ok(json!({
            "wording":wording, "backing":"Contour", "backing_pieces":backing_pieces,
            "contour_quality":quality, "spline_count":splines, "outline_vertices":vertex_count,
            "outline_width":self.outline_width, "border_rings":0, "border_pieces":0,
            "screw_holes":directions.len()
        }))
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
    if plate.is_empty() {
        return Err(invalid("preview", "No preview bodies were created"));
    }
    run("appearance.assign", json!({"bodies":plate,"color":plate_color}))?;
    lettering::colour(accent, accent_color)?;
    run("view.fit", json!({}))?;
    result["wording"] = json!(wording);
    result["backing"] = json!(backing);
    result["preview"] = json!(true);
    result["geometry"] = json!("solid");
    result["preview_bodies"] = json!(plate.len() + accent.len());
    Ok(result)
}

fn extrude_text(sketch: &Value, distance: f64, edit_preview: bool) -> Result<Vec<String>, PluginError> {
    // Group disconnected profiles directly, without a disjoint Boolean join.
    let bodies = extrude(sketch, json!({
        "distance": distance, "body_name": if edit_preview { "Sign preview text" } else { "Text" }, "touching": "one_body"
    }))?;
    if bodies.len() != 1 {
        return Err(invalid("wording", "Expected one raised lettering body"));
    }
    Ok(bodies)
}

fn extrude_profile(
    sketch: &Value,
    name: &str,
    distance: f64,
    point: Option<[f64; 2]>,
) -> Result<Vec<String>, PluginError> {
    let mut args = json!({"distance": distance, "body_name": name});
    if let Some(point) = point {
        args["profiles"] = json!([{"point": point}]);
    }
    extrude(sketch, args)
}

fn extrude(sketch: &Value, mut args: Value) -> Result<Vec<String>, PluginError> {
    run("sketch.finish", json!({}))?;
    args["sketch"] = sketch.clone();
    args["operation"] = json!("new");
    let result = run("solid.extrude", args)?;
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

use super::{
    extrude_profile, extrude_text, invalid, preview_result,
    round_layout::{plan, Plan},
    run, start_sketch, text_bounds, PluginError, Sign,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, PartialEq)]
pub enum Layout {
    Curved,
    Straight,
}

impl Sign {
    pub(super) fn create_round(
        &self,
        wording: &str,
        font: &str,
        plate_color: &str,
        accent_color: &str,
        preview: bool,
    ) -> Result<Value, PluginError> {
        let dirs = self.hole_directions()?;
        let plan = plan(self.round_diameter, self.screw_hole_diameter, &dirs)
            .ok_or_else(|| invalid("round_diameter",
                "Use a diameter of 20–1000 mm. Choose distinct mounting positions, smaller holes or a larger disc to leave room for lettering."))?;
        let plate = start_sketch(0.0)?;
        run(
            "sketch.circle.center",
            json!({"center":[0,0],"radius":self.round_diameter/2.0,"connect":false}),
        )?;
        for p in &plan.holes {
            run(
                "sketch.circle.center",
                json!({"center":p,"radius":self.screw_hole_diameter/2.0,"connect":false}),
            )?;
        }
        let base = extrude_profile(&plate, self.plate_name(), self.thickness, Some([0.0, 0.0]))?;
        let sketch = start_sketch(self.thickness)?;
        let mut result = json!({"sign_type":"Sign","wording":wording,"backing":"Round","diameter_mm":self.round_diameter,
            "screw_holes":plan.holes.len(),"hole_centers_mm":plan.holes,"text_radius_mm":plan.safe,"border_pieces":0,"border_rings":0});
        if self.round_layout == Layout::Straight {
            let count = wording.lines().count() as f64;
            let half_y = plan.safe * (0.30 + 0.13 * (count - 1.0));
            let half_x = (plan.safe.powi(2) - half_y.powi(2)).sqrt();
            if let Err(error) = self.fitted_text(
                &sketch,
                self.wording.trim(),
                font,
                [2.0 * half_x, 2.0 * half_y],
                [0.0; 2],
            ) {
                return self.fit_warning(error, preview, &base, [half_x*2.0, half_y*2.0], [0.0; 2]);
            }
        } else {
            result["guide_radius_mm"] = json!(plan.guide);
            let mut heights = Vec::new();
            let mut centre_room = plan.safe;
            for (index, (line, family)) in [
                (self.wording.trim(), font),
                (self.d_line_2.trim(), self.e_font_2.trim()),
                (self.d_line_3.trim(), self.e_font_3.trim()),
            ]
            .into_iter()
            .enumerate()
            {
                if line.is_empty() {
                    continue;
                }
                let family = if family.is_empty() { font } else { family };
                match self.round_line(&sketch, &plan, index, line, family, &mut centre_room) {
                    Ok(height) => heights.push(height),
                    Err(error) => return self.fit_warning(error, preview, &base,
                        [plan.safe * 1.5, plan.safe], [0.0; 2]),
                }
            }
            result["line_heights_mm"] = json!(heights);
        }
        let text = extrude_text(&sketch, self.relief, self.edit_preview)?;
        if preview {
            return preview_result(
                wording,
                "Round",
                &base,
                &text,
                plate_color,
                accent_color,
                result,
            );
        }
        run(
            "appearance.assign",
            json!({"bodies":base,"color":plate_color}),
        )?;
        run(
            "appearance.assign",
            json!({"bodies":text,"color":accent_color}),
        )?;
        Ok(result)
    }

    fn round_line(
        &self,
        sketch: &Value,
        plan: &Plan,
        index: usize,
        line: &str,
        font: &str,
        centre_room: &mut f64,
    ) -> Result<f64, PluginError> {
        if font.contains(['/', '\\']) {
            return Err(invalid("wording", "Choose an installed font family."));
        }
        let tracking = if index == 2 { 0.0 } else { 0.16 };
        let initial = if self.auto_fit { 10.0 } else { self.line_size(index) };
        let text = self.line_text(font, json!({"text":line,"height":initial,"at":[0,0],"letter_spacing":initial*tracking}))?;
        let link = text["link"]
            .as_str()
            .ok_or_else(|| invalid("wording", "Missing text link"))?;
        let (lo, hi) = text_bounds(sketch, link)?;
        if index == 2 {
            if !self.auto_fit {
                let half_width = (hi[0] - lo[0]) / 2.0;
                let half_height = (hi[1] - lo[1]) / 2.0;
                if half_height > *centre_room || half_width.hypot(half_height) > plan.safe {
                    return Err(Self::size_error(index, "Centre text needs more space. Reduce the sizes, enlarge the disc or enable Auto fit."));
                }
                let at = [-(lo[0] + hi[0]) / 2.0, -(lo[1] + hi[1]) / 2.0];
                run("sketch.edit_text", json!({"link":link,"height":initial,"at":at}))?;
                return Ok(initial);
            }
            let mut scale =
                (plan.safe * 1.35 / (hi[0] - lo[0])).min(plan.safe * 0.32 / (hi[1] - lo[1]));
            if self.font_height > 0.0 {
                scale = scale.min(self.font_height / 10.0);
            }
            let at = [
                -(lo[0] + hi[0]) * scale / 2.0,
                -(lo[1] + hi[1]) * scale / 2.0,
            ];
            run(
                "sketch.edit_text",
                json!({"link":link,"height":scale*10.0,"at":at}),
            )?;
            return Ok(scale * 10.0);
        }
        let side = if index == 0 { 1.0 } else { -1.0 };
        let r = plan.guide;
        let guide = run(
            "sketch.arc.three_point",
            json!({"start":[-r,0],"through":[0,side*r],"end":[r,0],"construction":true,"connect":false}),
        )?;
        let path = guide["curves"][0]
            .as_str()
            .ok_or_else(|| invalid("wording", "Missing arc guide"))?;
        let centre = !self.d_line_3.trim().is_empty();
        let gap = if self.auto_fit && centre { 0.16 * plan.safe + 1.0 } else { 0.5 };
        let mut height = if self.auto_fit {
            plan.height((hi[0] - lo[0]) / 10.0, centre, self.font_height)
        } else {
            if hi[0] - lo[0] > std::f64::consts::PI * r {
                return Err(Self::size_error(index, "Too long for the arc. Shorten the text, reduce the size or enable Auto fit."));
            }
            initial
        };
        // Keep the native linked text. Check the actual font's transformed
        // controls, including overshoots, accents and descenders, after fitting.
        for _ in 0..10 {
            run(
                "sketch.edit_text",
                json!({"link":link,"height":height,"path":path,"align":"center","vertical_align":"middle",
                "letter_spacing":height*tracking}),
            )?;
            let geometry = run("sketch.inspect", json!({"sketch":sketch}))?;
            let mut seen = false;
            let mut inner = plan.safe;
            let fits = geometry["points"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| p["link"] == link)
                .all(|p| {
                    seen = true;
                    let x = p["at"][0].as_f64().unwrap_or(f64::NAN);
                    let y = p["at"][1].as_f64().unwrap_or(f64::NAN);
                    inner = inner.min(side * y);
                    x.hypot(y) <= plan.safe && side * y >= gap
                });
            if seen && fits {
                // Reserve 1 mm between the actual arc outlines and the centred line.
                *centre_room = centre_room.min(inner - 1.0);
                return Ok(height);
            }
            if !self.auto_fit {
                return Err(Self::size_error(index, "Text exceeds the arc or rim clearance. Reduce the size, enlarge the disc or enable Auto fit."));
            }
            height *= 0.9;
        }
        Err(invalid(
            "wording",
            "Curved lettering does not fit. Shorten the line or increase the diameter.",
        ))
    }
}

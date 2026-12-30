//! Dimensions in millimetres. Keep all lettering inside the inner edge
//! of the mounting annulus regardless of which compass points are used.
pub struct Plan {
    pub holes: Vec<[f64; 2]>,
    pub safe: f64,
    pub guide: f64,
}

pub fn plan(diameter: f64, bore: f64, dirs: &[[f64; 2]]) -> Option<Plan> {
    if !(20.0..=1000.0).contains(&diameter) || dirs.len() > 4 {
        return None;
    }
    let edge = diameter / 2.0 - 2.0;
    let mut holes: Vec<[f64; 2]> = Vec::new();
    let mut safe = edge;
    if !dirs.is_empty() {
        if !(1.0..=50.0).contains(&bore) {
            return None;
        }
        safe -= bore + 1.5;
        if safe < 6.0 {
            return None;
        }
        for &[x, y] in dirs {
            let norm = x.hypot(y);
            if !norm.is_finite() || norm == 0.0 {
                return None;
            }
            let pitch = (edge - bore / 2.0) / norm;
            let (u, v) = (x * pitch, y * pitch);
            if holes.iter().any(|[a, b]| (a - u).hypot(b - v) < bore + 1.5) {
                return None;
            }
            holes.push([u, v]);
        }
    }
    Some(Plan {
        holes,
        safe,
        guide: 0.76 * safe,
    })
}

impl Plan {
    // Limit arc length by measured advances, leaving room at both ends.
    pub fn height(&self, aspect: f64, centre: bool, cap: f64) -> f64 {
        let sweep = if centre { 2.0 } else { 2.55 };
        let h = (self.guide * sweep / aspect).min(self.safe * 0.33);
        if cap > 0.0 {
            h.min(cap)
        } else {
            h
        }
    }
}

//! Millimetres in the plate's XY plane. Keep this module host-independent for the Blood comparison.

fn plate(width: f64, height: f64) -> bool {
    (5.0..=1000.0).contains(&width) && (5.0..=1000.0).contains(&height)
}

/// Hole centre, then lower and upper text corners. Keep 2 mm of material
/// around the hole and at least 1.5 mm between the hole and lettering.
pub fn keyring(width: f64, height: f64, diameter: f64, right: bool) -> Option<[f64; 6]> {
    if !plate(width, height)
        || !(3.0..=8.0).contains(&diameter)
        || height < diameter + 4.0
        || width < diameter + 10.5
    {
        return None;
    }
    let x = width / 2.0 - 2.0;
    let y = height / 2.0 - 2.0;
    let hole = x - diameter / 2.0;
    let edge = x - diameter - 1.5;
    Some(if right {
        [hole, 0.0, -x, -y, edge, y]
    } else {
        [-hole, 0.0, -edge, -y, x, y]
    })
}

/// Stem edges, shoulder level, start and end of taper, label margin.
/// The 3 mm shoulders leave at least 1 mm of flat plate on each side.
pub fn marker(width: f64, height: f64, stake_width: f64, length: f64) -> Option<[f64; 6]> {
    if !plate(width, height)
        || !(6.0..=24.0).contains(&stake_width)
        || !(30.0..=200.0).contains(&length)
        || width < stake_width + 8.0
    {
        return None;
    }
    let bottom = -height / 2.0;
    let end = bottom - length;
    let taper = (length / 3.0).min(1.5 * stake_width);
    Some([
        -stake_width / 2.0,
        stake_width / 2.0,
        bottom,
        end + taper,
        end,
        width.min(height) * 0.1,
    ])
}

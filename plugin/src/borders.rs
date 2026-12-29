use super::{run, Border, PluginError};
use serde_json::json;

impl Border {
    pub(super) fn uses_segments(&self) -> bool {
        matches!(
            self,
            Self::Chamfered
                | Self::GalleryCorners
                | Self::SplitFrame
                | Self::TwinRails
                | Self::SideBrackets
                | Self::DashFrame
                | Self::OffsetCorners
                | Self::RivetFrame
                | Self::ArtDeco
        )
    }

    pub(super) fn draw_segments(&self, width: f64, height: f64) -> Result<(usize, usize), PluginError> {
        let short = width.min(height);
        let x = width / 2.0 - 0.06 * short;
        let y = height / 2.0 - 0.06 * short;
        let stroke = 0.045 * short;
        let mut pieces = 0;
        match self {
            Self::Chamfered => {
                for inset in [0.0, stroke] {
                    chamfer(x - inset, y - inset, 0.20 * short - inset * 0.586)?;
                }
                return Ok((1, 1));
            }
            Self::ArtDeco => {
                for fraction in [0.0, 0.052, 0.085, 0.12] {
                    let inset = fraction * short;
                    chamfer(x - inset, y - inset, 0.28 * short - inset * 0.586)?;
                }
                return Ok((2, 2));
            }
            Self::GalleryCorners | Self::OffsetCorners => {
                let offset = 0.075 * short;
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        let length = if matches!(self, Self::GalleryCorners) {
                            0.24
                        } else {
                            0.30
                        };
                        pieces += 1;
                        corner(x, y, length * short, stroke, sx, sy)?;
                        if matches!(self, Self::OffsetCorners) {
                            pieces += 1;
                            corner(x - offset, y - offset, 0.13 * short, 0.028 * short, sx, sy)?;
                        }
                    }
                }
            }
            Self::SplitFrame => {
                let gap = 0.14 * short;
                for sx in [-1.0, 1.0] {
                    pieces += 1;
                    polygon(&[
                        [sx * gap, y],
                        [sx * x, y],
                        [sx * x, -y],
                        [sx * gap, -y],
                        [sx * gap, -y + stroke],
                        [sx * (x - stroke), -y + stroke],
                        [sx * (x - stroke), y - stroke],
                        [sx * gap, y - stroke],
                    ])?;
                }
            }
            Self::TwinRails => {
                for sy in [-1.0, 1.0] {
                    let tip = 0.09 * short;
                    pieces += 1;
                    polygon(&[
                        [-x, sy * y],
                        [x, sy * y],
                        [x - tip, sy * (y - stroke)],
                        [-x + tip, sy * (y - stroke)],
                    ])?;
                }
            }
            Self::SideBrackets => {
                let arm = 0.16 * short;
                for sx in [-1.0, 1.0] {
                    pieces += 1;
                    polygon(&[
                        [sx * (x - arm), y],
                        [sx * x, y],
                        [sx * x, -y],
                        [sx * (x - arm), -y],
                        [sx * (x - arm), -y + stroke],
                        [sx * (x - stroke), -y + stroke],
                        [sx * (x - stroke), y - stroke],
                        [sx * (x - arm), y - stroke],
                    ])?;
                }
            }
            Self::DashFrame => {
                let end = 0.11 * short;
                let gap = 0.07 * short;
                for (horizontal, span, edge) in [(true, x - end, y), (false, y - end, x)] {
                    let count = (2.0 * span / (0.25 * short)).round().clamp(3.0, 12.0) as usize;
                    let dash = (2.0 * span - (count - 1) as f64 * gap) / count as f64;
                    for index in 0..count {
                        let start = -span + index as f64 * (dash + gap);
                        for side in [-1.0, 1.0] {
                            let points = [
                                [start, side * edge],
                                [start + dash, side * edge],
                                [start + dash, side * (edge - stroke)],
                                [start, side * (edge - stroke)],
                            ];
                            pieces += 1;
                            polygon(
                                &points.map(|[u, v]| if horizontal { [u, v] } else { [v, u] }),
                            )?;
                        }
                    }
                }
            }
            Self::RivetFrame => {
                let radius = 0.036 * short;
                let rail = x - 0.20 * short;
                for sy in [-1.0, 1.0] {
                    let level = sy * (y - 0.04 * short);
                    pieces += 1;
                    polygon(&[
                        [-rail, level - stroke / 2.0],
                        [rail, level - stroke / 2.0],
                        [rail, level + stroke / 2.0],
                        [-rail, level + stroke / 2.0],
                    ])?;
                    for sx in [-1.0, 1.0] {
                        pieces += 1;
                        run(
                            "sketch.circle.center",
                            json!({
                                "center": [sx * (x - radius), level], "radius": radius, "connect": false
                            }),
                        )?;
                    }
                }
            }
            _ => unreachable!("only segment-based borders reach this method"),
        }
        Ok((0, pieces))
    }
}

fn chamfer(x: f64, y: f64, cut: f64) -> Result<(), PluginError> {
    polygon(&[
        [-x + cut, -y],
        [x - cut, -y],
        [x, -y + cut],
        [x, y - cut],
        [x - cut, y],
        [-x + cut, y],
        [-x, y - cut],
        [-x, -y + cut],
    ])
}

fn corner(x: f64, y: f64, length: f64, stroke: f64, sx: f64, sy: f64) -> Result<(), PluginError> {
    let points = [
        [x - length, y],
        [x, y],
        [x, y - length],
        [x - stroke, y - length],
        [x - stroke, y - stroke],
        [x - length, y - stroke],
    ];
    polygon(&points.map(|[u, v]| [sx * u, sy * v]))
}

fn polygon(points: &[[f64; 2]]) -> Result<(), PluginError> {
    run(
        "sketch.line",
        json!({
            "points": points, "closed": true, "infer": false, "connect": false
        }),
    )?;
    Ok(())
}

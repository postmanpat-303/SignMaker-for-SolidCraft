// Planar backing derived from SolidCraft's own linked font outlines.
// Clipper2-Rust operates only on the backing; the original CAD text is unchanged.
use clipper2_rust::{
    area, inflate_paths_d, intersect_d, simplify_path, union_subjects_d, EndType, FillRule,
    JoinType, PathD, PathsD, PointD,
};
use serde_json::Value;

const PRECISION: i32 = 4;
#[derive(Clone, Copy, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum Quality { Automatic, Standard, Fine, Smooth }

impl Quality {
    fn tolerance(self) -> f64 {
        if self == Self::Standard { 0.035 } else { 0.006 }
    }
}

#[derive(Clone)]
struct Edge {
    start: String,
    end: String,
    points: PathD,
}

fn point(v: &Value) -> Result<PointD, String> {
    let x = v[0].as_f64().ok_or("Missing outline coordinate")?;
    let y = v[1].as_f64().ok_or("Missing outline coordinate")?;
    if !x.is_finite() || !y.is_finite() {
        return Err("Invalid outline coordinate".into());
    }
    Ok(PointD::new(x, y))
}

fn dist2(a: PointD, b: PointD) -> f64 {
    (a.x - b.x).powi(2) + (a.y - b.y).powi(2)
}

fn conic(a: PointD, b: PointD, c: PointD, w: f64, t: f64) -> PointD {
    let u = 1.0 - t;
    let (a0, b0, c0) = (u * u, 2.0 * w * u * t, t * t);
    let d = a0 + b0 + c0;
    PointD::new(
        (a0 * a.x + b0 * b.x + c0 * c.x) / d,
        (a0 * a.y + b0 * b.y + c0 * c.y) / d,
    )
}

fn sample(a: PointD, b: PointD, c: PointD, w: f64, lo: f64, hi: f64, depth: u8, tolerance: f64, out: &mut PathD) {
    let mid = (lo + hi) * 0.5;
    let p = conic(a, b, c, w, lo);
    let q = conic(a, b, c, w, hi);
    let m = conic(a, b, c, w, mid);
    let chord = PointD::new((p.x + q.x) * 0.5, (p.y + q.y) * 0.5);
    if depth < 12 && dist2(m, chord) > tolerance * tolerance {
        sample(a, b, c, w, lo, mid, depth + 1, tolerance, out);
        sample(a, b, c, w, mid, hi, depth + 1, tolerance, out);
    } else {
        out.push(q);
    }
}

fn outlines(sketch: &Value, link: &str, tolerance: f64) -> Result<PathsD, String> {
    let mut edges = Vec::new();
    for curve in sketch["curves"].as_array().ok_or("No sketch curves")? {
        if curve["link"].as_str() != Some(link) {
            continue;
        }
        let a = point(&curve["start_at"])?;
        let c = point(&curve["end_at"])?;
        let mut points = vec![a];
        match curve["type"].as_str() {
            Some("line") => points.push(c),
            Some("conic") => {
                let b = point(&curve["apex_at"])?;
                let rho = curve["rho"].as_f64().ok_or("Conic has no rho")?;
                if !(0.0..1.0).contains(&rho) || rho == 0.0 {
                    return Err("Unsupported conic weight".into());
                }
                sample(a, b, c, rho / (1.0 - rho), 0.0, 1.0, 0, tolerance, &mut points);
            }
            _ => return Err("This font contains an unsupported curve type".into()),
        }
        edges.push(Edge {
            start: curve["start"].as_str().ok_or("Missing start ID")?.into(),
            end: curve["end"].as_str().ok_or("Missing end ID")?.into(),
            points,
        });
    }
    let mut paths = Vec::new();
    while let Some(first) = edges.pop() {
        let start = first.start;
        let mut end = first.end;
        let mut path = first.points;
        while end != start && dist2(path[0], *path.last().unwrap()) > 1e-12 {
            let last = *path.last().unwrap();
            let index = edges
                .iter()
                .position(|e| e.start == end || e.end == end)
                .or_else(|| {
                    edges.iter().position(|e| {
                        dist2(e.points[0], last) < 1e-12
                            || dist2(*e.points.last().unwrap(), last) < 1e-12
                    })
                })
                .ok_or("Font outline is not closed")?;
            let mut next = edges.swap_remove(index);
            if next.start != end
                && (next.end == end || dist2(*next.points.last().unwrap(), last) < 1e-12)
            {
                next.points.reverse();
                end = next.start;
            } else {
                end = next.end;
            }
            path.extend(next.points.into_iter().skip(1));
        }
        if dist2(path[0], *path.last().unwrap()) < 1e-12 {
            path.pop();
        }
        path.dedup_by(|a, b| dist2(*a, *b) < 1e-12);
        if path.len() < 3 || area(&path).abs() < 1e-6 {
            continue;
        }
        // Every glyph loop contributes solid backing, including counters.
        if area(&path) < 0.0 {
            path.reverse();
        }
        paths.push(path);
    }
    if paths.is_empty() {
        return Err("No closed font outlines found".into());
    }
    Ok(paths)
}

fn outside(paths: PathsD) -> PathsD {
    paths.into_iter().filter(|p| area(p) > 1e-6).collect()
}

fn closest(a: &PathD, b: &PathD) -> (f64, PointD, PointD) {
    let mut best = (f64::INFINITY, a[0], b[0]);
    for &p in a {
        for &q in b {
            let d = dist2(p, q);
            if d < best.0 {
                best = (d, p, q);
            }
        }
    }
    best
}

// A horizontal gap should be joined through the middle of the two shapes,
// rather than at whichever two outline vertices happen to be closest.
fn bounds(path: &PathD) -> [f64; 4] {
    path.iter().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |b, p| [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)],
    )
}

fn scan_x(path: &PathD, y: f64, rightmost: bool) -> Option<f64> {
    path.iter()
        .zip(path.iter().cycle().skip(1))
        .filter_map(|(a, b)| {
            if (a.y > y) == (b.y > y) {
                return None;
            }
            Some(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y))
        })
        .reduce(|a, b| if rightmost { a.max(b) } else { a.min(b) })
}

fn bridge_strip(
    a: &PathD,
    b: &PathD,
    closest_a: PointD,
    closest_b: PointD,
    width: f64,
    margin: f64,
    tolerance: f64,
) -> PathsD {
    let (a_box, b_box) = (bounds(a), bounds(b));
    let (left, right, l, r) = if a_box[2] <= b_box[0] {
        (a, b, a_box, b_box)
    } else {
        (b, a, b_box, a_box)
    };
    let low = l[1].max(r[1]);
    let high = l[3].min(r[3]);
    let overlap = high - low;
    let min_height = (l[3] - l[1]).min(r[3] - r[1]);
    let fallback_width = if width > 0.0 {
        width
    } else {
        (margin * 1.25).clamp(0.8, 2.4)
    };
    let (p, q, effective_width) = if l[2] <= r[0] && overlap >= 0.4 * min_height && overlap > 0.8 {
        let y = (low + high) * 0.5;
        if let (Some(x1), Some(x2)) = (scan_x(left, y, true), scan_x(right, y, false)) {
            let w = if width > 0.0 {
                width
            } else {
                // Fill most of the word gap, leaving a gentle recess above
                // and below. Tiny glyphs need less material.
                (overlap * 0.72)
                    .min(1.5 * (l[2] - l[0]).min(r[2] - r[0]))
                    .max(0.8)
            };
            (PointD::new(x1, y), PointD::new(x2, y), w)
        } else {
            (closest_a, closest_b, fallback_width)
        }
    } else {
        // Dots, accents and vertically staggered shapes keep a short link.
        (closest_a, closest_b, fallback_width)
    };
    inflate_paths_d(
        &vec![vec![p, q]],
        effective_width * 0.5,
        JoinType::Round,
        EndType::Round,
        2.0,
        PRECISION,
        tolerance,
    )
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

pub fn backing(
    sketch: &Value,
    links: &[String],
    margin: f64,
    connect: bool,
    bridge: f64,
    quality: Quality,
) -> Result<PathsD, String> {
    let tolerance = quality.tolerance();
    let mut raw = PathsD::new();
    for link in links {
        raw.extend(outlines(sketch, link, tolerance)?);
    }
    let filled = outside(union_subjects_d(&raw, FillRule::NonZero, PRECISION));
    let mut paths = outside(inflate_paths_d(
        &filled,
        margin,
        JoinType::Round,
        EndType::Polygon,
        2.0,
        PRECISION,
        tolerance,
    ));
    if paths.is_empty() {
        return Err("No backing generated".into());
    }
    if connect && paths.len() > 1 {
        // Minimum spanning tree of the disconnected outlines. Round-ended
        // strips overlap both components, including dots and accents.
        let mut pairs = Vec::new();
        for i in 0..paths.len() {
            for j in i + 1..paths.len() {
                let (d, a, b) = closest(&paths[i], &paths[j]);
                pairs.push((d, i, j, a, b));
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut parent: Vec<_> = (0..paths.len()).collect();
        let mut strips = Vec::new();
        for (_, i, j, a, b) in pairs {
            let (x, y) = (root(&mut parent, i), root(&mut parent, j));
            if x == y {
                continue;
            }
            parent[x] = y;
            strips.extend(bridge_strip(&paths[i], &paths[j], a, b, bridge, margin, tolerance));
        }
        // Keep connectors within the original offset silhouette's overall
        // limits, including automatically sized links on small signs.
        let box_all = paths.iter().map(bounds).fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            },
        );
        let [x0, y0, x1, y1] = box_all;
        let envelope = vec![vec![
            PointD::new(x0, y0),
            PointD::new(x1, y0),
            PointD::new(x1, y1),
            PointD::new(x0, y1),
        ]];
        paths.extend(intersect_d(
            &strips,
            &envelope,
            FillRule::NonZero,
            PRECISION,
        ));
        paths = outside(union_subjects_d(&paths, FillRule::NonZero, PRECISION));
        if paths.len() != 1 {
            return Err("Could not join all backing pieces; increase outline width".into());
        }
    }
    // Reduce tiny straight segments before passing to the sketch solver.
    let mut result = Vec::new();
    for path in paths {
        let p = simplify_path(&path, if quality == Quality::Standard { 0.015 } else { 0.003 }, true);
        if p.len() >= 3 && area(&p) > 1e-6 {
            result.push(p);
        }
    }
    if result.is_empty() || result.iter().map(Vec::len).sum::<usize>() > 6000 {
        return Err("Backing is too complex; try shorter text or a simpler font".into());
    }
    Ok(result)
}

pub struct MountingTab {
    pub anchor: PointD,
    pub center: PointD,
}

pub fn contains(path: &PathD, point: PointD) -> bool {
    path.iter().zip(path.iter().cycle().skip(1)).filter(|(a, b)| {
        (a.y > point.y) != (b.y > point.y)
            && point.x < a.x + (b.x - a.x) * (point.y - a.y) / (b.y - a.y)
    }).count() % 2 == 1
}

fn tab_shoulders(backing: &PathD, anchor: PointD, axis: [f64; 2], offset: f64, rim: f64) -> Option<PathD> {
    let [nx, ny] = axis;
    let project = |p: &PointD| {
        let (x, y) = (p.x - anchor.x, p.y - anchor.y);
        [x * nx + y * ny, y * nx - x * ny]
    };
    let outline: Vec<_> = backing.iter().map(project).collect();
    let place = |along: f64, across: f64| {
        PointD::new(anchor.x + nx * along - ny * across, anchor.y + ny * along + nx * across)
    };
    let flare = (rim * 0.7).min(5.0);
    let shoulder = |side: f64| -> Option<PathD> {
        // Find the actual edge and tangent on this side of the tab. This lets
        // the same shape blend into a straight side, a corner or a glyph.
        let root = side * (rim + flare);
        let (along, slope) = outline.iter().zip(outline.iter().cycle().skip(1))
            .filter(|(a, b)| (a[1] > root) != (b[1] > root))
            .map(|(a, b)| {
                let slope = (b[0] - a[0]) / (b[1] - a[1]);
                (a[0] + (root - a[1]) * slope, slope)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))?;
        if along < -2.5 * rim {
            return None;
        }
        let across = root - side * flare * 0.65;
        let tangent = (along + (across - root) * slope).clamp(along - rim, offset * 0.5);
        let mut points = vec![place(along - 0.4, root)];
        let steps = ((offset - along) / 0.3).ceil().clamp(12.0, 60.0) as usize;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let s = 1.0 - t;
            points.push(place(
                s*s*s*along + 3.0*s*s*t*tangent + 3.0*s*t*t*offset*0.65 + t*t*t*offset,
                s*s*s*root + 3.0*s*s*t*across + (3.0*s*t*t + t*t*t)*side*rim,
            ));
        }
        Some(points)
    };
    let mut path = shoulder(1.0)?;
    path.extend(shoulder(-1.0)?.into_iter().rev());
    if area(&path) < 0.0 {
        path.reverse();
    }
    Some(path)
}

pub fn mounting_tabs(
    mut paths: PathsD,
    directions: &[[f64; 2]],
    hole_radius: f64,
    quality: Quality,
) -> Result<(PathsD, Vec<MountingTab>), String> {
    let rim = hole_radius + 1.6;
    let mut tabs: Vec<MountingTab> = Vec::new();
    let mut outlines = Vec::new();
    let mut blended_shoulders = Vec::new();
    for &[x, y] in directions {
        let length = x.hypot(y);
        let (x, y) = (x / length, y / length);
        let projection = |p: &PointD| p.x * x + p.y * y;
        let extreme = paths.iter().flatten().map(projection).max_by(f64::total_cmp)
            .ok_or("No backing available for mounting tabs")?;
        // Midpoints on a flat outer edge let a side tab sit in the middle of that edge.
        let (backing, anchor) = paths.iter().flat_map(|path| {
            path.iter().zip(path.iter().cycle().skip(1)).map(move |(a, b)| (path, a, b))
        }).filter_map(|(path, a, b)| {
                if (projection(a) - extreme).abs() > 0.0001 {
                    return None;
                }
                let anchor = if (projection(b) - extreme).abs() <= 0.0001 {
                    PointD::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
                } else {
                    *a
                };
                Some((path, anchor))
            })
            .min_by(|(_, a), (_, b)| (a.y * x - a.x * y).abs().total_cmp(&(b.y * x - b.x * y).abs()))
            .ok_or("Could not locate a backing edge for the tab")?;
        let offset = rim + 0.5;
        let center = PointD::new(anchor.x + x * offset, anchor.y + y * offset);
        if tabs.iter().any(|tab| dist2(tab.center, center) < (2.0 * rim).powi(2)) {
            return Err("Move the mounting tabs farther apart or use a smaller hole diameter".into());
        }
        outlines.extend(inflate_paths_d(
            &vec![vec![anchor, center]], rim, JoinType::Round, EndType::Round,
            2.0, PRECISION, quality.tolerance(),
        ));
        if let Some(shoulders) = tab_shoulders(backing, anchor, [x, y], offset, rim) {
            blended_shoulders.push(shoulders);
        }
        tabs.push(MountingTab { anchor, center });
    }
    let original_count = paths.len();
    paths.extend(outlines);
    let mounted = outside(union_subjects_d(&paths, FillRule::NonZero, PRECISION));
    let attached = |mounted: &PathsD| mounted.len() <= original_count && tabs.iter().all(|tab| {
        mounted.iter().any(|path| contains(path, tab.center) && contains(path, tab.anchor))
    });
    if !attached(&mounted) {
        return Err("Could not attach the mounting tabs to the backing".into());
    }
    if blended_shoulders.is_empty() {
        return Ok((mounted, tabs));
    }
    paths.extend(blended_shoulders);
    let blended = outside(union_subjects_d(&paths, FillRule::NonZero, PRECISION));
    // A shoulder can reach a separate letter when the backing is very tight.
    // Preserve the original islands in that case.
    let result = if blended.len() == mounted.len() && attached(&blended) { blended } else { mounted };
    Ok((result, tabs))
}


// SolidCraft discards a transaction after a failed command. Choose a safe
// representation before opening the sketch, including for tab shoulders.
pub struct Span {
    pub points: Vec<[f64; 2]>,
    pub spline: bool,
    pub closed: bool,
}

fn polygon(path: &PathD) -> Vec<Span> {
    vec![Span {
        points: path.iter().map(|p| [p.x, p.y]).collect(),
        spline: false,
        closed: true,
    }]
}

pub fn plan(path: &PathD, quality: Quality, budget: usize) -> Vec<Span> {
    let n = path.len();
    if !matches!(quality, Quality::Automatic | Quality::Smooth) || n < 5 {
        return polygon(path);
    }
    // Stop at abrupt turns so a spline cannot round a notch into a loop.
    let mut breaks = Vec::new();
    for i in 0..n {
        let a = path[(i+n-1)%n];
        let b = path[i];
        let c = path[(i+1)%n];
        let dot = (b.x-a.x)*(c.x-b.x) + (b.y-a.y)*(c.y-b.y);
        if dot < 0.85 * (dist2(a,b)*dist2(b,c)).sqrt() {
            breaks.push(i);
        }
    }
    let periodic = breaks.is_empty();
    if periodic { breaks.push(0); }
    if !periodic && breaks.len() == 1 {
        breaks.push((breaks[0]+n/2)%n);
        breaks.sort_unstable();
    }
    // Reserve room in the 256-call transaction for text, extrusions, holes
    // and appearances. The caller budgets across all disconnected islands.
    if breaks.len() > budget { return polygon(path); }
    let mut spans = Vec::new();
    for (i, &start) in breaks.iter().enumerate() {
        let end = breaks.get(i+1).copied().unwrap_or(breaks[0]+n);
        let mut points = Vec::new();
        for j in start..end {
            let a = path[j%n];
            let b = path[(j+1)%n];
            points.push([a.x,a.y]);
            // Constrain the spline between distant samples on straight strokes.
            let steps = (dist2(a,b).sqrt()/1.5).ceil().min(128.0) as usize;
            if end-start >= 4 {
                for k in 1..steps {
                    let t = k as f64 / steps as f64;
                    points.push([a.x+t*(b.x-a.x),a.y+t*(b.y-a.y)]);
                }
            }
        }
        let last = path[end%n];
        if !periodic { points.push([last.x,last.y]); }
        // The fit solver can keep at most 500 points. In Automatic mode
        // never rely on it being able to discard any particular sample.
        if points.len() > 500 && quality == Quality::Automatic { return polygon(path); }
        let spline = end-start >= 4 && points.len() <= 10000;
        spans.push(Span { points, spline, closed: periodic });
    }
    spans
}

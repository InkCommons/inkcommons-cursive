use super::{
    paths::{simplify, Drawing},
    FontParams, EM,
};
use i_overlay::{
    i_float::int::point::IntPoint,
    mesh::int::variable_stroke::{
        offset::IntVariableStrokeOffset, IntStrokeVertex, IntVariableStrokeStyle,
    },
};
use kurbo::{BezPath, Point};
use write_fonts::tables::glyf::{Glyph, SimpleGlyph};

// Subdivide the em before union, so integer rounding at adjacent samples
// doesn't turn the edges of a fine hairline into a staircase.
const GRID: f64 = 8.;
pub(super) fn outline(ink: &Drawing, p: &FontParams) -> Result<Glyph, &'static str> {
    let mut paths = Vec::new();
    for component in &ink.components {
        for stroke in component.bodies.iter().chain(&component.marks) {
            let mut vertices = Vec::new();
            for sample in simplify(stroke, 0.85, |s| {
                (s.xy, s.pressure * p.contrast * p.weight * EM * 0.8)
            }) {
                let w = p.weight * EM * (1. + p.contrast * (sample.pressure - 0.55) * 1.6);
                let pt = IntPoint::new(
                    (sample.xy.x * GRID).round() as i32,
                    (sample.xy.y * GRID).round() as i32,
                );
                vertices.push(IntStrokeVertex::new(pt, (w * GRID).round() as i32));
            }
            vertices.dedup_by_key(|v| v.point);
            paths.push(vertices);
        }
    }
    if paths.is_empty() {
        return Ok(Glyph::Empty);
    }
    let shapes = paths
        .variable_stroke(IntVariableStrokeStyle::new())
        .map_err(|_| "Stroke expansion failed")?;
    let mut path = BezPath::new();
    for contour in shapes.into_iter().flatten() {
        // i_overlay returns CCW exteriors and CW holes. TrueType expects the reverse.
        let mut points: Vec<_> = contour
            .into_iter()
            .rev()
            .map(|p| Point::new(p.x as f64 / GRID, p.y as f64 / GRID))
            .collect();
        points.push(points[0]);
        let mut pts = simplify(&points, 0.8, |pt| (pt, 0.));
        pts.pop();
        let n = pts.len();
        if n < 3 {
            continue;
        }
        // Join adjacent midpoints with quadratics. Preserve sharp corners
        // and long straight edges at intersections and stem ends.
        path.move_to(pts[n - 1].midpoint(pts[0]));
        for i in 0..n {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let end = b.midpoint(c);
            if b.distance(a.midpoint(c)) < 4. && (b - a).dot(c - b) > 0. {
                path.quad_to(b, end);
            } else {
                path.line_to(b);
                path.line_to(end);
            }
        }
        path.close_path();
    }
    SimpleGlyph::from_bezpath(&path)
        .map(Glyph::from)
        .map_err(|_| "Empty or invalid outline")
}

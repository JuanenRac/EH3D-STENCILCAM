// =============================================================================
// EH3D-STENCILCAM - src/polygon.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Openings that follow a polygon or a track at an angle (requirement `STNC-062`): a ring of corners that the laser follows as it is, made smaller like every other opening.
//!
//! A rectangle, a circle or an obround along an axis stays an [`crate::openings::Opening`]; only what that cannot hold comes here, and only when the rules ask for it
//! (`polygon_openings`). The ring is shrunk by `shrink_percent` about the centre of its box, moved inwards by `reduction_mm` and by half the kerf, and the corners are kept sharp
//! (the radius of the corners of the profile is not applied to a polygon).

use crate::openings::{Limits, Opening, Ratios};
use crate::output::Path;
use crate::profile::Profile;
use eh3d_geometry::offset::{offset, stroke, OffsetOptions};
use eh3d_geometry::polygon::{signed_area, Region};

pub type Pt = (f64, f64);
/// The corners of a closed outline, counterclockwise, without the first one repeated at the end.
pub type Ring = Vec<Pt>;

/// The most corners a ring may have: a longer one is a drawing of something else, not a pad.
pub const MAX_CORNERS: usize = 20_000;

fn counterclockwise(mut ring: Ring) -> Ring {
    if signed_area(&ring) < 0.0 {
        ring.reverse();
    }
    ring
}

/// The ring of a track at an angle: the shape a round pen draws from `a` to `b` with the width `w`, its ends round within `tolerance_mm`.
pub fn track_ring(a: Pt, b: Pt, w: f64, tolerance_mm: f64) -> Result<Ring, String> {
    if ![a.0, a.1, b.0, b.1, w, tolerance_mm]
        .iter()
        .all(|v| v.is_finite())
        || w <= 0.0
        || tolerance_mm <= 0.0
    {
        return Err("a track with no usable width or place".into());
    }
    let options = OffsetOptions {
        tolerance: tolerance_mm,
        ..OffsetOptions::default()
    };
    let region = stroke(&[a, b], w, false, &options).map_err(|e| {
        format!(
            "a track at ({:.3}, {:.3}) cannot be drawn as an outline: {e}",
            a.0, a.1
        )
    })?;
    single_ring(region, &format!("a track at ({:.3}, {:.3})", a.0, a.1))
}

fn single_ring(region: Region, what: &str) -> Result<Ring, String> {
    match region.rings.len() {
        1 => {
            let ring = counterclockwise(region.rings.into_iter().next().unwrap_or_default());
            check_ring(&ring, what)?;
            Ok(ring)
        }
        0 => Err(format!("{what} has no area")),
        _ => Err(format!("{what} has a hole, so it cannot become an opening")),
    }
}

/// The ring of a region of the layer: its corners, with the closing one dropped.
pub fn region_ring(pts: &[Pt]) -> Result<Ring, String> {
    if pts.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err("a region with a corner that is not a number".into());
    }
    let mut v = pts.to_vec();
    if v.len() > 1 && v[0] == v[v.len() - 1] {
        v.pop();
    }
    v.dedup();
    let ring = counterclockwise(v);
    check_ring(&ring, "a region")?;
    Ok(ring)
}

fn check_ring(ring: &[Pt], what: &str) -> Result<(), String> {
    if ring.len() < 3 {
        return Err(format!("{what} has fewer than three corners"));
    }
    if ring.len() > MAX_CORNERS {
        return Err(format!(
            "{what} has {} corners: more than the {MAX_CORNERS} an opening may have",
            ring.len()
        ));
    }
    if signed_area(ring).abs() <= 1e-9 {
        return Err(format!("{what} has no area"));
    }
    Ok(())
}

/// The box of a ring as `(min x, min y, max x, max y)`.
pub fn bounds(ring: &[Pt]) -> (f64, f64, f64, f64) {
    ring.iter().fold(
        (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ),
        |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)),
    )
}

/// The line the laser follows for a polygon: the ring made smaller by `shrink_percent` about the centre of its box, then moved inwards by `reduction_mm` and by half of the kerf.
/// It is closed (the first corner is repeated at the end). A polygon that is gone after the offset is an error: nothing is cut half way.
pub fn adjusted(ring: &[Pt], p: &Profile) -> Result<Path, String> {
    p.validate()?;
    let mut path = inset_ring(ring, p, p.reduction_mm + p.kerf_mm / 2.0)?;
    path.push(path[0]);
    Ok(path)
}

/// The polygon as the paste sees it, the counterpart of [`crate::openings::shrunk`]: the ring made smaller by `shrink_percent` about the centre of its box and moved inwards by
/// `reduction_mm`, without the kerf. It is not closed (the first corner is not repeated). The ratios of the paste and the drawing are made on this ring.
pub fn shown(ring: &[Pt], p: &Profile) -> Result<Ring, String> {
    p.validate()?;
    inset_ring(ring, p, p.reduction_mm)
}

fn inset_ring(ring: &[Pt], p: &Profile, inward: f64) -> Result<Ring, String> {
    let (x0, y0, x1, y1) = bounds(ring);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let f = 1.0 - p.shrink_percent / 100.0;
    let scaled: Ring = ring
        .iter()
        .map(|q| (cx + (q.0 - cx) * f, cy + (q.1 - cy) * f))
        .collect();
    let line = if inward > 0.0 {
        let options = OffsetOptions {
            tolerance: 0.001,
            ..OffsetOptions::default()
        };
        let region = offset(&Region::from_ring(scaled), -inward, &options)
            .map_err(|e| gone(cx, cy, &e.to_string()))?;
        single_ring(
            region,
            &format!("the polygon at ({cx:.3}, {cy:.3}) after the offset"),
        )
        .map_err(|e| gone(cx, cy, &e))?
    } else {
        scaled
    };
    Ok(line)
}

fn gone(x: f64, y: f64, why: &str) -> String {
    format!("the polygon at ({x:.3}, {y:.3}) is gone after the shrink, the reduction and the kerf: {why}")
}

/// Every polygon of the layer as a path to cut. A layer where a polygon disappears is an error.
pub fn paths(rings: &[Ring], p: &Profile) -> Result<Vec<Path>, String> {
    rings.iter().map(|r| adjusted(r, p)).collect()
}

/// The rings mirrored about the vertical line that passes half way between `min_x` and `max_x` (the box of the whole layer), so that they turn with the other openings; the
/// corners are turned over again to stay counterclockwise.
pub fn mirrored(rings: &[Ring], min_x: f64, max_x: f64) -> Vec<Ring> {
    rings
        .iter()
        .map(|r| {
            let mut m: Ring = r.iter().map(|p| (min_x + max_x - p.0, p.1)).collect();
            m.reverse();
            m
        })
        .collect()
}

/// The smallest `x` and the largest `x` of the rings.
pub fn x_extent(rings: &[Ring]) -> Option<(f64, f64)> {
    let all = rings.iter().flatten();
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in all {
        lo = lo.min(p.0);
        hi = hi.max(p.0);
    }
    (lo <= hi).then_some((lo, hi))
}

/// The openings and the polygons mirrored together about the vertical line through the middle of the box of everything, as the openings alone are by
/// [`crate::openings::mirrored`].
pub fn mirrored_with(openings: &[Opening], rings: &[Ring]) -> (Vec<Opening>, Vec<Ring>) {
    if rings.is_empty() {
        return (crate::openings::mirrored(openings), Vec::new());
    }
    let (mut lo, mut hi) = x_extent(rings).unwrap_or((f64::INFINITY, f64::NEG_INFINITY));
    for o in openings {
        lo = lo.min(o.x - o.w / 2.0);
        hi = hi.max(o.x + o.w / 2.0);
    }
    let moved = openings
        .iter()
        .map(|o| Opening {
            x: lo + hi - o.x,
            ..*o
        })
        .collect();
    (moved, mirrored(rings, lo, hi))
}

/// The area of a ring and the length of its edge, in mm2 and mm.
pub fn area_and_perimeter(ring: &[Pt]) -> (f64, f64) {
    let n = ring.len();
    let perimeter = (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            (b.0 - a.0).hypot(b.1 - a.1)
        })
        .sum();
    (signed_area(ring).abs(), perimeter)
}

/// The corners of the convex hull of the points, counterclockwise, with no point repeated.
fn convex_hull(points: &[Pt]) -> Vec<Pt> {
    let mut pts: Vec<Pt> = points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: Pt, a: Pt, b: Pt| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<Pt> = Vec::with_capacity(pts.len() * 2);
    for &p in &pts {
        while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    let lower = hull.len() + 1;
    for &p in pts.iter().rev().skip(1) {
        while hull.len() >= lower && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    hull.pop();
    hull
}

/// The narrowest width of a ring, in mm: the smallest distance between two parallel lines that hold its convex hull (rotating calipers). A ring with a notch is measured by its hull, so
/// the result can only be wider than its narrowest arm; the ratios keep the smaller of this and `4 x area / perimeter`.
pub fn narrowest_width(ring: &[Pt]) -> f64 {
    let hull = convex_hull(ring);
    let n = hull.len();
    if n < 3 {
        return 0.0;
    }
    let mut best = f64::INFINITY;
    let mut far = 1usize;
    for i in 0..n {
        let (a, b) = (hull[i], hull[(i + 1) % n]);
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let length = ex.hypot(ey);
        if length <= 0.0 {
            continue;
        }
        let distance = |k: usize| {
            let q = hull[k % n];
            ((q.0 - a.0) * ey - (q.1 - a.1) * ex).abs()
        };
        // the farthest corner from this side; the walk only goes forward and at most once round
        let mut steps = 0;
        while steps < n && distance(far + 1) > distance(far) {
            far += 1;
            steps += 1;
        }
        best = best.min(distance(far) / length);
    }
    if best.is_finite() {
        best
    } else {
        0.0
    }
}

/// The two ratios of a polygon as the paste sees it (the ring of [`shown`]) for a sheet of `thickness_mm`: the area over the edge times the thickness, as for every other opening,
/// and the narrowest width (see [`narrowest_width`], never more than `4 x area / perimeter`) over the thickness in place of the smaller side.
pub fn ratios(ring: &[Pt], thickness_mm: f64) -> Result<Ratios, String> {
    if !(thickness_mm.is_finite() && thickness_mm > 0.0) {
        return Err(format!(
            "thickness_mm is {thickness_mm}: it must be more than 0"
        ));
    }
    let (area, perimeter) = area_and_perimeter(ring);
    if !(area > 0.0 && perimeter > 0.0) {
        return Err("a polygon with no area cannot be measured".into());
    }
    let width = narrowest_width(ring).min(4.0 * area / perimeter);
    Ok(Ratios {
        aspect: width / thickness_mm,
        area: area / (perimeter * thickness_mm),
    })
}

/// The thickest sheet, in mm, for which the polygon still meets both limits.
pub fn max_thickness_mm(ring: &[Pt], limits: &Limits) -> f64 {
    let (area, perimeter) = area_and_perimeter(ring);
    let width = narrowest_width(ring).min(4.0 * area / perimeter);
    (width / limits.min_aspect).min(area / (perimeter * limits.min_area))
}

/// The polygons (as the paste sees them) whose ratios are below the limits, with the reason; the numbers of the openings come first, so the polygon at `i` is called
/// `first + i + 1`.
pub fn weak_with(
    rings: &[Ring],
    thickness_mm: f64,
    limits: &Limits,
    first: usize,
) -> Result<Vec<(usize, String)>, String> {
    limits.validate()?;
    let mut out = Vec::new();
    for (i, ring) in rings.iter().enumerate() {
        let r = ratios(ring, thickness_mm)?;
        let (name, value, limit) = if r.aspect < limits.min_aspect {
            ("aspect", r.aspect, limits.min_aspect)
        } else if r.area < limits.min_area {
            ("area", r.area, limits.min_area)
        } else {
            continue;
        };
        let (x0, y0, x1, y1) = bounds(ring);
        out.push((
            i,
            format!(
                "polygon opening {} ({:.3} x {:.3} mm at ({:.3}, {:.3})): {name} ratio {value:.2} is below {limit}; the paste will stay in it (a sheet up to {:.3} mm thick would do)",
                first + i + 1,
                x1 - x0,
                y1 - y0,
                (x0 + x1) / 2.0,
                (y0 + y1) / 2.0,
                max_thickness_mm(ring, limits)
            ),
        ));
    }
    Ok(out)
}

/// The paste the polygons hold when the sheet is `thickness_mm` thick, in microlitres (1 mm3 = 1 uL).
pub fn paste_ul(rings: &[Ring], thickness_mm: f64) -> f64 {
    rings
        .iter()
        .map(|r| area_and_perimeter(r).0 * thickness_mm)
        .sum()
}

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
    let (x0, y0, x1, y1) = bounds(ring);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let f = 1.0 - p.shrink_percent / 100.0;
    let scaled: Ring = ring
        .iter()
        .map(|q| (cx + (q.0 - cx) * f, cy + (q.1 - cy) * f))
        .collect();
    let inward = p.reduction_mm + p.kerf_mm / 2.0;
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
    let mut path = line;
    path.push(path[0]);
    Ok(path)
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

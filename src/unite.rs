// =============================================================================
// EH3D-STENCILCAM - src/unite.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A pad drawn by several shapes in one flash (an aperture macro of several primitives, such as the rounded rectangle that is written as a polygon, four circles and four lines) is one
//! opening: the shapes are joined before any opening is made, so that the reduction and the kerf are taken from the outline of the pad and not from each of its pieces.
//!
//! The join is made once for each aperture, in the coordinates of its macro, with the boolean operations of the geometry crate of the suite and in the order of the macro (a shape that
//! clears takes away what came before it). The macro of the aperture is then written again as what the join gave: one shape for each part that does not touch the others, so that step
//! and repeat, transforms, block apertures and clear polarity work on it as on any other pad. Two flashes are never joined. A join that leaves a hole, or that cannot be made safely, is
//! a note and nothing is opened for it.

use eh3d_geometry::boolean::{combine, BooleanOptions, Operation as Boolean};
use eh3d_geometry::polygon::{ring_contains, signed_area, Containment, Region};
use eh3d_parser_gerber::macros::{evaluate, Evaluated, Primitive};
use eh3d_parser_gerber::{Aperture, Command, GerberFile, MacroDefinition, Operation, Units};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI};

type Pt = (f64, f64);

/// How far, in mm, a joined outline may be from the rounded rectangle it is taken for.
const MATCH_MM: f64 = 0.002;
/// How far, in mm, the polygon drawn for a circle or an arc of the join may be inside the true one.
const ARC_MM: f64 = 0.0005;
/// A hole smaller than this, in mm2, is what the rounding leaves between two shapes that meet.
const SLIT_MM2: f64 = 1e-5;
/// The most primitives of one pad that are joined.
const MAX_PARTS: usize = 256;
/// The most corners of a joined part (the most an outline of a macro may have).
const MAX_CORNERS: usize = 4096;

/// A joined part that is a rectangle with round corners: its size and the radius of its corners, in mm. An obround is one whose radius is half of its smaller side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pad {
    w: f64,
    h: f64,
    r: f64,
}

/// What the joining gave.
#[derive(Debug, Default)]
pub(crate) struct United {
    /// The file with the joined macros, when there was a pad to join.
    pub file: Option<GerberFile>,
    /// The joined parts with round corners, to know them again among the shapes of the layer.
    pub pads: Vec<Pad>,
    /// What could not be joined, each with its reason.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    Hole,
    Ring,
    Unsafe,
}

fn note(why: Why, aperture: u32, lang: &str) -> String {
    let text = match (why, lang) {
        (Why::Hole, "es") => "las formas del pad de la apertura D# dejan un agujero y esa parte no se abre",
        (Why::Hole, "de") => "die Formen des Pads der Blende D# lassen ein Loch, dieser Teil wird nicht geöffnet",
        (Why::Hole, "fr") => "les formes de la pastille de l'ouverture D# laissent un trou : cette partie n'est pas ouverte",
        (Why::Hole, "it") => "le forme della piazzola dell'apertura D# lasciano un foro e quella parte non viene aperta",
        (Why::Hole, "ja") => "アパーチャ D# のパッドの図形に穴が残るため、その部分は開口にしません",
        (Why::Hole, "zh") => "光圈 D# 焊盘的图形留有孔洞，该部分不开口",
        (Why::Hole, "pt") => "as formas do pad da abertura D# deixam um furo e essa parte não é aberta",
        (Why::Hole, _) => "the shapes of the pad of aperture D# leave a hole, so that part is not opened",
        (Why::Ring, "es") => "el pad de la apertura D# tiene un moiré o un alivio térmico entre sus formas y no se abre",
        (Why::Ring, "de") => "das Pad der Blende D# hat ein Moiré oder eine Wärmefalle unter seinen Formen und wird nicht geöffnet",
        (Why::Ring, "fr") => "la pastille de l'ouverture D# contient un moiré ou un frein thermique : elle n'est pas ouverte",
        (Why::Ring, "it") => "la piazzola dell'apertura D# ha un moiré o un thermal tra le sue forme e non viene aperta",
        (Why::Ring, "ja") => "アパーチャ D# のパッドにはモアレまたはサーマルが含まれるため、開口にしません",
        (Why::Ring, "zh") => "光圈 D# 的焊盘含有莫尔或热焊盘图形，不开口",
        (Why::Ring, "pt") => "o pad da abertura D# tem um moiré ou um alívio térmico entre as suas formas e não é aberto",
        (Why::Ring, _) => "the pad of aperture D# has a moire or a thermal among its shapes, so it is not opened",
        (Why::Unsafe, "es") => "las formas del pad de la apertura D# no se pueden unir con seguridad y no se abre",
        (Why::Unsafe, "de") => "die Formen des Pads der Blende D# lassen sich nicht sicher vereinen, es wird nicht geöffnet",
        (Why::Unsafe, "fr") => "les formes de la pastille de l'ouverture D# ne peuvent pas être réunies de façon sûre : elle n'est pas ouverte",
        (Why::Unsafe, "it") => "le forme della piazzola dell'apertura D# non si possono unire in modo sicuro e non viene aperta",
        (Why::Unsafe, "ja") => "アパーチャ D# のパッドの図形は安全に結合できないため、開口にしません",
        (Why::Unsafe, "zh") => "光圈 D# 焊盘的图形无法安全合并，不开口",
        (Why::Unsafe, "pt") => "as formas do pad da abertura D# não podem ser unidas com segurança e não é aberto",
        (Why::Unsafe, _) => "the shapes of the pad of aperture D# cannot be joined safely, so it is not opened",
    };
    text.replace("D#", &format!("D{aperture}"))
}

/// The apertures that something flashes, in the layer or in a block.
fn flashed(file: &GerberFile) -> BTreeSet<u32> {
    let mut found = BTreeSet::new();
    let mut walk = |commands: &[Command]| {
        let mut current = None;
        for c in commands {
            match &c.op {
                Operation::SelectAperture(n) => current = Some(*n),
                Operation::Flash { .. } => found.extend(current),
                _ => {}
            }
        }
    };
    walk(&file.commands);
    for a in file.apertures.values() {
        if let Aperture::Block { commands } = a {
            walk(commands);
        }
    }
    found
}

/// The segments of a quarter of a circle of `radius` that stay within [`ARC_MM`] of it.
fn quarter(radius: f64) -> usize {
    if radius <= ARC_MM {
        return 8;
    }
    let step = 2.0 * (1.0 - ARC_MM / radius).acos();
    ((FRAC_PI_2 / step).ceil() as usize).clamp(8, 256)
}

/// The outline, counterclockwise, of a rectangle of `w` by `h` centred on `(x, y)` with corners of radius `r` (a circle when both sides are twice the radius).
fn rounded_ring(x: f64, y: f64, w: f64, h: f64, r: f64) -> Vec<Pt> {
    let r = r.max(0.0).min(w.min(h) / 2.0);
    let (dx, dy) = (w / 2.0 - r, h / 2.0 - r);
    let q = quarter(r);
    let mut ring: Vec<Pt> = Vec::with_capacity(4 * (q + 1));
    let near = |a: Pt, b: Pt| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    for (k, (cx, cy)) in [(dx, dy), (-dx, dy), (-dx, -dy), (dx, -dy)]
        .into_iter()
        .enumerate()
    {
        for i in 0..=q {
            let a = FRAC_PI_2 * (k as f64 + i as f64 / q as f64);
            let p = (x + cx + r * a.cos(), y + cy + r * a.sin());
            if !ring.last().is_some_and(|last| near(*last, p)) {
                ring.push(p);
            }
        }
    }
    if ring.len() > 1 && near(ring[0], ring[ring.len() - 1]) {
        ring.pop();
    }
    ring
}

/// The signed distance of a point to the edge of a rounded rectangle (negative inside).
fn distance(p: Pt, centre: Pt, w: f64, h: f64, r: f64) -> f64 {
    let qx = (p.0 - centre.0).abs() - (w / 2.0 - r);
    let qy = (p.1 - centre.1).abs() - (h / 2.0 - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// The centre and the size of the box that holds the points.
fn frame(ring: &[Pt]) -> (Pt, f64, f64) {
    let b = ring.iter().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)],
    );
    (
        ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0),
        b[2] - b[0],
        b[3] - b[1],
    )
}

/// Whether the sides of a polygon cross one another.
fn crosses_itself(v: &[Pt]) -> bool {
    let side = |a: Pt, b: Pt, c: Pt| {
        let s = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if s > 1e-12 {
            1
        } else if s < -1e-12 {
            -1
        } else {
            0
        }
    };
    let n = v.len();
    (0..n).any(|i| {
        let (a, b) = (v[i], v[(i + 1) % n]);
        (i + 2..n).any(|j| {
            let (c, d) = (v[j], v[(j + 1) % n]);
            side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0
        })
    })
}

/// The parts of a pad that do not touch one another, the outline of each, in mm; the second value says that one part had a hole and was left out.
fn joined(primitives: &[Primitive], k: f64) -> Result<(Vec<Vec<Pt>>, bool), Why> {
    if primitives.len() > MAX_PARTS {
        return Err(Why::Unsafe);
    }
    let mut so_far = Region::new();
    for p in primitives {
        let ring = match p {
            Primitive::Moire { .. } | Primitive::Thermal { .. } => return Err(Why::Ring),
            Primitive::Circle {
                diameter,
                center,
                rotation,
                ..
            } => {
                let d = diameter * k;
                if !(d.is_finite() && d >= 0.0) {
                    return Err(Why::Unsafe);
                }
                if d == 0.0 {
                    continue;
                }
                let (sin, cos) = rotation.to_radians().sin_cos();
                let (x, y) = (
                    (center.0 * cos - center.1 * sin) * k,
                    (center.0 * sin + center.1 * cos) * k,
                );
                rounded_ring(x, y, d, d, d / 2.0)
            }
            other => {
                let Some(corners) = other.corners() else {
                    return Err(Why::Unsafe);
                };
                let corners: Vec<Pt> = corners.iter().map(|c| (c.0 * k, c.1 * k)).collect();
                if corners.len() < 3 {
                    continue;
                }
                if corners.len() > MAX_CORNERS || crosses_itself(&corners) {
                    return Err(Why::Unsafe);
                }
                if signed_area(&corners).abs() < 1e-12 {
                    continue;
                }
                corners
            }
        };
        if ring.iter().any(|c| !(c.0.is_finite() && c.1.is_finite())) {
            return Err(Why::Unsafe);
        }
        let operation = if p.is_dark() {
            Boolean::Union
        } else {
            Boolean::Difference
        };
        let done = combine(
            operation,
            &so_far,
            &Region::from_ring(ring),
            &BooleanOptions::default(),
        )
        .map_err(|_| Why::Unsafe)?;
        if done.dropped_edges > 0 {
            return Err(Why::Unsafe);
        }
        so_far = done.region;
    }
    let (outlines, holes): (Vec<_>, Vec<_>) =
        so_far.rings.into_iter().partition(|r| signed_area(r) > 0.0);
    let mut holed = vec![false; outlines.len()];
    for hole in holes.iter().filter(|h| signed_area(h).abs() > SLIT_MM2) {
        let probe = ((hole[0].0 + hole[1].0) / 2.0, (hole[0].1 + hole[1].1) / 2.0);
        // the smallest outline that holds the hole
        let owner = outlines
            .iter()
            .enumerate()
            .filter(|(_, o)| ring_contains(o, probe) != Containment::Outside)
            .min_by(|a, b| signed_area(a.1).total_cmp(&signed_area(b.1)))
            .map(|(i, _)| i);
        match owner {
            Some(i) => holed[i] = true,
            None => return Err(Why::Unsafe),
        }
    }
    let any = holed.contains(&true);
    let whole = outlines
        .into_iter()
        .zip(holed)
        .filter(|(_, h)| !h)
        .map(|(o, _)| o)
        .collect();
    Ok((whole, any))
}

/// Whether an outline is the rounded rectangle of its own box with corners of radius `r`: no point outside it, and nothing of it (less the tolerance) left uncovered.
fn is_rounded(ring: &[Pt], centre: Pt, w: f64, h: f64, r: f64) -> bool {
    if ring
        .iter()
        .any(|p| distance(*p, centre, w, h, r) > MATCH_MM)
    {
        return false;
    }
    let inner = rounded_ring(
        centre.0,
        centre.1,
        w - 2.0 * MATCH_MM,
        h - 2.0 * MATCH_MM,
        r - MATCH_MM,
    );
    combine(
        Boolean::Difference,
        &Region::from_ring(inner),
        &Region::from_ring(ring.to_vec()),
        &BooleanOptions::default(),
    )
    .is_ok_and(|left| {
        left.dropped_edges == 0
            && left
                .region
                .rings
                .iter()
                .map(|r| signed_area(r))
                .sum::<f64>()
                .abs()
                <= 1e-6
    })
}

/// The radius of the corners when the outline is a rounded rectangle; `circles` are the radii the circles of the pad have.
fn radius_of(ring: &[Pt], circles: &[f64]) -> Option<f64> {
    let (centre, w, h) = frame(ring);
    if w <= 4.0 * MATCH_MM || h <= 4.0 * MATCH_MM {
        return None;
    }
    let half = w.min(h) / 2.0;
    circles
        .iter()
        .copied()
        .chain([half, 0.0])
        .filter(|r| *r <= half + MATCH_MM)
        .map(|r| if r > half - MATCH_MM { half } else { r })
        .find(|r| is_rounded(ring, centre, w, h, *r))
}

fn outline_line(ring: &[Pt], k: f64) -> String {
    let mut line = format!("4,1,{}", ring.len());
    for p in ring.iter().chain(ring.first()) {
        line.push_str(&format!(",{:.9},{:.9}", p.0 / k, p.1 / k));
    }
    line.push_str(",0");
    line
}

/// The lines of the macro that draws the joined pad, the rounded parts it has and what could not be opened.
fn rewritten(read: &Evaluated, k: f64) -> (Vec<String>, Vec<Pad>, Option<Why>) {
    if !read.skipped.is_empty() {
        return (Vec::new(), Vec::new(), Some(Why::Unsafe));
    }
    let (parts, holed) = match joined(&read.primitives, k) {
        Ok(done) => done,
        Err(why) => return (Vec::new(), Vec::new(), Some(why)),
    };
    let circles: Vec<f64> = read
        .primitives
        .iter()
        .filter_map(|p| match p {
            Primitive::Circle { diameter, .. } => Some(diameter * k / 2.0),
            _ => None,
        })
        .collect();
    let (mut lines, mut pads) = (Vec::new(), Vec::new());
    let mut why = holed.then_some(Why::Hole);
    for ring in parts {
        let ((x, y), w, h) = frame(&ring);
        let outline = match radius_of(&ring, &circles) {
            Some(r) if r >= w.max(h) / 2.0 - MATCH_MM => {
                lines.push(format!("1,1,{:.9},{:.9},{:.9}", w / k, x / k, y / k));
                continue;
            }
            Some(r) if r > MATCH_MM => {
                pads.push(Pad { w, h, r });
                rounded_ring(x, y, w, h, r)
            }
            Some(_) => rounded_ring(x, y, w, h, 0.0),
            // any other outline is given as it is: the rules for a region decide what it becomes
            None => ring,
        };
        if outline.len() > MAX_CORNERS {
            why = Some(Why::Unsafe);
            continue;
        }
        lines.push(outline_line(&outline, k));
    }
    (lines, pads, why)
}

/// Joins the shapes of every flashed macro aperture that has more than one.
pub(crate) fn unite(file: &GerberFile, lang: &str) -> United {
    let mut out = United::default();
    let k = file.units.unwrap_or(Units::Millimetres).to_mm(1.0);
    for number in flashed(file) {
        let Some(Aperture::Macro { name, params }) = file.apertures.get(&number) else {
            continue;
        };
        let Some(definition) = file.macros.get(name) else {
            continue;
        };
        let read = evaluate(definition, params);
        if read.primitives.len() + read.skipped.len() < 2 {
            continue;
        }
        let (body, pads, why) = rewritten(&read, k);
        out.notes.extend(why.map(|w| note(w, number, lang)));
        out.pads.extend(pads);
        let changed = out.file.get_or_insert_with(|| file.clone());
        let name = format!("EH3D_UNITED_{number}");
        changed.macros.insert(
            name.clone(),
            MacroDefinition {
                name: name.clone(),
                body,
            },
        );
        changed.apertures.insert(
            number,
            Aperture::Macro {
                name,
                params: Vec::new(),
            },
        );
    }
    out
}

/// The radius of the corners of a region that is one of the joined rounded parts (turned by a quarter or scaled as a whole), told by the points of its outline and its area.
pub(crate) fn rounded_radius(ring: &[Pt], pads: &[Pad]) -> Option<f64> {
    let (centre, w, h) = frame(ring);
    let area = signed_area(ring).abs();
    pads.iter().find_map(|pad| {
        [(pad.w, pad.h), (pad.h, pad.w)]
            .into_iter()
            .find_map(|(pw, ph)| {
                let scale = w / pw;
                if (h - ph * scale).abs() > MATCH_MM {
                    return None;
                }
                let r = (pad.r * scale).min(w.min(h) / 2.0);
                let exact = w * h - (4.0 - PI) * r * r;
                let on_edge = ring
                    .iter()
                    .all(|p| distance(*p, centre, w, h, r).abs() <= MATCH_MM);
                (on_edge && (area - exact).abs() <= 2.0 * PI * r * MATCH_MM + 1e-6).then_some(r)
            })
    })
}

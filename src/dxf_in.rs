// =============================================================================
// EH3D-STENCILCAM - src/dxf_in.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The openings of a stencil drawn in a DXF file (the text form): a circle (`CIRCLE`) is a round opening and a closed light polyline (`LWPOLYLINE`) of four corners with square corners
//! and sides along the axes is a rectangular one. Anything else that is drawn (lines, arcs, other polylines, text) cannot become an opening and is a note, once each kind. The drawing's own unit
//! (`$INSUNITS`: from micro-inches to hectometres, among them inches, feet, mils, millimetres, centimetres and metres) is turned into millimetres; a drawing that does not say is taken to be in millimetres, and a code that is not known is a note.

use crate::openings::{Form, Opening};

/// The extension of a drawing, in lower case.
pub const EXTENSION: &str = "dxf";

/// The most entities of a drawing that are read: a stencil has some thousands of openings at most, and a drawing past this is refused instead of being read for ever.
pub const MAX_ENTITIES: usize = 200_000;

/// The sides of a rectangle may differ from the axes by this much (mm) and still be one.
const AXIS_TOLERANCE_MM: f64 = 0.001;

/// The size in millimetres of the unit a `$INSUNITS` code names, or `None` for a code that is not in the table of the format.
fn unit_mm(code: i64) -> Option<f64> {
    Some(match code {
        0 | 4 => 1.0,
        1 => 25.4,
        2 => 304.8,
        3 => 1_609_344.0,
        5 => 10.0,
        6 => 1000.0,
        7 => 1_000_000.0,
        8 => 0.000_025_4,
        9 => 0.025_4,
        10 => 914.4,
        11 => 0.000_000_1,
        12 => 0.000_001,
        13 => 0.001,
        14 => 100.0,
        15 => 10_000.0,
        16 => 100_000.0,
        _ => return None,
    })
}

#[derive(Default)]
struct Entity {
    kind: String,
    closed: bool,
    x: f64,
    y: f64,
    radius: f64,
    vertices: Vec<(f64, f64, f64)>,
}

/// Whether a file name is a drawing (by its extension, in either case).
pub fn is_drawing(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

/// What a drawing gives: its openings, its polygons and what could not become an opening (each with its reason).
pub type Drawn = (Vec<Opening>, Vec<crate::polygon::Ring>, Vec<String>);

/// The openings of a drawing and what could not become one.
pub fn from_dxf(text: &str) -> Result<(Vec<Opening>, Vec<String>), String> {
    from_dxf_rules(text, false).map(|(openings, _, notes)| (openings, notes))
}

/// The openings of a drawing, its polygons and what could not become an opening. With `polygon_openings` a closed polyline of three corners or more that is not a rectangle along the
/// axes (and has no arc) is a polygon, a ring that is counterclockwise with its first corner not repeated; without it such a polyline is a note, as it is in [`from_dxf`].
pub fn from_dxf_rules(text: &str, polygon_openings: bool) -> Result<Drawn, String> {
    // read pair by pair: a drawing past the limit of entities is refused without reading the rest of it
    let mut lines = text.lines();
    let mut read_any = false;
    let number = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite());
    let mut unit = 1.0;
    let mut entities: Vec<Entity> = Vec::new();
    let mut in_entities = false;
    let mut current: Option<Entity> = None;
    let mut pending_unit = false;
    let mut unit_note: Option<String> = None;
    let mut vertex: Option<(f64, f64, f64)> = None;
    while let Some(code) = lines.next() {
        let Some(value) = lines.next() else { break };
        let code = code
            .trim()
            .parse::<i64>()
            .map_err(|_| format!("'{}' is not a group code of a DXF file", code.trim()))?;
        read_any = true;
        let value = value.trim().to_string();
        let (code, value) = (&code, &value);
        if *code == 0 {
            if let Some(v) = vertex.take() {
                if let Some(e) = current.as_mut() {
                    e.vertices.push(v);
                }
            }
            if let Some(e) = current.take() {
                entities.push(e);
                if entities.len() > MAX_ENTITIES {
                    return Err(format!("the drawing has more than {MAX_ENTITIES} entities"));
                }
            }
            match value.as_str() {
                "SECTION" | "ENDSEC" | "EOF" => {
                    if value == "ENDSEC" {
                        in_entities = false;
                    }
                }
                kind if in_entities => {
                    current = Some(Entity {
                        kind: kind.to_string(),
                        ..Entity::default()
                    })
                }
                _ => {}
            }
            continue;
        }
        if *code == 2 && value == "ENTITIES" {
            in_entities = true;
            continue;
        }
        if *code == 9 {
            pending_unit = value == "$INSUNITS";
            continue;
        }
        if pending_unit && *code == 70 {
            match value.parse::<i64>().ok().and_then(unit_mm) {
                Some(u) => unit = u,
                None => {
                    unit = 1.0;
                    unit_note = Some(format!(
                        "dxf units: the code '{value}' of $INSUNITS is not known, so the drawing was taken to be in millimetres"
                    ));
                }
            }
            pending_unit = false;
            continue;
        }
        let Some(e) = current.as_mut() else { continue };
        match (e.kind.as_str(), *code) {
            ("CIRCLE", 40) => e.radius = number(value).unwrap_or(0.0),
            // a centre that cannot be read stays NaN, so the circle is left out with a note instead of being placed at 0
            ("CIRCLE", 10) => e.x = number(value).unwrap_or(f64::NAN),
            ("CIRCLE", 20) => e.y = number(value).unwrap_or(f64::NAN),
            ("LWPOLYLINE", 70) => {
                e.closed = value.parse::<i64>().map(|f| f & 1 == 1).unwrap_or(false)
            }
            ("LWPOLYLINE", 10) => {
                if let Some(v) = vertex.take() {
                    e.vertices.push(v);
                }
                vertex = Some((number(value).unwrap_or(f64::NAN), 0.0, 0.0));
            }
            ("LWPOLYLINE", 20) => {
                if let Some(v) = vertex.as_mut() {
                    v.1 = number(value).unwrap_or(f64::NAN);
                }
            }
            ("LWPOLYLINE", 42) => {
                if let Some(v) = vertex.as_mut() {
                    // a bulge that cannot be read is not a straight side
                    v.2 = number(value).unwrap_or(f64::NAN);
                }
            }
            _ => {}
        }
    }
    if !read_any {
        return Err(String::from("the drawing is empty"));
    }
    if let Some(v) = vertex.take() {
        if let Some(e) = current.as_mut() {
            e.vertices.push(v);
        }
    }
    if let Some(e) = current.take() {
        entities.push(e);
    }
    let (mut openings, mut notes) = (Vec::new(), Vec::new());
    let mut rings: Vec<crate::polygon::Ring> = Vec::new();
    notes.extend(unit_note);
    let mut skipped: Vec<Skipped> = Vec::new();
    for e in &entities {
        match e.kind.as_str() {
            "CIRCLE" if e.radius > 0.0 && (e.x.is_nan() || e.y.is_nan()) => note_once(
                &mut skipped,
                &mut notes,
                "CIRCLE",
                "a circle with a centre that is not a number was left out",
            ),
            "CIRCLE" if e.radius > 0.0 => openings.push(Opening {
                x: e.x * unit,
                y: e.y * unit,
                w: e.radius * 2.0 * unit,
                h: e.radius * 2.0 * unit,
                form: Form::Round,
            }),
            "CIRCLE" => note_once(&mut skipped, &mut notes, "CIRCLE", "a circle with no radius is not an opening"),
            "LWPOLYLINE" => match rectangle(e, unit) {
                Some(o) => openings.push(o),
                None if polygon_openings => match polygon_of(e, unit) {
                    Ok(ring) => rings.push(ring),
                    Err(why) => note_once(&mut skipped, &mut notes, "LWPOLYLINE", &why),
                },
                None => note_once(
                    &mut skipped,
                    &mut notes,
                    "LWPOLYLINE",
                    "a polyline that is not a closed rectangle with its sides along the axes is not an opening",
                ),
            },
            "VERTEX" | "SEQEND" | "POINT" => {}
            other => note_once(
                &mut skipped,
                &mut notes,
                other,
                "this kind of entity cannot become an opening (only circles and rectangles can)",
            ),
        }
    }
    // how many entities each note stands for, so that a hundred arcs do not read as one
    for s in &skipped {
        if s.count > 1 {
            notes[s.note] = format!("{} ({} entities)", notes[s.note], s.count);
        }
    }
    // a size or a place so big that it overflows is not an opening
    let before = openings.len();
    openings.retain(|o| {
        o.x.is_finite()
            && o.y.is_finite()
            && o.w.is_finite()
            && o.h.is_finite()
            && o.w > 0.0
            && o.h > 0.0
    });
    if openings.len() != before {
        notes.push(String::from(
            "dxf: an entity with a size or a place too big to be a number was left out",
        ));
    }
    if openings.is_empty() && rings.is_empty() && notes.is_empty() {
        notes.push(String::from(
            "the drawing has no circle or rectangle: there is nothing to cut",
        ));
    }
    Ok((openings, rings, notes))
}

/// The ring of a closed polyline that is not a rectangle, in millimetres.
fn polygon_of(e: &Entity, unit: f64) -> Result<crate::polygon::Ring, String> {
    if !e.closed {
        return Err(String::from(
            "a polyline that is not closed is not an opening",
        ));
    }
    if e.vertices.iter().any(|v| v.2.is_nan()) {
        return Err(String::from(
            "a polyline with a bulge that is not a number is not an opening",
        ));
    }
    if e.vertices.iter().any(|v| v.2 != 0.0) {
        return Err(String::from(
            "a polyline with an arc (a bulge) is not an opening: only straight sides are cut as a polygon",
        ));
    }
    if e.vertices
        .iter()
        .any(|v| !v.0.is_finite() || !v.1.is_finite())
    {
        return Err(String::from(
            "a polyline with a corner that is not a number is not an opening",
        ));
    }
    let pts: Vec<(f64, f64)> = e
        .vertices
        .iter()
        .map(|v| (v.0 * unit, v.1 * unit))
        .collect();
    crate::polygon::region_ring(&pts)
        .map_err(|why| format!("a polyline cannot be a polygon opening: {why}"))
}

/// The entities left out for one reason: the place of their note and how many they are.
struct Skipped {
    text: String,
    note: usize,
    count: usize,
}

fn note_once(seen: &mut Vec<Skipped>, notes: &mut Vec<String>, kind: &str, why: &str) {
    let text = format!("dxf {kind}: {why}");
    if let Some(s) = seen.iter_mut().find(|s| s.text == text) {
        s.count += 1;
        return;
    }
    seen.push(Skipped {
        text: text.clone(),
        note: notes.len(),
        count: 1,
    });
    notes.push(text);
}

fn rectangle(e: &Entity, unit: f64) -> Option<Opening> {
    if !e.closed
        || e.vertices.len() != 4
        || e.vertices
            .iter()
            .any(|v| !v.0.is_finite() || !v.1.is_finite() || v.2 != 0.0)
    {
        return None;
    }
    let v: Vec<(f64, f64)> = e
        .vertices
        .iter()
        .map(|p| (p.0 * unit, p.1 * unit))
        .collect();
    let (x0, x1) = (
        v.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
        v.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max),
    );
    let (y0, y1) = (
        v.iter().map(|p| p.1).fold(f64::INFINITY, f64::min),
        v.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
    );
    // every corner is a corner of the box, and the box has a width and a height
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let on_a_corner = |p: &(f64, f64)| {
        corners.iter().any(|c| {
            (c.0 - p.0).abs() <= AXIS_TOLERANCE_MM && (c.1 - p.1).abs() <= AXIS_TOLERANCE_MM
        })
    };
    if x1 - x0 <= AXIS_TOLERANCE_MM || y1 - y0 <= AXIS_TOLERANCE_MM || !v.iter().all(on_a_corner) {
        return None;
    }
    Some(Opening {
        x: (x0 + x1) / 2.0,
        y: (y0 + y1) / 2.0,
        w: x1 - x0,
        h: y1 - y0,
        form: Form::Rectangle,
    })
}

/// Why a drawing may not be the whole stencil or have its size: it does not end, a section of it is not closed or it does not say its unit (millimetres are then only a guess).
pub fn drawing_doubts(text: &str) -> Option<&'static str> {
    let mut lines = text.lines().map(str::trim);
    let (mut ended, mut open, mut unit) = (false, 0i64, false);
    let mut variable = false;
    while let (Some(code), Some(value)) = (lines.next(), lines.next()) {
        match (code, value) {
            ("0", "SECTION") => open += 1,
            ("0", "ENDSEC") => open -= 1,
            ("0", "EOF") => ended = true,
            ("9", name) => variable = name == "$INSUNITS",
            ("70", number) if variable => unit = number.parse::<i64>().is_ok_and(|n| n != 0),
            _ => {}
        }
    }
    if !ended || open != 0 {
        Some("the drawing may be cut short (it does not end as a DXF file does)")
    } else if !unit {
        Some("the drawing does not say its unit: millimetres are only supposed")
    } else {
        None
    }
}

// =============================================================================
// EH3D-STENCILCAM - src/output.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The closed paths of the openings and the files that carry them to a laser (G-code) or to a plotter (HP-GL).

use crate::openings::{adjusted, Form, Opening};
use crate::profile::Profile;
use eh3d_parser_gcode::emit::number;

/// What `convert` and the window write, chosen by the end of the name of the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputKind {
    Gcode,
    Plot,
    Drawing,
}

/// The kind of program that `name` asks for; `None` for an end of a name that is not one of a program or a drawing. A name with no end is G-code.
pub fn output_kind(name: &str) -> Option<OutputKind> {
    let end = std::path::Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    match end.as_deref() {
        None | Some("nc" | "ngc" | "gcode" | "gc" | "tap" | "cnc" | "txt") => {
            Some(OutputKind::Gcode)
        }
        Some("plt" | "hpgl" | "hp" | "hgl") => Some(OutputKind::Plot),
        Some("dxf") => Some(OutputKind::Drawing),
        Some(_) => None,
    }
}

/// Segments of a quarter of a circle.
const QUARTER: usize = 8;

pub type Path = Vec<(f64, f64)>;

/// The closed outline of an opening (the first point is repeated at the end), with corners of `radius` mm (a round or an obround opening is all corner; a pad with round corners of
/// its own keeps the larger of the two radii).
pub fn outline(o: &Opening, radius: f64) -> Path {
    let r = match o.form {
        Form::Round | Form::Obround => o.w.min(o.h) / 2.0,
        Form::Rectangle | Form::Rounded { .. } => {
            radius.max(o.form.pad_radius_mm()).min(o.w.min(o.h) / 2.0)
        }
    };
    let (hw, hh) = (o.w / 2.0, o.h / 2.0);
    // the centres of the four corner arcs, counter-clockwise from the upper right one
    let corners = [
        (hw - r, hh - r, 0.0),
        (-hw + r, hh - r, 90.0),
        (-hw + r, -hh + r, 180.0),
        (hw - r, -hh + r, 270.0),
    ];
    let mut path = Vec::new();
    for (cx, cy, start) in corners {
        for k in 0..=QUARTER {
            let a = (start + 90.0 * k as f64 / QUARTER as f64).to_radians();
            path.push((o.x + cx + r * a.cos(), o.y + cy + r * a.sin()));
        }
    }
    if r == 0.0 {
        // sharp corners: every corner arc is the same point repeated, and the laser would stop there for nothing
        path.dedup();
    }
    path.push(path[0]);
    path
}

/// Every opening of the layer as a path to cut, adjusted for the material. A layer where an opening disappears is an error (nothing is cut half way).
pub fn paths(openings: &[Opening], p: &Profile) -> Result<Vec<Path>, String> {
    openings
        .iter()
        .map(|o| adjusted(o, p).map(|a| outline(&a, p.corner_radius_mm)))
        .collect()
}

/// Moves the paths so that the lower-left corner of the box that holds them lies at `origin` (the program then starts from where the sheet is, not from where the board was drawn).
pub fn move_to_origin(paths: &mut [Path], origin: (f64, f64)) {
    let points = paths
        .iter()
        .flatten()
        .filter(|p| p.0.is_finite() && p.1.is_finite());
    let min_x = points.clone().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let min_y = points.map(|p| p.1).fold(f64::INFINITY, f64::min);
    if !min_x.is_finite() || !min_y.is_finite() {
        return;
    }
    let (dx, dy) = (origin.0 - min_x, origin.1 - min_y);
    for p in paths.iter_mut().flatten() {
        p.0 += dx;
        p.1 += dy;
    }
}

/// The first point of the paths that lies outside the bed (`0..=width` by `0..=height`), if there is one. Only the points of the paths: a program with leads is checked with
/// [`outside_bed_with_leads`].
pub fn outside_bed(paths: &[Path], bed: (f64, f64)) -> Option<(f64, f64)> {
    paths
        .iter()
        .flatten()
        .copied()
        .find(|p| !(p.0 >= 0.0 && p.0 <= bed.0 && p.1 >= 0.0 && p.1 <= bed.1))
}

/// A point this far outside the bed is the rounding of a sum (a stencil moved to the origin 0,0), not a move of the head.
const BED_ROUNDING_MM: f64 = 1e-9;

/// The first point the head goes to that lies outside the bed (`0..=width` by `0..=height`), if there is one: the points of each contour and, with them, where its lead-in starts
/// and where its lead-out ends (`forms[i]` is the form of `paths[i]`, which chooses its leads). With every lead at 0 only the contours count.
pub fn outside_bed_with_leads(
    paths: &[Path],
    forms: &[Form],
    leads: &FormLeads,
    bed: (f64, f64),
) -> Option<(f64, f64)> {
    let inside = |p: &(f64, f64)| {
        p.0 >= -BED_ROUNDING_MM
            && p.0 <= bed.0 + BED_ROUNDING_MM
            && p.1 >= -BED_ROUNDING_MM
            && p.1 <= bed.1 + BED_ROUNDING_MM
    };
    paths
        .iter()
        .enumerate()
        .filter(|(_, path)| !path.is_empty())
        .find_map(|(k, path)| {
            let lead = forms.get(k).map_or(leads.general, |f| leads.for_form(*f));
            let (entry, exit) = lead_points(path, lead.in_mm, lead.out_mm);
            entry
                .into_iter()
                .chain(path.iter().copied())
                .chain(exit)
                .find(|p| !inside(p))
        })
}

/// The paths and their forms as they are cut with `passes` passes: all the contours once, then all of them again.
pub fn repeated(paths: &[Path], forms: &[Form], passes: u32) -> (Vec<Path>, Vec<Form>) {
    (
        (0..passes).flat_map(|_| paths.iter().cloned()).collect(),
        (0..passes).flat_map(|_| forms.iter().copied()).collect(),
    )
}

/// The forms of the openings, in the order of [`paths`] (the form of each path, to choose its leads).
pub fn forms(openings: &[Opening]) -> Vec<Form> {
    openings.iter().map(|o| o.form).collect()
}

/// The paths in the order of a greedy walk: always the nearest one that is left, starting at the origin, so that the head does not cross the sheet back and forth.
/// The start points go in a grid of about one per cell and the nearest one is looked for ring by ring, so a layer of a hundred thousand openings is ordered in moments
/// (the plain walk is quadratic). The result is the one of the plain walk: of two paths at the same distance the first of the list goes first.
pub fn ordered(paths: &[Path]) -> Vec<Path> {
    ordered_indices(paths)
        .into_iter()
        .map(|k| paths[k].clone())
        .collect()
}

/// The indices of `paths` in the order of [`ordered`], so that what belongs to each path (its form, for example) can follow it.
pub fn ordered_indices(paths: &[Path]) -> Vec<usize> {
    let mut out = Vec::with_capacity(paths.len());
    // a path with no point has no start and nothing to cut: it is left out of the order (every writer goes through this list)
    let live: Vec<usize> = (0..paths.len()).filter(|&k| !paths[k].is_empty()).collect();
    let n = live.len();
    if n == 0 {
        return out;
    }
    let starts: Vec<(f64, f64)> = live.iter().map(|&k| paths[k][0]).collect();
    let (mut x0, mut y0) = (f64::INFINITY, f64::INFINITY);
    let (mut x1, mut y1) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for s in &starts {
        x0 = x0.min(s.0);
        y0 = y0.min(s.1);
        x1 = x1.max(s.0);
        y1 = y1.max(s.1);
    }
    let side = ((n as f64).sqrt().ceil() as usize).clamp(1, 2048);
    let cw = ((x1 - x0) / side as f64).max(1e-9);
    let ch = ((y1 - y0) / side as f64).max(1e-9);
    let cell = |p: (f64, f64)| -> (usize, usize) {
        let cx = (((p.0 - x0) / cw).floor().max(0.0) as usize).min(side - 1);
        let cy = (((p.1 - y0) / ch).floor().max(0.0) as usize).min(side - 1);
        (cx, cy)
    };
    let mut grid: Vec<Vec<usize>> = vec![Vec::new(); side * side];
    for (k, s) in starts.iter().enumerate() {
        let (cx, cy) = cell(*s);
        grid[cy * side + cx].push(k);
    }
    let smallest_cell = cw.min(ch);
    let mut at = (0.0, 0.0);
    for _ in 0..n {
        let (cx, cy) = cell(at);
        let mut best: Option<(f64, usize)> = None;
        for r in 0..=side as i64 {
            for dx in -r..=r {
                let on_edge = dx.abs() == r;
                let mut dy = -r;
                while dy <= r {
                    let (gx, gy) = (cx as i64 + dx, cy as i64 + dy);
                    if gx >= 0 && gy >= 0 && (gx as usize) < side && (gy as usize) < side {
                        for &k in &grid[gy as usize * side + gx as usize] {
                            let d = ((starts[k].0 - at.0).powi(2) + (starts[k].1 - at.1).powi(2))
                                .sqrt();
                            let better = match best {
                                None => true,
                                Some((bd, bk)) => d < bd || (d == bd && k < bk),
                            };
                            if better {
                                best = Some((d, k));
                            }
                        }
                    }
                    // inside the ring only its two sides are visited, on its top and bottom rows every cell
                    dy += if on_edge || r == 0 { 1 } else { 2 * r };
                }
            }
            if let Some((bd, _)) = best {
                if bd < r as f64 * smallest_cell {
                    break;
                }
            }
        }
        let Some((_, k)) = best else { break };
        let (kx, ky) = cell(starts[k]);
        let bucket = &mut grid[ky * side + kx];
        if let Some(pos) = bucket.iter().position(|&m| m == k) {
            bucket.swap_remove(pos);
        }
        at = starts[k];
        out.push(live[k]);
    }
    out
}

/// G-code for a laser at constant power (`M3`): travel with the laser off, cut each path at `feed_mm_min`.
pub fn gcode(paths: &[Path], feed_mm_min: f64, s_value: u32) -> Result<String, String> {
    gcode_with_wait(paths, feed_mm_min, s_value, 0.0)
}

/// Like [`gcode`], and after each `M3` a wait of `wait_s` seconds (`G4 P`) so that the laser is at its power before the head moves; 0 writes no wait. At most 60 seconds.
pub fn gcode_with_wait(
    paths: &[Path],
    feed_mm_min: f64,
    s_value: u32,
    wait_s: f64,
) -> Result<String, String> {
    gcode_with_leads(paths, feed_mm_min, s_value, wait_s, 0.0, 0.0)
}

/// The most a lead-in or a lead-out may measure, in millimetres.
pub const MAX_LEAD_MM: f64 = 5.0;

/// The length of the lead-in and of the lead-out of a cut, in millimetres (0: none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lead {
    pub in_mm: f64,
    pub out_mm: f64,
}

/// The leads of the cuts by the form of the opening: one for a round opening, one for a rectangular one and one for the rest (the obround openings and every path whose form is not
/// given).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormLeads {
    pub general: Lead,
    pub round: Lead,
    pub rect: Lead,
}

impl FormLeads {
    /// The same leads for every form (what [`gcode_with_leads`] writes).
    pub fn uniform(in_mm: f64, out_mm: f64) -> FormLeads {
        let lead = Lead { in_mm, out_mm };
        FormLeads {
            general: lead,
            round: lead,
            rect: lead,
        }
    }

    /// The leads of an opening of the form `form`: a circle uses `round`, a rectangle (with sharp or round corners) `rect`, an obround opening `general`.
    pub fn for_form(&self, form: Form) -> Lead {
        match form {
            Form::Round => self.round,
            Form::Rectangle | Form::Rounded { .. } => self.rect,
            Form::Obround => self.general,
        }
    }

    /// Every length with the name the messages call it by, in the order they are checked.
    pub fn named(&self) -> [(&'static str, f64); 6] {
        [
            ("lead-in", self.general.in_mm),
            ("lead-out", self.general.out_mm),
            ("lead-in-round", self.round.in_mm),
            ("lead-out-round", self.round.out_mm),
            ("lead-in-rect", self.rect.in_mm),
            ("lead-out-rect", self.rect.out_mm),
        ]
    }
}

/// Points closer than this (in millimetres) are the same point: the end of a closed circle comes back to its start with a rounding error of the sine.
const SAME_POINT_MM: f64 = 1e-9;

/// Whether two points are the same point.
fn same_point(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < SAME_POINT_MM
}

fn unit(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    (dx / len, dy / len)
}

/// The point where the tool enters the sheet and the point where it leaves it (each is `None` when its lead is 0).
pub type LeadPoints = (Option<(f64, f64)>, Option<(f64, f64)>);

/// Where the head enters and where it leaves a closed path. Both are inside the opening, on the part that falls away, so that the burn of the start and the end is never on
/// the edge of the opening nor on the sheet that stays: the lead runs from the first point of the path along the line that halves the corner there, `lead_in_mm` (and
/// `lead_out_mm`) long, and never past the middle of the opening on that line. A length of 0, a path that is not closed or one with no inside gives `None`.
pub fn lead_points(path: &[(f64, f64)], lead_in_mm: f64, lead_out_mm: f64) -> LeadPoints {
    let Some((direction, room)) = inward_direction(path) else {
        return (None, None);
    };
    let start = path[0];
    let at = |length: f64| {
        (length > 0.0).then(|| {
            let d = length.min(room);
            (start.0 + direction.0 * d, start.1 + direction.1 * d)
        })
    };
    (at(lead_in_mm), at(lead_out_mm))
}

/// The unit direction from the first point of a closed path into it and how far a lead may go that way (half the way to the opposite edge).
fn inward_direction(path: &[(f64, f64)]) -> Option<((f64, f64), f64)> {
    let (&start, &end) = (path.first()?, path.last()?);
    let apart = |p: &&(f64, f64)| !same_point(**p, start);
    if !same_point(end, start) {
        return None;
    }
    let next = *path.iter().find(apart)?;
    let previous = *path.iter().rev().find(apart)?;
    let (u1, u2) = (unit(start, next), unit(start, previous));
    let (bx, by) = (u1.0 + u2.0, u1.1 + u2.1);
    let len = bx.hypot(by);
    let mut b = if len > 1e-9 {
        (bx / len, by / len)
    } else {
        (-u1.1, u1.0)
    };
    let probe = |b: (f64, f64)| (start.0 + b.0 * 1e-7, start.1 + b.1 * 1e-7);
    if !inside(probe(b), path) {
        b = (-b.0, -b.1);
        if !inside(probe(b), path) {
            return None;
        }
    }
    let mut hit = f64::INFINITY;
    for edge in path.windows(2) {
        let e = (edge[1].0 - edge[0].0, edge[1].1 - edge[0].1);
        let denominator = b.0 * e.1 - b.1 * e.0;
        if denominator.abs() < 1e-12 {
            continue;
        }
        let w = (edge[0].0 - start.0, edge[0].1 - start.1);
        let t = (w.0 * e.1 - w.1 * e.0) / denominator;
        let s = (w.0 * b.1 - w.1 * b.0) / denominator;
        if t > 1e-6 && (-1e-9..=1.0 + 1e-9).contains(&s) {
            hit = hit.min(t);
        }
    }
    hit.is_finite().then_some((b, hit * 0.5))
}

/// Whether a point is inside a closed outline (a ray to the right crosses it an odd number of times). The outline may repeat its first point at the end or not.
pub fn inside(p: (f64, f64), outline: &[(f64, f64)]) -> bool {
    let Some(&last) = outline.last() else {
        return false;
    };
    let mut previous = last;
    let mut odd = false;
    for &q in outline {
        if (q.1 > p.1) != (previous.1 > p.1)
            && p.0 < q.0 + (p.1 - q.1) / (previous.1 - q.1) * (previous.0 - q.0)
        {
            odd = !odd;
        }
        previous = q;
    }
    odd
}

/// Like [`gcode_with_wait`], with a straight tangent lead-in of `lead_in_mm` before each path and a lead-out of `lead_out_mm` after it (see [`lead_points`]; each at most
/// [`MAX_LEAD_MM`]). The head travels with the laser off to the start of the lead-in, the laser is switched on there (and waits, when asked) and cuts the lead-in, the path
/// and the lead-out, and is switched off at the end of the lead-out. With both leads at 0 the program is the one of [`gcode_with_wait`].
pub fn gcode_with_leads(
    paths: &[Path],
    feed_mm_min: f64,
    s_value: u32,
    wait_s: f64,
    lead_in_mm: f64,
    lead_out_mm: f64,
) -> Result<String, String> {
    write_gcode(
        paths,
        None,
        feed_mm_min,
        s_value,
        wait_s,
        &FormLeads::uniform(lead_in_mm, lead_out_mm),
    )
}

/// Like [`gcode_with_leads`], with the leads chosen by the form of each opening (`forms[i]` is the form of `paths[i]`; see [`FormLeads::for_form`]). Both lists must have the same length.
pub fn gcode_with_form_leads(
    paths: &[Path],
    forms: &[Form],
    feed_mm_min: f64,
    s_value: u32,
    wait_s: f64,
    leads: &FormLeads,
) -> Result<String, String> {
    if forms.len() != paths.len() {
        return Err(format!(
            "there are {} forms for {} paths",
            forms.len(),
            paths.len()
        ));
    }
    write_gcode(paths, Some(forms), feed_mm_min, s_value, wait_s, leads)
}

fn write_gcode(
    paths: &[Path],
    forms: Option<&[Form]>,
    feed_mm_min: f64,
    s_value: u32,
    wait_s: f64,
    leads: &FormLeads,
) -> Result<String, String> {
    if !(wait_s.is_finite() && (0.0..=60.0).contains(&wait_s)) {
        return Err(format!(
            "the laser wait is {wait_s}: it must be from 0 to 60 seconds"
        ));
    }
    for (name, v) in leads.named() {
        if !(v.is_finite() && (0.0..=MAX_LEAD_MM).contains(&v)) {
            return Err(format!(
                "the {name} is {v}: it must be from 0 to {MAX_LEAD_MM} mm"
            ));
        }
    }
    // the top is the one the settings and the command line share; the generator itself accepts any positive speed below it
    let feed_high = crate::config::FEED_MM_MIN_RANGE.1;
    if !(feed_mm_min.is_finite() && feed_mm_min > 0.0 && feed_mm_min <= feed_high) {
        return Err(format!(
            "the feed is {feed_mm_min}: it must be from 0 to {feed_high} mm/min"
        ));
    }
    // the laser is switched off before the first move: it may have been left on by what ran before
    let mut g = format!(
        "G21
G90
F{}
M5
",
        number(feed_mm_min)?
    );
    for k in ordered_indices(paths) {
        let path = &paths[k];
        let lead = forms.map_or(leads.general, |f| leads.for_form(f[k]));
        let (entry, exit) = lead_points(path, lead.in_mm, lead.out_mm);
        let start = entry.unwrap_or(path[0]);
        g.push_str(&format!(
            "G0 X{} Y{}
M3 S{s_value}
",
            number(start.0)?,
            number(start.1)?
        ));
        if wait_s > 0.0 {
            g.push_str(&format!(
                "G4 P{}
",
                number(wait_s)?
            ));
        }
        if entry.is_some() {
            g.push_str(&format!(
                "G1 X{} Y{}
",
                number(path[0].0)?,
                number(path[0].1)?
            ));
        }
        for p in &path[1..] {
            g.push_str(&format!(
                "G1 X{} Y{}
",
                number(p.0)?,
                number(p.1)?
            ));
        }
        if let Some(e) = exit {
            g.push_str(&format!(
                "G1 X{} Y{}
",
                number(e.0)?,
                number(e.1)?
            ));
        }
        g.push_str(
            "M5
",
        );
    }
    g.push_str(
        "M2
",
    );
    Ok(g)
}

/// The time of a G-code job, estimated from the speeds and not from a machine: the seconds of cutting, of waiting for the laser and of the moves with the laser off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeEstimate {
    pub cutting_s: f64,
    pub waiting_s: f64,
    pub rapid_s: f64,
}

impl TimeEstimate {
    pub fn total_s(&self) -> f64 {
        self.cutting_s + self.waiting_s + self.rapid_s
    }
}

/// The time [`gcode_with_leads`] would take for the same arguments plus `rapid_mm_min`, the speed of the moves with the laser off. The head starts at the origin and walks
/// the paths in the order of [`ordered`]: it travels to the start of each lead-in (or of the path), cuts the lead-in, the path and the lead-out at `feed_mm_min`, and waits
/// `wait_s` after each `M3`. Acceleration is not counted, so the real job takes longer. A feed or a rapid speed that is not above zero is refused.
pub fn estimate_time(
    paths: &[Path],
    feed_mm_min: f64,
    wait_s: f64,
    leads: (f64, f64),
    rapid_mm_min: f64,
) -> Result<TimeEstimate, String> {
    estimate_inner(
        paths,
        None,
        feed_mm_min,
        wait_s,
        &FormLeads::uniform(leads.0, leads.1),
        rapid_mm_min,
    )
}

/// Like [`estimate_time`], with the leads chosen by the form of each opening, the way [`gcode_with_form_leads`] writes them (`forms[i]` is the form of `paths[i]`).
pub fn estimate_time_with_forms(
    paths: &[Path],
    forms: &[Form],
    feed_mm_min: f64,
    wait_s: f64,
    leads: &FormLeads,
    rapid_mm_min: f64,
) -> Result<TimeEstimate, String> {
    if forms.len() != paths.len() {
        return Err(format!(
            "there are {} forms for {} paths",
            forms.len(),
            paths.len()
        ));
    }
    estimate_inner(paths, Some(forms), feed_mm_min, wait_s, leads, rapid_mm_min)
}

fn estimate_inner(
    paths: &[Path],
    forms: Option<&[Form]>,
    feed_mm_min: f64,
    wait_s: f64,
    leads: &FormLeads,
    rapid_mm_min: f64,
) -> Result<TimeEstimate, String> {
    if !(feed_mm_min.is_finite() && feed_mm_min > 0.0) {
        return Err("the feed must be above 0 to estimate the time".into());
    }
    if !(rapid_mm_min.is_finite() && rapid_mm_min > 0.0) {
        return Err("the rapid speed must be above 0 to estimate the time".into());
    }
    if !(wait_s.is_finite() && wait_s >= 0.0) {
        return Err("the laser wait must not be negative to estimate the time".into());
    }
    let (mut cut_mm, mut travel_mm, mut runs) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut at = (0.0_f64, 0.0_f64);
    for k in ordered_indices(paths) {
        let path = &paths[k];
        let lead = forms.map_or(leads.general, |f| leads.for_form(f[k]));
        let (entry, exit) = lead_points(path, lead.in_mm, lead.out_mm);
        let start = entry.unwrap_or(path[0]);
        travel_mm += (start.0 - at.0).hypot(start.1 - at.1);
        if let Some(e) = entry {
            cut_mm += (path[0].0 - e.0).hypot(path[0].1 - e.1);
        }
        cut_mm += path
            .windows(2)
            .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
            .sum::<f64>();
        let last = path[path.len() - 1];
        at = last;
        if let Some(x) = exit {
            cut_mm += (x.0 - last.0).hypot(x.1 - last.1);
            at = x;
        }
        runs += 1.0;
    }
    Ok(TimeEstimate {
        cutting_s: cut_mm / feed_mm_min * 60.0,
        waiting_s: runs * wait_s,
        rapid_s: travel_mm / rapid_mm_min * 60.0,
    })
}

/// A time for a person: `45 s`, `2 min 27 s`, `1 h 2 min` (the seconds are rounded first, and the seconds are left out from an hour on).
pub fn duration_text(seconds: f64) -> String {
    let total = if seconds.is_finite() && seconds > 0.0 {
        seconds.round() as u64
    } else {
        0
    };
    let (h, m, s) = (total / 3600, total % 3600 / 60, total % 60);
    if h > 0 {
        format!("{h} h {m} min")
    } else if m > 0 {
        format!("{m} min {s} s")
    } else {
        format!("{s} s")
    }
}

/// HP-GL for a plotter or a cutter: 40 units to the millimetre, pen 1 down while a path is drawn.
pub fn hpgl(paths: &[Path]) -> String {
    let u = |v: f64| (v * 40.0).round() as i64;
    let mut s = String::from("IN;SP1;\n");
    for path in ordered(paths) {
        s.push_str(&format!("PU{},{};\nPD", u(path[0].0), u(path[0].1)));
        s.push_str(
            &path[1..]
                .iter()
                .map(|p| format!("{},{}", u(p.0), u(p.1)))
                .collect::<Vec<_>>()
                .join(","),
        );
        s.push_str(";\n");
    }
    s.push_str("PU0,0;SP0;\n");
    s
}

/// Writes `text` to a temporary file beside `file` and renames it over `file`, so that a cut or a full disk leaves the old file whole, never a half written program for the
/// laser. When anything fails the temporary file is removed and the error starts with the code `file_unwritable`. Whether a file may be replaced is for the caller to decide before.
pub fn write_atomic(file: &std::path::Path, text: &str) -> Result<(), String> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let fail = |e: std::io::Error| format!("file_unwritable: {}: {e}", file.display());
    // a name of its own, made only if it is not there: a file of the person is never written over to make room
    let (tmp, mut handle) = loop {
        let mut name = file.as_os_str().to_owned();
        let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        name.push(format!(".{}-{number}.tmp", std::process::id()));
        let tmp = std::path::PathBuf::from(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
        {
            Ok(handle) => break (tmp, handle),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(fail(e)),
        }
    };
    let written = std::io::Write::write_all(&mut handle, text.as_bytes());
    drop(handle);
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(fail(e));
    }
    std::fs::rename(&tmp, file).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        fail(e)
    })
}

/// The extensions of the layers and drills of a board: a stencil is never written over one of them.
const BOARD_FILES: [&str; 13] = [
    "gbr", "gtp", "gbp", "gtl", "gbl", "gts", "gbs", "gto", "gbo", "gko", "gm1", "drl", "xln",
];

/// Whether `file` is a file of the board that is there: it is never written over.
pub fn is_board_file(file: &std::path::Path) -> bool {
    file.exists()
        && file.extension().is_some_and(|e| {
            BOARD_FILES
                .iter()
                .any(|known| e.eq_ignore_ascii_case(known))
        })
}

/// Whether the command may write its program at `file`: a new file always, a program it made itself again, any other file only when it is asked to overwrite, and never a
/// file of the board.
pub fn may_replace(file: &std::path::Path, overwrite: bool) -> Result<(), String> {
    if is_board_file(file) {
        return Err(format!(
            "file_exists: {} is a layer or a drill file of a board; write the stencil to another file",
            file.display()
        ));
    }
    if overwrite || !file.is_file() {
        return Ok(());
    }
    let mut head = Vec::new();
    let read = std::fs::File::open(file)
        .and_then(|f| std::io::Read::read_to_end(&mut std::io::Read::take(f, 512), &mut head));
    let head = String::from_utf8_lossy(&head);
    if read.is_ok() && (head.contains("eh3d-stencilcam") || head.starts_with("IN;SP1;")) {
        return Ok(());
    }
    Err(format!(
        "file_exists: {} already exists and is not a program of eh3d-stencilcam; use --overwrite to replace it",
        file.display()
    ))
}

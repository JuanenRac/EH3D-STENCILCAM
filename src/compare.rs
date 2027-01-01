// =============================================================================
// EH3D-STENCILCAM - src/compare.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A stencil (the openings of a drawing) against the paste layer it is for (requirement `STNC-065`): which pads have no opening, which openings are on no pad or go past their
//! pad, and how much of the area of each pad is open. A pad and a polygon are compared by the box that holds them; their areas are the real ones.

use crate::openings::{json_string, paste_volume_mm3, Opening};
use crate::polygon::{area_and_perimeter, bounds, Ring};

/// The most that the tolerance of the comparison may be, in mm.
pub const MAX_TOLERANCE_MM: f64 = 5.0;
/// The default tolerance of the comparison, in mm.
pub const DEFAULT_TOLERANCE_MM: f64 = 0.05;
/// The default least part of the area of a pad that must be open, in percent.
pub const DEFAULT_MIN_OPEN_PERCENT: f64 = 40.0;
/// How many of each kind of difference are written one by one before the rest are counted.
const MAX_LINES: usize = 20;

/// A pad or an opening: the box that holds it and its real area.
#[derive(Debug, Clone, Copy)]
struct Item {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    area: f64,
}

impl Item {
    fn centre(&self) -> (f64, f64) {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }
}

fn items(openings: &[Opening], rings: &[Ring]) -> Vec<Item> {
    let mut out: Vec<Item> = openings
        .iter()
        .map(|o| Item {
            x0: o.x - o.w / 2.0,
            y0: o.y - o.h / 2.0,
            x1: o.x + o.w / 2.0,
            y1: o.y + o.h / 2.0,
            // a sheet of 1 mm: the volume is the area
            area: paste_volume_mm3(o, 1.0),
        })
        .collect();
    out.extend(rings.iter().map(|r| {
        let (x0, y0, x1, y1) = bounds(r);
        Item {
            x0,
            y0,
            x1,
            y1,
            area: area_and_perimeter(r).0,
        }
    }));
    out
}

/// What the comparison found. Pads and openings are numbered from 1, the polygons after the rest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Compared {
    pub pads: usize,
    pub openings: usize,
    /// The pads with no opening on them, with the centre of each.
    pub missing: Vec<(usize, f64, f64)>,
    /// The openings on no pad, with the centre of each.
    pub extra: Vec<(usize, f64, f64)>,
    /// The openings that go past their pad by more than the tolerance, with that distance in mm.
    pub outside: Vec<(usize, f64)>,
    /// The open part of the area of all the pads, in percent.
    pub coverage_percent: Option<f64>,
    /// The pad with the smallest open part, of those with an opening, and that part in percent.
    pub smallest: Option<(usize, f64)>,
    /// The pad with the largest open part and that part in percent.
    pub largest: Option<(usize, f64)>,
}

impl Compared {
    /// Whether the stencil has an opening for every pad and none that is out of place.
    pub fn same_places(&self) -> bool {
        self.missing.is_empty() && self.extra.is_empty() && self.outside.is_empty()
    }

    /// The pad that is opened the least, when that is under `percent` of its area: its number and the part that is open.
    pub fn too_closed(&self, percent: f64) -> Option<(usize, f64)> {
        self.smallest.filter(|(_, open)| *open < percent)
    }
}

/// Compares the openings of a stencil with the pads of the paste layer. An opening belongs to the smallest pad whose box holds its centre.
pub fn compare(
    pads: &[Opening],
    pad_rings: &[Ring],
    openings: &[Opening],
    rings: &[Ring],
    tolerance_mm: f64,
) -> Result<Compared, String> {
    if !(tolerance_mm.is_finite() && (0.0..=MAX_TOLERANCE_MM).contains(&tolerance_mm)) {
        return Err(format!(
            "compare_tolerance_mm is {tolerance_mm}: it must be from 0 to {MAX_TOLERANCE_MM}"
        ));
    }
    let pads = items(pads, pad_rings);
    let holes = items(openings, rings);
    let mut order: Vec<usize> = (0..pads.len()).collect();
    order.sort_by(|&a, &b| pads[a].x0.total_cmp(&pads[b].x0).then(a.cmp(&b)));
    let widest = pads.iter().map(|p| p.x1 - p.x0).fold(0.0, f64::max);
    let mut open = vec![None::<f64>; pads.len()];
    let mut found = Compared {
        pads: pads.len(),
        openings: holes.len(),
        ..Compared::default()
    };
    for (n, hole) in holes.iter().enumerate() {
        let (cx, cy) = hole.centre();
        let from = order.partition_point(|&i| pads[i].x0 < cx - widest - 1e-9);
        let pad = order[from..]
            .iter()
            .copied()
            .take_while(|&i| pads[i].x0 <= cx + 1e-9)
            .filter(|&i| {
                let p = &pads[i];
                cx <= p.x1 + 1e-9 && cy >= p.y0 - 1e-9 && cy <= p.y1 + 1e-9
            })
            .min_by(|&a, &b| pads[a].area.total_cmp(&pads[b].area).then(a.cmp(&b)));
        let Some(i) = pad else {
            found.extra.push((n + 1, cx, cy));
            continue;
        };
        *open[i].get_or_insert(0.0) += hole.area;
        let p = &pads[i];
        let past = (p.x0 - hole.x0)
            .max(p.y0 - hole.y0)
            .max(hole.x1 - p.x1)
            .max(hole.y1 - p.y1);
        if past > tolerance_mm + 1e-9 {
            found.outside.push((n + 1, past));
        }
    }
    let (mut total, mut opened) = (0.0, 0.0);
    for (i, (pad, open)) in pads.iter().zip(&open).enumerate() {
        total += pad.area;
        let Some(area) = *open else {
            let (x, y) = pad.centre();
            found.missing.push((i + 1, x, y));
            continue;
        };
        opened += area;
        let percent = area / pad.area * 100.0;
        if found.smallest.is_none_or(|(_, v)| percent < v) {
            found.smallest = Some((i + 1, percent));
        }
        if found.largest.is_none_or(|(_, v)| percent > v) {
            found.largest = Some((i + 1, percent));
        }
    }
    found.coverage_percent = (total > 0.0).then(|| opened / total * 100.0);
    Ok(found)
}

fn listed(out: &mut Vec<String>, lines: impl ExactSizeIterator<Item = String>) {
    let all = lines.len();
    out.extend(lines.take(MAX_LINES));
    if all > MAX_LINES {
        out.push(format!("{} more like the one above", all - MAX_LINES));
    }
}

/// The report as lines of text.
pub fn report(c: &Compared) -> Vec<String> {
    let mut out = vec![format!(
        "{} pads in the paste layer, {} openings in the stencil",
        c.pads, c.openings
    )];
    if let (Some(all), Some((low, low_v)), Some((high, high_v))) =
        (c.coverage_percent, c.smallest, c.largest)
    {
        out.push(format!(
            "open part of the area of the pads {all:.1} % (smallest {low_v:.1} % on pad {low}, largest {high_v:.1} % on pad {high})"
        ));
    }
    listed(
        &mut out,
        c.missing
            .iter()
            .map(|(n, x, y)| format!("pad {n} at ({x:.3}, {y:.3}) has no opening")),
    );
    listed(
        &mut out,
        c.extra
            .iter()
            .map(|(n, x, y)| format!("opening {n} at ({x:.3}, {y:.3}) is on no pad")),
    );
    listed(
        &mut out,
        c.outside
            .iter()
            .map(|(n, past)| format!("opening {n} goes {past:.3} mm past its pad")),
    );
    out
}

/// The same as one JSON object; `not_checked` is what could not be looked at in either file.
pub fn json(c: &Compared, not_checked: &[String]) -> String {
    let number = |v: Option<f64>| match v {
        Some(v) if v.is_finite() => format!("{v}"),
        _ => "null".to_string(),
    };
    let numbers = |v: Vec<usize>| v.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
    let unchecked: Vec<String> = not_checked.iter().map(|s| json_string(s)).collect();
    format!(
        "{{\"pads\":{},\"openings\":{},\"coverage_percent\":{},\"min_coverage_percent\":{},\"max_coverage_percent\":{},\"missing\":[{}],\"extra\":[{}],\"outside\":[{}],\"not_checked\":[{}]}}",
        c.pads,
        c.openings,
        number(c.coverage_percent),
        number(c.smallest.map(|s| s.1)),
        number(c.largest.map(|s| s.1)),
        numbers(c.missing.iter().map(|m| m.0).collect()),
        numbers(c.extra.iter().map(|m| m.0).collect()),
        numbers(c.outside.iter().map(|m| m.0).collect()),
        unchecked.join(",")
    )
}

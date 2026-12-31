// =============================================================================
// EH3D-STENCILCAM - src/openings.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The openings of the stencil: one for every pad that the paste layer flashes.

use crate::profile::Profile;
use crate::unite::{rounded_radius, unite, Pad};
use eh3d_gerberviewer::compose::{self, Compose};
use eh3d_gerberviewer::scene::{self, Shape};
use eh3d_parser_gerber::GerberFile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Rectangle,
    Round,
    Obround,
    /// A rectangle whose pad has round corners of its own; the radius is in millionths of a millimetre (see [`Form::rounded`]).
    Rounded {
        radius_nm: u64,
    },
}

impl Form {
    /// The form of a rectangle with corners of `radius_mm` of its own.
    pub fn rounded(radius_mm: f64) -> Form {
        Form::Rounded {
            radius_nm: (radius_mm.max(0.0) * 1e6).round() as u64,
        }
    }

    /// The radius of the corners the pad has of its own, in mm; 0 for every other form.
    pub fn pad_radius_mm(self) -> f64 {
        match self {
            Form::Rounded { radius_nm } => radius_nm as f64 / 1e6,
            _ => 0.0,
        }
    }
}

/// An opening centred at `(x, y)`, `w` wide and `h` high, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub form: Form,
}

/// The openings of a paste layer and what could not be turned into one (with the reason, once each). The shapes come from the same conversion of apertures that the Gerber viewer
/// of the suite uses: a circle, a rectangle or an obround pad is an opening, a track along an axis and a region that is a rectangle are too (see [`from_gerber_rules`]), and anything that could not become one is a note with its reason.
pub fn from_gerber(file: &GerberFile) -> (Vec<Opening>, Vec<String>) {
    from_gerber_with(file, scene::DEFAULT_ARC_TOLERANCE_MM)
}

/// The same, with the largest distance, in mm, between an arc and the polygon drawn for it.
pub fn from_gerber_with(file: &GerberFile, arc_tolerance_mm: f64) -> (Vec<Opening>, Vec<String>) {
    let shaped = from_gerber_rules(file, arc_tolerance_mm, &ShapeRules::default());
    (shaped.openings, shaped.notes)
}

/// How the shapes that are not flashed pads become openings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeRules {
    /// A region (a pad drawn as an outline, such as a macro pad with rounded corners) that fills its enclosing rectangle by at least 100 minus this percent is opened as that
    /// rectangle. 0 opens only a region that is exactly a rectangle.
    pub region_fit_percent: f64,
    /// Whether the shapes of one flash of a macro aperture are joined into one opening before the openings are made (yes by default). Without it every shape is an opening of
    /// its own, and each is reduced by itself.
    pub unite_flash_shapes: bool,
    /// How the layer is turned into shapes before the openings are made: step and repeat, clear polarity, block apertures and apertures that are not one solid shape.
    pub compose: Compose,
    /// Whether a region that is not a rectangle and a track at an angle become openings that follow their outline (see `crate::polygon`) instead of a note. The plain rules of the
    /// library leave it off, so that a caller that reads only `openings` does not lose a polygon without a word; the settings of the program (`polygon_openings`) turn it on by
    /// default. A polygon is cut as drawn, with sharp corners, and its ratios of the paste are measured with its area and its edge (see `crate::polygon::ratios`).
    pub polygon_openings: bool,
}

/// The most that `region_fit_percent` may be.
pub const MAX_REGION_FIT_PERCENT: f64 = 20.0;

impl Default for ShapeRules {
    fn default() -> Self {
        ShapeRules {
            region_fit_percent: 0.0,
            unite_flash_shapes: true,
            compose: Compose::default(),
            polygon_openings: false,
        }
    }
}

impl ShapeRules {
    pub fn validate(&self) -> Result<(), String> {
        if self.region_fit_percent.is_finite()
            && (0.0..=MAX_REGION_FIT_PERCENT).contains(&self.region_fit_percent)
        {
            Ok(())
        } else {
            Err(format!(
                "region_fit_percent is {}: it must be from 0 to {MAX_REGION_FIT_PERCENT}",
                self.region_fit_percent
            ))
        }
    }
}

/// What a paste layer gives: the openings, what could not become one (each with its reason, and the stencil would be incomplete) and what was approximated on purpose (the stencil is
/// complete, but a shape was changed, and the person is told).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shaped {
    pub openings: Vec<Opening>,
    /// The outlines of the openings that follow a polygon or a track at an angle (only with `polygon_openings`).
    pub polygons: Vec<crate::polygon::Ring>,
    pub notes: Vec<String>,
    pub approximated: Vec<String>,
}

/// What the reason of a track at an angle says, so that the rules that open polygons know it.
const ANGLED_TRACK: &str = "a track at an angle";
/// What the reason of a region that is not a rectangle says, so that the rules that open polygons know it.
const NOT_A_RECTANGLE: &str = "is not a rectangle (it fills";

/// The distance, in mm, under which two coordinates are the same line.
const AXIS_EPS_MM: f64 = 1e-6;
/// How many reasons are written one by one before the rest are counted.
const MAX_REASONS: usize = 5;

fn image_note(lang: &str) -> &'static str {
    match lang {
        "es" => "los parámetros de imagen del archivo (OF, SF, MI, IR, AS) no se aplican con compose_layers = no",
        "de" => "die Bildparameter der Datei (OF, SF, MI, IR, AS) werden mit compose_layers = no nicht angewendet",
        "fr" => "les paramètres d'image du fichier (OF, SF, MI, IR, AS) ne sont pas appliqués avec compose_layers = no",
        "it" => "i parametri di immagine del file (OF, SF, MI, IR, AS) non sono applicati con compose_layers = no",
        "ja" => "compose_layers = no ではファイルのイメージパラメーター (OF, SF, MI, IR, AS) は適用されません",
        "zh" => "compose_layers = no 时不应用文件的图像参数（OF、SF、MI、IR、AS）",
        "pt" => "os parâmetros de imagem do ficheiro (OF, SF, MI, IR, AS) não são aplicados com compose_layers = no",
        _ => "the image parameters of the file (OF, SF, MI, IR, AS) are not applied with compose_layers = no",
    }
}

fn stroke_opening(x0: f64, y0: f64, x1: f64, y1: f64, w: f64) -> Result<Opening, String> {
    if ![x0, y0, x1, y1, w].iter().all(|v| v.is_finite()) || w <= 0.0 {
        return Err("a track with no usable width or place".into());
    }
    let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs());
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    if dx <= AXIS_EPS_MM && dy <= AXIS_EPS_MM {
        Ok(Opening {
            x: cx,
            y: cy,
            w,
            h: w,
            form: Form::Round,
        })
    } else if dy <= AXIS_EPS_MM {
        Ok(Opening {
            x: cx,
            y: cy,
            w: dx + w,
            h: w,
            form: Form::Obround,
        })
    } else if dx <= AXIS_EPS_MM {
        Ok(Opening {
            x: cx,
            y: cy,
            w,
            h: dy + w,
            form: Form::Obround,
        })
    } else {
        Err(format!("a track at an angle, from ({x0:.3}, {y0:.3}) to ({x1:.3}, {y1:.3}), cannot be an opening: only tracks along the axes can; polygon_openings opens it along its outline"))
    }
}

/// Whether an outline passes twice by a corner that is not the one before or after it: a hole joined to its outline by a slit of no width, or an outline that touches itself.
fn touches_itself(v: &[(f64, f64)]) -> bool {
    let key = |i: usize| (v[i].0.to_bits(), v[i].1.to_bits(), i);
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by_key(|&i| key(i));
    order.windows(2).any(|w| {
        let (i, j) = (w[0], w[1]);
        v[i] == v[j] && j - i > 1 && !(i == 0 && j == v.len() - 1)
    })
}

/// A region as an opening: the rectangle it is, the rounded rectangle of a joined pad (`pads`), or (when the rules allow it) the enclosing rectangle of a region that nearly fills it;
/// the second value says that it was approximated.
fn region_opening(
    pts: &[(f64, f64)],
    rules: &ShapeRules,
    pads: &[Pad],
) -> Result<(Opening, bool), String> {
    if pts.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err("a region with a corner that is not a number".into());
    }
    let mut v: Vec<(f64, f64)> = pts.to_vec();
    if v.len() > 1 && v[0] == v[v.len() - 1] {
        v.pop();
    }
    if v.len() < 3 {
        return Err("a region with fewer than three corners".into());
    }
    let (mut x_min, mut x_max, mut y_min, mut y_max) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for p in &v {
        x_min = x_min.min(p.0);
        x_max = x_max.max(p.0);
        y_min = y_min.min(p.1);
        y_max = y_max.max(p.1);
    }
    let (bw, bh) = (x_max - x_min, y_max - y_min);
    if bw <= AXIS_EPS_MM || bh <= AXIS_EPS_MM {
        return Err("a region with no area".into());
    }
    let area = (0..v.len())
        .map(|i| {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        .abs()
        / 2.0;
    let rect = Opening {
        x: (x_min + x_max) / 2.0,
        y: (y_min + y_max) / 2.0,
        w: bw,
        h: bh,
        form: Form::Rectangle,
    };
    // the rectangle round a region with a hole would cut the sheet where the paste layer has no paste: no fit allows it
    if touches_itself(&v) {
        return Err(format!(
            "a region at ({:.3}, {:.3}) has a hole or touches itself, so it cannot become an opening",
            rect.x, rect.y
        ));
    }
    let axis_aligned = (0..v.len()).all(|i| {
        let (a, b) = (v[i], v[(i + 1) % v.len()]);
        (a.0 - b.0).abs() <= AXIS_EPS_MM || (a.1 - b.1).abs() <= AXIS_EPS_MM
    });
    let fill = area / (bw * bh) * 100.0;
    if v.len() == 4 && axis_aligned && fill >= 100.0 - 1e-6 {
        return Ok((rect, false));
    }
    if let Some(r) = rounded_radius(&v, pads) {
        let form = if r < bw.min(bh) / 2.0 - 0.001 {
            Form::rounded(r)
        } else if (bw - bh).abs() <= 0.001 {
            Form::Round
        } else {
            Form::Obround
        };
        return Ok((Opening { form, ..rect }, false));
    }
    if rules.region_fit_percent > 0.0 && fill >= 100.0 - rules.region_fit_percent {
        return Ok((rect, true));
    }
    Err(format!(
        "a region of {} corners at ({:.3}, {:.3}) is not a rectangle (it fills {:.1} % of its enclosing rectangle); region_fit_percent opens one that fills nearly all of it",
        v.len(),
        rect.x,
        rect.y,
        fill
    ))
}

/// Whether the layer could not be composed as the file says, so that an opening would be cut larger than its pad. "Write anyway" does not lift this.
pub fn cut_larger(notes: &[String]) -> bool {
    notes.iter().any(|n| n == "clear polarity is drawn as dark")
}

/// The same as [`from_gerber_with`] with the rules for the shapes that are not flashed pads: a track along an axis is an obround opening (a round one when it is a point), a region that
/// is a rectangle is a rectangular one, and a region that nearly fills its enclosing rectangle may be one when `rules` say so. Every other track or region is a note with its reason.
/// With `unite_flash_shapes` the shapes of one flash of a macro are joined first, so that a pad drawn by several of them is one opening.
pub fn from_gerber_rules(file: &GerberFile, arc_tolerance_mm: f64, rules: &ShapeRules) -> Shaped {
    let options = scene::SceneOptions { arc_tolerance_mm };
    let united = if rules.unite_flash_shapes {
        unite(file, crate::layer::language())
    } else {
        Default::default()
    };
    let scene = compose::gerber_scene(
        united.file.as_ref().unwrap_or(file),
        &options,
        &rules.compose,
    );
    let (mut out, mut notes) = (Vec::new(), scene.notes.clone());
    notes.extend(united.notes.iter().take(MAX_REASONS).cloned());
    // the plain drawing passes over the parameters of the whole image without a word: every opening would be in another place
    if !rules.compose.enabled && !file.image.is_identity() {
        notes.push(image_note(crate::layer::language()).to_string());
    }
    let (mut reasons, mut approximated) = (Vec::new(), 0usize);
    let mut polygons = Vec::new();
    for shape in &scene.shapes {
        match *shape {
            Shape::Disc { x, y, r } => out.push(Opening {
                x,
                y,
                w: r * 2.0,
                h: r * 2.0,
                form: Form::Round,
            }),
            Shape::Rect { x, y, w, h } => out.push(Opening {
                x,
                y,
                w,
                h,
                form: Form::Rectangle,
            }),
            Shape::Obround { x, y, w, h } => out.push(Opening {
                x,
                y,
                w,
                h,
                form: Form::Obround,
            }),
            Shape::Stroke { x0, y0, x1, y1, w } => match stroke_opening(x0, y0, x1, y1, w) {
                Ok(o) => out.push(o),
                Err(why) if rules.polygon_openings && why.contains(ANGLED_TRACK) => {
                    match crate::polygon::track_ring((x0, y0), (x1, y1), w, arc_tolerance_mm) {
                        Ok(ring) => polygons.push(ring),
                        Err(why) => reasons.push(why),
                    }
                }
                Err(why) => reasons.push(why),
            },
            Shape::Region { ref pts } => match region_opening(pts, rules, &united.pads) {
                Ok((o, approx)) => {
                    approximated += usize::from(approx);
                    out.push(o);
                }
                Err(why) if rules.polygon_openings && why.contains(NOT_A_RECTANGLE) => {
                    match crate::polygon::region_ring(pts) {
                        Ok(ring) => polygons.push(ring),
                        Err(why) => reasons.push(why),
                    }
                }
                Err(why) => reasons.push(why),
            },
        }
    }
    if united.notes.len() > MAX_REASONS {
        notes.push(format!(
            "{} more pads of the paste layer cannot be joined",
            united.notes.len() - MAX_REASONS
        ));
    }
    let total = reasons.len();
    notes.extend(reasons.into_iter().take(MAX_REASONS));
    if total > MAX_REASONS {
        notes.push(format!(
            "{} more tracks or regions of the paste layer cannot become openings",
            total - MAX_REASONS
        ));
    }
    let approximated = if approximated > 0 {
        vec![format!(
            "{approximated} region(s) were opened as their enclosing rectangle (region_fit_percent {})",
            rules.region_fit_percent
        )]
    } else {
        Vec::new()
    };
    out.retain(|o| o.w > 0.0 && o.h > 0.0);
    Shaped {
        openings: out,
        polygons,
        notes,
        approximated,
    }
}

/// The form after the sides are scaled by `scale` and then moved inwards by `inset_mm`: round corners of the pad follow them.
fn inset(form: Form, scale: f64, inset_mm: f64) -> Form {
    match form {
        Form::Rounded { .. } => Form::rounded(form.pad_radius_mm() * scale - inset_mm),
        other => other,
    }
}

/// The opening that the paste will see: the pad made smaller by `shrink_percent` of each side and then by `reduction_mm` on each side.
pub fn shrunk(o: &Opening, p: &Profile) -> Result<Opening, String> {
    p.validate()?;
    let f = 1.0 - p.shrink_percent / 100.0;
    let (w, h) = (
        o.w * f - 2.0 * p.reduction_mm,
        o.h * f - 2.0 * p.reduction_mm,
    );
    if w <= 0.0 || h <= 0.0 {
        return Err(format!("the opening of {:.3} x {:.3} mm at ({:.3}, {:.3}) is gone after the reduction of {} mm on each side", o.w, o.h, o.x, o.y, p.reduction_mm));
    }
    let form = inset(o.form, f, p.reduction_mm);
    Ok(Opening { w, h, form, ..*o })
}

/// The line the laser has to follow: the shrunk opening reduced by the kerf (the beam removes half a kerf on each side of the line, so the hole comes out the size that was asked).
pub fn adjusted(o: &Opening, p: &Profile) -> Result<Opening, String> {
    let s = shrunk(o, p)?;
    let (w, h) = (s.w - p.kerf_mm, s.h - p.kerf_mm);
    if w <= 0.0 || h <= 0.0 {
        return Err(format!("the opening of {:.3} x {:.3} mm at ({:.3}, {:.3}) is gone after the shrink and the kerf", o.w, o.h, o.x, o.y));
    }
    let form = inset(s.form, 1.0, p.kerf_mm / 2.0);
    Ok(Opening { w, h, form, ..s })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ratios {
    /// The smaller side of the opening over the thickness of the sheet: 1.5 or more lets the paste leave the opening.
    pub aspect: f64,
    /// The area of the opening over the area of its walls: 0.66 or more.
    pub area: f64,
}

pub const MIN_ASPECT: f64 = 1.5;
pub const MIN_AREA: f64 = 0.66;
/// The range of the aspect ratio limit and of the area ratio limit that may be asked for.
pub const ASPECT_LIMIT_RANGE: (f64, f64) = (0.5, 10.0);
pub const AREA_LIMIT_RANGE: (f64, f64) = (0.1, 2.0);

/// The two limits under which an opening does not release the paste.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub min_aspect: f64,
    pub min_area: f64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            min_aspect: MIN_ASPECT,
            min_area: MIN_AREA,
        }
    }
}

impl Limits {
    pub fn validate(&self) -> Result<(), String> {
        let range = |name: &str, v: f64, (lo, hi): (f64, f64)| {
            if v.is_finite() && v >= lo && v <= hi {
                Ok(())
            } else {
                Err(format!("{name} is {v}: it must be from {lo} to {hi}"))
            }
        };
        range("min_aspect", self.min_aspect, ASPECT_LIMIT_RANGE)?;
        range("min_area", self.min_area, AREA_LIMIT_RANGE)
    }
}

/// The thickest sheet, in mm, for which the opening still meets both limits: its smaller side over the aspect limit, and the area ratio of the form over the area limit.
pub fn max_thickness_mm(o: &Opening, limits: &Limits) -> f64 {
    let by_aspect = o.w.min(o.h) / limits.min_aspect;
    // area ratio = opening area / (perimeter x thickness)
    let (area, perimeter) = area_and_perimeter(o);
    by_aspect.min(area / (perimeter * limits.min_area))
}

/// The area of an opening and the length of its edge. An obround one is a rectangle with two half circles for ends.
fn area_and_perimeter(o: &Opening) -> (f64, f64) {
    use std::f64::consts::PI;
    match o.form {
        Form::Round => (PI * (o.w / 2.0) * (o.w / 2.0), PI * o.w),
        Form::Rounded { .. } | Form::Obround => {
            let r = if o.form == Form::Obround {
                o.w.min(o.h) / 2.0
            } else {
                o.form.pad_radius_mm().min(o.w.min(o.h) / 2.0)
            };
            (
                o.w * o.h - (4.0 - PI) * r * r,
                2.0 * (o.w + o.h) - (8.0 - 2.0 * PI) * r,
            )
        }
        Form::Rectangle => (o.w * o.h, 2.0 * (o.w + o.h)),
    }
}

/// The two ratios of an opening for a sheet of `thickness_mm`, computed on the size that the paste will see (the opening as it is cut).
pub fn ratios(o: &Opening, thickness_mm: f64) -> Result<Ratios, String> {
    if !(thickness_mm.is_finite() && thickness_mm > 0.0) {
        return Err(format!(
            "thickness_mm is {thickness_mm}: it must be more than 0"
        ));
    }
    let (opening_area, perimeter) = area_and_perimeter(o);
    Ok(Ratios {
        aspect: o.w.min(o.h) / thickness_mm,
        area: opening_area / (perimeter * thickness_mm),
    })
}

/// The openings whose ratios are below the limits, with the reason.
pub fn weak(openings: &[Opening], thickness_mm: f64) -> Result<Vec<(usize, String)>, String> {
    weak_with(openings, thickness_mm, &Limits::default())
}

/// The same with the limits given: each reason names the ratio, its limit and the thickest sheet for which the opening would do.
pub fn weak_with(
    openings: &[Opening],
    thickness_mm: f64,
    limits: &Limits,
) -> Result<Vec<(usize, String)>, String> {
    limits.validate()?;
    let mut out = Vec::new();
    for (i, o) in openings.iter().enumerate() {
        let r = ratios(o, thickness_mm)?;
        let (name, value, limit) = if r.aspect < limits.min_aspect {
            ("aspect", r.aspect, limits.min_aspect)
        } else if r.area < limits.min_area {
            ("area", r.area, limits.min_area)
        } else {
            continue;
        };
        out.push((i, format!("opening {} ({:.3} x {:.3} mm at ({:.3}, {:.3})): {name} ratio {value:.2} is below {limit}; the paste will stay in it (a sheet up to {:.3} mm thick would do)", i + 1, o.w, o.h, o.x, o.y, max_thickness_mm(o, limits))));
    }
    Ok(out)
}

/// Mirrors the openings about the vertical line through the middle of the layer (a stencil for the bottom side is seen from the other face).
pub fn mirrored(openings: &[Opening]) -> Vec<Opening> {
    if openings.is_empty() {
        return Vec::new();
    }
    let min = openings
        .iter()
        .map(|o| o.x - o.w / 2.0)
        .fold(f64::INFINITY, f64::min);
    let max = openings
        .iter()
        .map(|o| o.x + o.w / 2.0)
        .fold(f64::NEG_INFINITY, f64::max);
    openings
        .iter()
        .map(|o| Opening {
            x: min + max - o.x,
            ..*o
        })
        .collect()
}

/// The openings with the ones that repeat another left out: two openings of the same form, size and place (to within `tolerance_mm`) are one hole, and cutting it twice would burn the
/// edge of the stencil. The first of each is kept, in its place; the second value is how many were left out.
pub fn deduplicated(openings: &[Opening], tolerance_mm: f64) -> (Vec<Opening>, usize) {
    let tol = if tolerance_mm.is_finite() && tolerance_mm > 0.0 {
        tolerance_mm
    } else {
        0.0
    };
    let same = |a: &Opening, b: &Opening| {
        a.form == b.form
            && (a.x - b.x).abs() <= tol
            && (a.y - b.y).abs() <= tol
            && (a.w - b.w).abs() <= tol
            && (a.h - b.h).abs() <= tol
    };
    // sorted by x, an opening is compared only with the ones whose x lies within the tolerance
    let mut order: Vec<usize> = (0..openings.len()).collect();
    order.sort_by(|&a, &b| openings[a].x.total_cmp(&openings[b].x).then(a.cmp(&b)));
    let mut drop = vec![false; openings.len()];
    for (k, &i) in order.iter().enumerate() {
        if drop[i] {
            continue;
        }
        for &j in &order[k + 1..] {
            if openings[j].x - openings[i].x > tol {
                break;
            }
            if !drop[j] && same(&openings[i], &openings[j]) {
                // the one that came first in the layer stays
                if j < i {
                    drop[i] = true;
                    break;
                }
                drop[j] = true;
            }
        }
    }
    let kept: Vec<Opening> = openings
        .iter()
        .zip(&drop)
        .filter(|(_, d)| !**d)
        .map(|(o, _)| *o)
        .collect();
    let removed = openings.len() - kept.len();
    (kept, removed)
}

/// The least distance, in mm, between the edges of two openings, as their enclosing rectangles see it (two round ones, by their circles); 0 or less when they touch or overlap.
pub fn gap(a: &Opening, b: &Opening) -> f64 {
    if a.form == Form::Round && b.form == Form::Round {
        return (a.x - b.x).hypot(a.y - b.y) - (a.w + b.w) / 2.0;
    }
    let dx = (a.x - b.x).abs() - (a.w + b.w) / 2.0;
    let dy = (a.y - b.y).abs() - (a.h + b.h) / 2.0;
    if dx <= 0.0 && dy <= 0.0 {
        dx.max(dy)
    } else {
        dx.max(0.0).hypot(dy.max(0.0))
    }
}

/// Two openings whose web (the sheet that stays between them) is narrower than the limit, by their numbers (from 1) and the width of the web.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NarrowWeb {
    pub first: usize,
    pub second: usize,
    pub web_mm: f64,
}

/// The pairs of openings whose web is narrower than `min_web_mm` (a negative web is two openings that overlap). 0 or less finds none, because every web is at least that wide.
/// The openings are the ones as they are cut. The pairs come in the order of the first opening, then the second.
pub fn narrow_webs(openings: &[Opening], min_web_mm: f64) -> Vec<NarrowWeb> {
    if !(min_web_mm.is_finite() && min_web_mm > 0.0) {
        return Vec::new();
    }
    let mut order: Vec<usize> = (0..openings.len()).collect();
    order.sort_by(|&a, &b| {
        (openings[a].x - openings[a].w / 2.0)
            .total_cmp(&(openings[b].x - openings[b].w / 2.0))
            .then(a.cmp(&b))
    });
    let mut out = Vec::new();
    for (k, &i) in order.iter().enumerate() {
        let right = openings[i].x + openings[i].w / 2.0 + min_web_mm;
        for &j in &order[k + 1..] {
            if openings[j].x - openings[j].w / 2.0 > right {
                break;
            }
            let web = gap(&openings[i], &openings[j]);
            if web < min_web_mm {
                let (first, second) = (i.min(j), i.max(j));
                out.push(NarrowWeb {
                    first: first + 1,
                    second: second + 1,
                    web_mm: web,
                });
            }
        }
    }
    out.sort_by(|a, b| a.first.cmp(&b.first).then(a.second.cmp(&b.second)));
    out
}

/// The paste an opening holds when the sheet is `thickness_mm` thick, in cubic millimetres (the area of the opening as it is cut, times the thickness).
pub fn paste_volume_mm3(o: &Opening, thickness_mm: f64) -> f64 {
    area_and_perimeter(o).0 * thickness_mm
}

/// What a stencil needs in a sentence of numbers: how many openings of each form (a rectangle with round corners counts as a rectangle), and the paste (in microlitres,
/// 1 mm3 = 1 uL) all of them hold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub round: usize,
    pub rectangle: usize,
    pub obround: usize,
    pub paste_ul: f64,
}

pub fn summary(openings: &[Opening], thickness_mm: f64) -> Summary {
    let count = |f: Form| openings.iter().filter(|o| o.form == f).count();
    Summary {
        round: count(Form::Round),
        rectangle: openings
            .iter()
            .filter(|o| matches!(o.form, Form::Rectangle | Form::Rounded { .. }))
            .count(),
        obround: count(Form::Obround),
        paste_ul: openings
            .iter()
            .map(|o| paste_volume_mm3(o, thickness_mm))
            .sum(),
    }
}

/// A text as a JSON string, with its quotes: the quote, the backslash and the control characters are escaped.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_number(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

/// What `check --json` prints: one JSON object with the number of openings by form, the paste they hold, the smallest ratios, the openings that will not release the paste, the
/// narrow webs and how many duplicate openings were left out. `shown` are the openings as the paste sees them (shrunk); the ratios are not given (`null`) when there are none.
pub fn check_json(
    shown: &[Opening],
    thickness_mm: f64,
    shrink_percent: f64,
    weak: &[(usize, String)],
    webs: &[NarrowWeb],
    duplicates_removed: usize,
) -> Result<String, String> {
    check_json_with_polygons(
        shown,
        &[],
        thickness_mm,
        shrink_percent,
        weak,
        &[],
        webs,
        duplicates_removed,
    )
}

/// The same with the polygons (as the paste sees them, see [`crate::polygon::shown`]): their ratios count for the smallest ones, their paste is added to `paste_ul`, and the object
/// carries `polygons` (how many) and `weak_polygons` (their numbers, after those of the openings, with the reason) before `duplicates_removed`. With no polygon the object is the one
/// of [`check_json`].
#[allow(clippy::too_many_arguments)]
pub fn check_json_with_polygons(
    shown: &[Opening],
    polygons: &[crate::polygon::Ring],
    thickness_mm: f64,
    shrink_percent: f64,
    weak: &[(usize, String)],
    weak_polygons: &[(usize, String)],
    webs: &[NarrowWeb],
    duplicates_removed: usize,
) -> Result<String, String> {
    let mut all = shown
        .iter()
        .map(|o| ratios(o, thickness_mm))
        .collect::<Result<Vec<_>, _>>()?;
    for ring in polygons {
        all.push(crate::polygon::ratios(ring, thickness_mm)?);
    }
    let min_aspect = all.iter().map(|r| r.aspect).reduce(f64::min);
    let min_area = all.iter().map(|r| r.area).reduce(f64::min);
    let s = summary(shown, thickness_mm);
    let paste_ul = s.paste_ul + crate::polygon::paste_ul(polygons, thickness_mm);
    let opt = |v: Option<f64>| v.map_or_else(|| "null".to_string(), json_number);
    let weak_items: Vec<String> = weak
        .iter()
        .map(|(i, m)| format!("{{\"opening\":{},\"message\":{}}}", i + 1, json_string(m)))
        .collect();
    let web_items: Vec<String> = webs
        .iter()
        .map(|w| {
            format!(
                "{{\"first\":{},\"second\":{},\"web_mm\":{}}}",
                w.first,
                w.second,
                json_number(w.web_mm)
            )
        })
        .collect();
    let polygon_part = if polygons.is_empty() {
        String::new()
    } else {
        let items: Vec<String> = weak_polygons
            .iter()
            .map(|(i, m)| {
                format!(
                    "{{\"polygon\":{},\"message\":{}}}",
                    shown.len() + i + 1,
                    json_string(m)
                )
            })
            .collect();
        format!(
            ",\"polygons\":{},\"weak_polygons\":[{}]",
            polygons.len(),
            items.join(",")
        )
    };
    Ok(format!(
        "{{\"openings\":{},\"round\":{},\"rectangle\":{},\"obround\":{},\"paste_ul\":{},\"thickness_mm\":{},\"shrink_percent\":{},\"min_aspect\":{},\"min_area\":{},\"weak\":[{}],\"narrow_webs\":[{}]{},\"duplicates_removed\":{}}}",
        shown.len(),
        s.round,
        s.rectangle,
        s.obround,
        json_number(paste_ul),
        json_number(thickness_mm),
        json_number(shrink_percent),
        opt(min_aspect),
        opt(min_area),
        weak_items.join(","),
        web_items.join(","),
        polygon_part,
        duplicates_removed
    ))
}

// =============================================================================
// EH3D-STENCILCAM - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The settings file of the project, `stencil.cfg`: `key = value`, one per line, `#` starts a comment. Its keys are `lead_in_mm` and `lead_out_mm` (the straight lead-in
//! and lead-out of every cut) `laser_wait_s` (the wait after the laser is switched on) and `rapid_mm_min` (the speed of the moves with the laser off, to estimate the time; 0: no estimate). The command line takes the same settings as options (`--lead-in`, `--lead-out`,
//! `--laser-wait`, `--rapid`), which win over the file. `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm` and `lead_out_rect_mm` (`--lead-in-round`, `--lead-out-round`, `--lead-in-rect`, `--lead-out-rect`) give the
//! leads of the round and of the rectangular openings; one that is not given is the lead-in or the lead-out of every other opening. `feed_mm_min` (`--feed`, the speed of the cut), `smax`
//! (`--smax`, the top of the laser power scale) and `passes` (`--passes`, how many times every contour is cut, for a thick material) complete the cut; their defaults are the conservative ones
//! (600 mm/min, 1000 and one pass). `min_aspect` and `min_area` (`--min-aspect`, `--min-area`) are the ratio limits under which an opening is said not to release the paste and `region_fit_percent` (`--region-fit`) lets a region that nearly fills its enclosing rectangle be opened as that rectangle. `unite_flash_shapes` (yes by default) joins the shapes of one flash of a macro into one opening. `polygon_openings` (yes by default; `--polygons` and `--no-polygons`) opens a region that is not a rectangle and a track at an angle along their outline. `compose_layers`, `step_repeat_max_commands`, `compose_max_items` and `compose_max_cuts` say how a layer is composed before the openings are made. `extra_reduction_round_mm`, `extra_reduction_rect_mm` and `extra_reduction_obround_mm` add a reduction by form, `windowpane_min_mm`, `windowpane_pane_mm` and `windowpane_web_mm` split large rectangles into panes and `panel_columns`, `panel_rows`, `panel_pitch_x_mm` and `panel_pitch_y_mm` repeat the board (see `crate::layout`); `compare_tolerance_mm` is how far an opening may go past its pad in `compare` and `compare_min_open_percent` the least part of a pad that must be open. `sheet_file` and `sheet_name` (`--sheet-file`, `--sheet`) choose a sheet of the table of sheets that the tool crib exports. The keys `server_address`, `server_token`, `server_machine`, `server_timeout_s`, `server_retries`, `server_mdns` and `server_max_answer_mib` set the link to the EH3D server (see `server`).
//! A line that makes no sense is an error that says its number.

use crate::lang::Lang;
use crate::layout::Layout;
use crate::layout::TurnEvery;
use crate::output::{FormLeads, Lead, MAX_LEAD_MM};
use eh3d_gerberviewer::compose::Compose;

/// The default length of the lead-in and of the lead-out, in millimetres.
pub const DEFAULT_LEAD_MM: f64 = 0.3;
/// The most the laser may wait after it is switched on, in seconds.
pub const MAX_LASER_WAIT_S: f64 = 60.0;
/// The slowest and the fastest speed of the moves with the laser off that may be given, in mm/min (0 gives none).
pub const RAPID_MM_MIN_RANGE: (f64, f64) = (100.0, 100_000.0);
/// The default speed of the cut, in mm/min, and the range that may be given.
pub const DEFAULT_FEED_MM_MIN: f64 = 600.0;
pub const FEED_MM_MIN_RANGE: (f64, f64) = (1.0, 30_000.0);
/// The default top of the laser power scale (`S` of the G-code) and the range that may be given.
pub const DEFAULT_SMAX: f64 = 1000.0;
pub const SMAX_RANGE: (f64, f64) = (1.0, 100_000.0);
/// The most passes over every contour that may be asked for (one is the default).
pub const MAX_PASSES: u32 = 10;
/// The default narrowest web (the sheet that stays between two openings) that is not warned about, in mm, and the most that may be asked for (0 gives no warning).
pub const DEFAULT_MIN_WEB_MM: f64 = 0.1;
pub const MAX_MIN_WEB_MM: f64 = 5.0;
/// The ratio limits under which an opening does not release the paste: their defaults (IPC-7525) and the ranges that may be asked for.
pub use crate::openings::{AREA_LIMIT_RANGE, ASPECT_LIMIT_RANGE, MAX_REGION_FIT_PERCENT};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The length of the straight lead before each contour, from 0 to 5 mm (0: none).
    pub lead_in_mm: f64,
    /// The length of the straight lead after each contour, from 0 to 5 mm (0: none).
    pub lead_out_mm: f64,
    /// The wait after each `M3`, from 0 to 60 seconds (0: none).
    pub laser_wait_s: f64,
    /// The speed of the moves with the laser off, from 100 to 100000 mm/min, used only to estimate the time (0: no estimate).
    pub rapid_mm_min: f64,
    /// The lead-in of a round opening, from 0 to 5 mm; `None`: the same as `lead_in_mm`.
    pub lead_in_round_mm: Option<f64>,
    /// The lead-out of a round opening, from 0 to 5 mm; `None`: the same as `lead_out_mm`.
    pub lead_out_round_mm: Option<f64>,
    /// The lead-in of a rectangular opening, from 0 to 5 mm; `None`: the same as `lead_in_mm`.
    pub lead_in_rect_mm: Option<f64>,
    /// The lead-out of a rectangular opening, from 0 to 5 mm; `None`: the same as `lead_out_mm`.
    pub lead_out_rect_mm: Option<f64>,
    /// The speed of the cut, from 1 to 30000 mm/min.
    pub feed_mm_min: f64,
    /// The top of the laser power scale (`S`), from 1 to 100000.
    pub smax: f64,
    /// How many times every contour is cut, from 1 to 10 (one by default; more for a thick material).
    pub passes: u32,
    /// The narrowest web between two openings that is not warned about, from 0 to 5 mm (0: no warning).
    pub min_web_mm: f64,
    /// The smallest aspect ratio (smaller side over thickness) of an opening that releases the paste, from 0.5 to 10 (1.5 by default).
    pub min_aspect: f64,
    /// The smallest area ratio (area of the opening over the area of its walls) that releases the paste, from 0.1 to 2 (0.66 by default).
    pub min_area: f64,
    /// A region that fills at least 100 minus this percent of its enclosing rectangle is opened as that rectangle, from 0 to 20 (0: only an exact rectangle).
    pub region_fit_percent: f64,
    /// Whether the shapes of one flash of a macro aperture are joined into one opening before it is reduced (yes by default).
    pub unite_flash_shapes: bool,
    /// Whether a region that is not a rectangle and a track at an angle become openings that follow their outline.
    pub polygon_openings: bool,
    /// Whether a layer with clear polarity, block apertures or apertures that are not one solid shape is composed before the openings are made (yes by default).
    pub compose_layers: bool,
    /// The most commands a file may have once its step and repeat blocks are written out, from 0 (none is written out) to 10000000.
    pub step_repeat_max_commands: usize,
    /// The most objects of a composed layer, from 1 to 10000000.
    pub compose_max_items: usize,
    /// The most times a clear shape cuts a shape of a composed layer, from 0 to 10000000.
    pub compose_max_cuts: usize,
    /// A `check` that found nothing but could not look at part of the layer ends with 0, as it did before; off (the default) ends with 1.
    pub inconclusive_exit_zero: bool,
    /// What changes the openings after the pads are read: reduction by form, panes and panel (nothing by default).
    pub layout: Layout,
    /// How far, in mm, an opening may go past its pad before `compare` says so, from 0 to 5.
    pub compare_tolerance_mm: f64,
    /// The least part of the area of a pad that its openings leave open before `compare` fails, in percent from 0 (no minimum) to 100.
    pub compare_min_open_percent: f64,
    /// The language the person chose (`language`); `None` (`auto`) takes the one of the system.
    pub language: Option<Lang>,
}

/// Every key of `stencil.cfg` but those of the link to the EH3D server.
pub const KEYS: [&str; 41] = [
    "lead_in_mm",
    "lead_out_mm",
    "laser_wait_s",
    "rapid_mm_min",
    "lead_in_round_mm",
    "lead_out_round_mm",
    "lead_in_rect_mm",
    "lead_out_rect_mm",
    "feed_mm_min",
    "smax",
    "passes",
    "min_web_mm",
    "min_aspect",
    "min_area",
    "region_fit_percent",
    "unite_flash_shapes",
    "polygon_openings",
    "compose_layers",
    "step_repeat_max_commands",
    "compose_max_items",
    "compose_max_cuts",
    "inconclusive_exit_zero",
    "extra_reduction_round_mm",
    "extra_reduction_rect_mm",
    "extra_reduction_obround_mm",
    "windowpane_min_mm",
    "windowpane_pane_mm",
    "windowpane_web_mm",
    "panel_columns",
    "panel_rows",
    "panel_pitch_x_mm",
    "panel_pitch_y_mm",
    "panel_turn_deg",
    "panel_turn_every",
    "panel_turn_center_x_mm",
    "panel_turn_center_y_mm",
    "compare_tolerance_mm",
    "compare_min_open_percent",
    "sheet_file",
    "sheet_name",
    "language",
];

impl Settings {
    /// The leads by form: a form with no lead of its own takes the general one.
    pub fn leads(&self) -> FormLeads {
        FormLeads {
            general: Lead {
                in_mm: self.lead_in_mm,
                out_mm: self.lead_out_mm,
            },
            round: Lead {
                in_mm: self.lead_in_round_mm.unwrap_or(self.lead_in_mm),
                out_mm: self.lead_out_round_mm.unwrap_or(self.lead_out_mm),
            },
            rect: Lead {
                in_mm: self.lead_in_rect_mm.unwrap_or(self.lead_in_mm),
                out_mm: self.lead_out_rect_mm.unwrap_or(self.lead_out_mm),
            },
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lead_in_mm: DEFAULT_LEAD_MM,
            lead_out_mm: DEFAULT_LEAD_MM,
            laser_wait_s: 0.0,
            rapid_mm_min: 0.0,
            lead_in_round_mm: None,
            lead_out_round_mm: None,
            lead_in_rect_mm: None,
            lead_out_rect_mm: None,
            feed_mm_min: DEFAULT_FEED_MM_MIN,
            smax: DEFAULT_SMAX,
            passes: 1,
            min_web_mm: DEFAULT_MIN_WEB_MM,
            min_aspect: crate::openings::MIN_ASPECT,
            min_area: crate::openings::MIN_AREA,
            region_fit_percent: 0.0,
            unite_flash_shapes: true,
            polygon_openings: true,
            compose_layers: true,
            step_repeat_max_commands: Compose::default().max_repeated,
            compose_max_items: Compose::default().max_items,
            compose_max_cuts: Compose::default().max_cuts,
            inconclusive_exit_zero: false,
            layout: Layout::default(),
            compare_tolerance_mm: crate::compare::DEFAULT_TOLERANCE_MM,
            compare_min_open_percent: crate::compare::DEFAULT_MIN_OPEN_PERCENT,
            language: None,
        }
    }
}

impl Settings {
    /// The two ratio limits.
    pub fn limits(&self) -> crate::openings::Limits {
        crate::openings::Limits {
            min_aspect: self.min_aspect,
            min_area: self.min_area,
        }
    }

    /// The rules for the shapes that are not flashed pads.
    pub fn shape_rules(&self) -> crate::openings::ShapeRules {
        crate::openings::ShapeRules {
            region_fit_percent: self.region_fit_percent,
            unite_flash_shapes: self.unite_flash_shapes,
            polygon_openings: self.polygon_openings,
            compose: self.compose(),
        }
    }

    /// How these settings say a layer is turned into shapes.
    // the library of the pinned version has only the four fields written here, a newer one has more: the
    // rest from the default is needed with the newer one and useless with the pinned one
    #[allow(clippy::needless_update)]
    pub fn compose(&self) -> Compose {
        Compose {
            enabled: self.compose_layers,
            max_repeated: self.step_repeat_max_commands,
            max_items: self.compose_max_items,
            max_cuts: self.compose_max_cuts,
            // limits with no key of their own keep the value of the library
            ..Compose::default()
        }
    }
}

fn number_between(name: &str, text: &str, (low, high): (f64, f64)) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (low..=high).contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be a number from {low} to {high}"))
}

/// The aspect ratio limit as the file or the command line gives it: from 0.5 to 10.
pub fn parse_min_aspect(name: &str, text: &str) -> Result<f64, String> {
    number_between(name, text, ASPECT_LIMIT_RANGE)
}

/// The area ratio limit as the file or the command line gives it: from 0.1 to 2.
pub fn parse_min_area(name: &str, text: &str) -> Result<f64, String> {
    number_between(name, text, AREA_LIMIT_RANGE)
}

/// How much of its enclosing rectangle a region may leave empty and still be opened as that rectangle, in percent: from 0 to 20.
pub fn parse_region_fit(name: &str, text: &str) -> Result<f64, String> {
    number_between(name, text, (0.0, MAX_REGION_FIT_PERCENT))
}

/// The most that the limits of a composed layer may be.
pub const MAX_COMPOSE_LIMIT: usize = 10_000_000;

fn whole_between(name: &str, text: &str, low: usize) -> Result<usize, String> {
    text.trim()
        .parse::<usize>()
        .ok()
        .filter(|v| (low..=MAX_COMPOSE_LIMIT).contains(v))
        .ok_or_else(|| {
            format!("{name} '{text}' must be a whole number from {low} to {MAX_COMPOSE_LIMIT}")
        })
}

fn yes_or_no(name: &str, text: &str) -> Result<bool, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "yes" | "true" | "on" | "1" => Ok(true),
        "no" | "false" | "off" | "0" => Ok(false),
        _ => Err(format!("{name} '{text}' must be yes or no")),
    }
}

fn number_in(name: &str, text: &str, max: f64, unit: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (0.0..=max).contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be a number from 0 to {max} {unit}"))
}

/// The value of a lead as the file or the command line gives it: from 0 to 5 mm.
pub fn parse_lead(name: &str, text: &str) -> Result<f64, String> {
    number_in(name, text, MAX_LEAD_MM, "mm")
}

/// The value of the laser wait as the file or the command line gives it: from 0 to 60 seconds.
pub fn parse_wait(name: &str, text: &str) -> Result<f64, String> {
    number_in(name, text, MAX_LASER_WAIT_S, "seconds")
}

/// The value of the speed of the rapid moves as the file or the command line gives it: 0 (no estimate) or from 100 to 100000 mm/min.
pub fn parse_rapid(name: &str, text: &str) -> Result<f64, String> {
    let (low, high) = RAPID_MM_MIN_RANGE;
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| *v == 0.0 || (v.is_finite() && (low..=high).contains(v)))
        .ok_or_else(|| {
            format!(
                "{name} '{text}' must be 0 (no estimate) or a number from {low} to {high} mm/min"
            )
        })
}

/// The speed of the cut as the file or the command line gives it: from 1 to 30000 mm/min.
pub fn parse_feed(name: &str, text: &str) -> Result<f64, String> {
    let (low, high) = FEED_MM_MIN_RANGE;
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (low..=high).contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be a number from {low} to {high} mm/min"))
}

/// The language as the settings file gives it: `auto` (that of the system, `None`) or one of the eight codes.
pub fn parse_language(name: &str, text: &str) -> Result<Option<Lang>, String> {
    let code = text.trim().to_ascii_lowercase();
    if code == "auto" {
        return Ok(None);
    }
    Lang::ALL
        .into_iter()
        .find(|l| l.code() == code)
        .map(Some)
        .ok_or_else(|| format!("{name} '{text}' must be auto, en, es, de, fr, it, ja, zh or pt"))
}

/// The language a settings file chooses, reading only that key: for a command that reads nothing else of the program from the file.
pub fn language_choice(text: &str) -> Result<Option<Lang>, String> {
    let mut chosen = None;
    for (i, raw) in text.lines().enumerate() {
        if let Some((key, value)) = uncommented(raw).trim().split_once('=') {
            if key.trim() == "language" {
                chosen = parse_language("language", value.trim())
                    .map_err(|e| format!("line {}: {e}", i + 1))?;
            }
        }
    }
    Ok(chosen)
}

/// A line without its comment. A `#` starts one at the beginning of the line or after a space, so that a path or a name such as `sheets#2.csv` keeps it.
fn uncommented(line: &str) -> &str {
    let mut space = true;
    for (at, c) in line.char_indices() {
        if c == '#' && space {
            return &line[..at];
        }
        space = c.is_whitespace();
    }
    line
}

/// The top of the laser power scale as the file or the command line gives it: from 1 to 100000.
pub fn parse_smax(name: &str, text: &str) -> Result<f64, String> {
    let (low, high) = SMAX_RANGE;
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && v.fract() == 0.0 && (low..=high).contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be a whole number from {low} to {high}"))
}

/// The number of passes as the file or the command line gives it: a whole number from 1 to 10.
pub fn parse_passes(name: &str, text: &str) -> Result<u32, String> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|v| (1..=MAX_PASSES).contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be a whole number from 1 to {MAX_PASSES}"))
}

/// The narrowest web as the file or the command line gives it: from 0 (no warning) to 5 mm.
pub fn parse_min_web(name: &str, text: &str) -> Result<f64, String> {
    number_in(name, text, MAX_MIN_WEB_MM, "mm")
}

/// A number of the layout as the file or the command line gives it, in mm; the ranges are checked by [`Layout::validate`].
pub fn parse_mm(name: &str, text: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("{name} '{text}' must be a number"))
}

/// How many boards of a panel in one direction.
pub fn parse_count(name: &str, text: &str) -> Result<u32, String> {
    let most = crate::layout::MAX_PANEL_COUNT;
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|v| (1..=most).contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be a whole number from 1 to {most}"))
}

/// The turn of the boards of a panel, in degrees.
pub fn parse_turn(name: &str, text: &str) -> Result<u32, String> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|v| [0, 90, 180, 270].contains(v))
        .ok_or_else(|| format!("{name} '{text}' must be 0, 90, 180 or 270"))
}

/// The tolerance of `compare`, from 0 to 5 mm.
pub fn parse_tolerance(name: &str, text: &str) -> Result<f64, String> {
    number_in(name, text, crate::compare::MAX_TOLERANCE_MM, "mm")
}

/// Puts the value of a key of the layout where it belongs, with its own range.
pub fn layout_key(layout: &mut Layout, name: &str, value: &str) -> Result<(), String> {
    use crate::layout::{MAX_EXTRA_REDUCTION_MM, MAX_PANEL_PITCH_MM, MAX_PANE_MIN_MM};
    use crate::layout::{PANE_RANGE_MM, PANE_WEB_RANGE_MM};
    let extra = (-MAX_EXTRA_REDUCTION_MM, MAX_EXTRA_REDUCTION_MM);
    let pitch = (0.0, MAX_PANEL_PITCH_MM);
    let slot = match name {
        "panel_columns" => {
            layout.panel_columns = parse_count(name, value)?;
            return Ok(());
        }
        "panel_rows" => {
            layout.panel_rows = parse_count(name, value)?;
            return Ok(());
        }
        "panel_turn_deg" => {
            layout.turn_deg = parse_turn(name, value)?;
            return Ok(());
        }
        "panel_turn_every" => {
            layout.turn_every = TurnEvery::parse(value).ok_or_else(|| {
                format!(
                    "{name} '{value}' must be one of: {}",
                    TurnEvery::NAMES.join(", ")
                )
            })?;
            return Ok(());
        }
        "panel_turn_center_x_mm" | "panel_turn_center_y_mm" => {
            let v = number_between(name, value, (-MAX_PANEL_PITCH_MM, MAX_PANEL_PITCH_MM))?;
            if name == "panel_turn_center_x_mm" {
                layout.turn_center_x_mm = Some(v);
            } else {
                layout.turn_center_y_mm = Some(v);
            }
            return Ok(());
        }
        "extra_reduction_round_mm" => (&mut layout.extra_round_mm, extra),
        "extra_reduction_rect_mm" => (&mut layout.extra_rect_mm, extra),
        "extra_reduction_obround_mm" => (&mut layout.extra_obround_mm, extra),
        "windowpane_min_mm" => (&mut layout.pane_min_mm, (0.0, MAX_PANE_MIN_MM)),
        "windowpane_pane_mm" => (&mut layout.pane_mm, PANE_RANGE_MM),
        "windowpane_web_mm" => (&mut layout.pane_web_mm, PANE_WEB_RANGE_MM),
        "panel_pitch_x_mm" => (&mut layout.panel_pitch_x_mm, pitch),
        "panel_pitch_y_mm" => (&mut layout.panel_pitch_y_mm, pitch),
        _ => return Err(format!("'{name}' is not a setting")),
    };
    *slot.0 = number_between(name, value, slot.1)?;
    Ok(())
}

/// Reads a settings file. A key that is not known, a line with no `=` and a value that is not valid are errors with the number of the line; a key given twice is an error too.
pub fn parse(text: &str) -> Result<Settings, String> {
    let mut settings = Settings::default();
    let mut seen: Vec<&str> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = uncommented(raw).trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("line {n}: '{line}' is not 'key = value'"))?;
        let (key, value) = (key.trim(), value.trim());
        // the keys of the link to the EH3D server are read by `server::settings_from_file`; here they are only checked
        if crate::server::is_server_key(key) {
            crate::server::check_key(key, value).map_err(|e| format!("line {n}: {e}"))?;
            if seen.contains(&key) {
                return Err(format!("line {n}: {key} is given twice"));
            }
            seen.push(key);
            continue;
        }
        let Some(&name) = KEYS.iter().find(|k| **k == key) else {
            return Err(format!("line {n}: '{key}' is not a setting"));
        };
        if seen.contains(&name) {
            return Err(format!("line {n}: {name} is given twice"));
        }
        seen.push(name);
        // the sheet of the crib is chosen by two texts; `sheet_choice` gives them, here they are only checked
        if matches!(name, "sheet_file" | "sheet_name") {
            if value.is_empty() {
                return Err(format!("line {n}: {name} has no value"));
            }
            continue;
        }
        // how the layer is composed
        let at_line = |e: String| format!("line {n}: {e}");
        if name == "language" {
            settings.language = parse_language(name, value).map_err(at_line)?;
            continue;
        }
        if name == "compare_min_open_percent" {
            settings.compare_min_open_percent =
                number_in(name, value, 100.0, "percent").map_err(at_line)?;
            continue;
        }
        if name == "compare_tolerance_mm" {
            settings.compare_tolerance_mm = parse_tolerance(name, value).map_err(at_line)?;
            continue;
        }
        if name.starts_with("extra_reduction_")
            || name.starts_with("windowpane_")
            || name.starts_with("panel_")
        {
            layout_key(&mut settings.layout, name, value).map_err(at_line)?;
            continue;
        }
        match name {
            "unite_flash_shapes" => {
                settings.unite_flash_shapes = yes_or_no(name, value).map_err(at_line)?;
                continue;
            }
            "polygon_openings" => {
                settings.polygon_openings = yes_or_no(name, value).map_err(at_line)?;
                continue;
            }
            "inconclusive_exit_zero" => {
                settings.inconclusive_exit_zero = yes_or_no(name, value).map_err(at_line)?;
                continue;
            }
            "compose_layers" => {
                settings.compose_layers = yes_or_no(name, value).map_err(at_line)?;
                continue;
            }
            "step_repeat_max_commands" => {
                settings.step_repeat_max_commands =
                    whole_between(name, value, 0).map_err(at_line)?;
                continue;
            }
            "compose_max_items" => {
                settings.compose_max_items = whole_between(name, value, 1).map_err(at_line)?;
                continue;
            }
            "compose_max_cuts" => {
                settings.compose_max_cuts = whole_between(name, value, 0).map_err(at_line)?;
                continue;
            }
            _ => {}
        }
        match name {
            "feed_mm_min" => {
                settings.feed_mm_min =
                    parse_feed(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            "smax" => {
                settings.smax = parse_smax(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            "min_web_mm" => {
                settings.min_web_mm =
                    parse_min_web(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            "passes" => {
                settings.passes = parse_passes(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            "min_aspect" => {
                settings.min_aspect =
                    parse_min_aspect(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            "min_area" => {
                settings.min_area =
                    parse_min_area(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            "region_fit_percent" => {
                settings.region_fit_percent =
                    parse_region_fit(name, value).map_err(|e| format!("line {n}: {e}"))?
            }
            _ => {}
        }
        if matches!(
            name,
            "feed_mm_min"
                | "smax"
                | "passes"
                | "min_web_mm"
                | "min_aspect"
                | "min_area"
                | "region_fit_percent"
        ) {
            continue;
        }
        let parsed = match name {
            "laser_wait_s" => parse_wait(name, value),
            "rapid_mm_min" => parse_rapid(name, value),
            _ => parse_lead(name, value),
        }
        .map_err(|e| format!("line {n}: {e}"))?;
        match name {
            "lead_in_mm" => settings.lead_in_mm = parsed,
            "lead_out_mm" => settings.lead_out_mm = parsed,
            "laser_wait_s" => settings.laser_wait_s = parsed,
            "rapid_mm_min" => settings.rapid_mm_min = parsed,
            "lead_in_round_mm" => settings.lead_in_round_mm = Some(parsed),
            "lead_out_round_mm" => settings.lead_out_round_mm = Some(parsed),
            "lead_in_rect_mm" => settings.lead_in_rect_mm = Some(parsed),
            _ => settings.lead_out_rect_mm = Some(parsed),
        }
    }
    Ok(settings)
}

/// The sheet the settings file chooses: `(sheet_file, sheet_name)`, each `None` when the file does not give it. Call it on a text that [`parse`] accepted.
pub fn sheet_choice(text: &str) -> (Option<String>, Option<String>) {
    let (mut file, mut name) = (None, None);
    for raw in text.lines() {
        let line = uncommented(raw).trim();
        match line.split_once('=') {
            Some((k, v)) if k.trim() == "sheet_file" => file = Some(v.trim().to_string()),
            Some((k, v)) if k.trim() == "sheet_name" => name = Some(v.trim().to_string()),
            _ => {}
        }
    }
    (file, name)
}

/// Every setting with its default, as a file that [`parse`] reads back.
pub fn default_file() -> String {
    let d = Settings::default();
    format!(
        "# EH3D-STENCILCAM settings\n# the straight lead-in before each contour, inside the opening (0 to {MAX_LEAD_MM} mm, 0 for none)\nlead_in_mm = {}\n# the straight lead-out after each contour, inside the opening (0 to {MAX_LEAD_MM} mm, 0 for none)\nlead_out_mm = {}\n# the wait after the laser is switched on (0 to {MAX_LASER_WAIT_S} seconds, 0 for none)\nlaser_wait_s = {}\n# the speed of the moves with the laser off, to estimate the time of the job (100 to 100000 mm/min, 0 for no estimate)\nrapid_mm_min = {}\n# the leads of a round opening and of a rectangular one, when they are not the ones above (0 to {MAX_LEAD_MM} mm); take the # off to use them\n# lead_in_round_mm = {}\n# lead_out_round_mm = {}\n# lead_in_rect_mm = {}\n# lead_out_rect_mm = {}\n# the speed of the cut (1 to 30000 mm/min)\nfeed_mm_min = {}\n# the top of the laser power scale, the S of the G-code (1 to 100000)\nsmax = {}\n# how many times every contour is cut (1 to {MAX_PASSES}; more for a thick material)\npasses = {}\n# the narrowest web, the sheet that stays between two openings, that is not warned about (0 to {MAX_MIN_WEB_MM} mm, 0 for no warning)\nmin_web_mm = {}\n# the smallest aspect ratio, the smaller side of an opening over the thickness of the sheet, that releases the paste ({} to {}; 1.5 by the IPC guideline)\nmin_aspect = {}\n# the smallest area ratio, the area of an opening over the area of its walls, that releases the paste ({} to {}; 0.66 by the IPC guideline)\nmin_area = {}\n# a region (a pad drawn as an outline) that fills at least 100 minus this percent of its enclosing rectangle is opened as that rectangle (0 to {MAX_REGION_FIT_PERCENT}; 0 opens only an exact rectangle)\nregion_fit_percent = {}\n# join the shapes of one flash of a macro (a rounded pad drawn as a polygon, circles and lines) into one opening before it is reduced (yes or no; no makes an opening of each shape)\nunite_flash_shapes = {}\n# follow the outline of a region that is not a rectangle and of a track at an angle, as the laser finds it (yes or no; no leaves them out and says so; yes measures their ratios of the paste with their area and edge and writes them to G-code, HP-GL and a drawing)\npolygon_openings = {}\n# compose a layer with clear polarity, block apertures or apertures that are not one solid shape (yes or no; no draws them as solid copper or leaves them out, and says so)\ncompose_layers = {}\n# the most commands of a file once its step and repeat blocks are written out (0 to {MAX_COMPOSE_LIMIT}; past it a block is drawn once, and it is said)\nstep_repeat_max_commands = {}\n# the most objects of a composed layer (1 to {MAX_COMPOSE_LIMIT})\ncompose_max_items = {}\n# the most times a clear shape cuts a shape of a composed layer (0 to {MAX_COMPOSE_LIMIT}; past it what is left is said as not drawn exactly)\ncompose_max_cuts = {}\n# check: a run that finds nothing but could not look at part of the layer (a part that cannot become an opening, a file that may be cut short, no opening at all) ends with 1 (yes or no; yes ends it with 0)\ninconclusive_exit_zero = {}\n# taken from each side of the openings of one form on top of the reduction of the material ({} to {} mm, negative makes them larger)\nextra_reduction_round_mm = {}\nextra_reduction_rect_mm = {}\nextra_reduction_obround_mm = {}\n# split a rectangle whose smaller side is at least this into panes, so that a thermal pad is not one hole (0 to 50 mm, 0 for none)\nwindowpane_min_mm = {}\n# the largest side of a pane (0.2 to 20 mm) and the sheet that stays between two panes (0.05 to 5 mm)\nwindowpane_pane_mm = {}\nwindowpane_web_mm = {}\n# a panel: how many boards side by side and one above another (1 to 50) and the distance from a board to the next one (0 to 2000 mm, needed with more than one)\npanel_columns = {}\npanel_rows = {}\npanel_pitch_x_mm = {}\npanel_pitch_y_mm = {}\n# turn boards of the panel by 0, 90, 180 or 270 degrees counterclockwise: all of them, every second column, every second row or every second board (all, columns, rows, checker)\npanel_turn_deg = {}\npanel_turn_every = {}\n# the point a board is turned about, both or none; with none it is the middle of the box of its openings; take the # off to use them\n# panel_turn_center_x_mm = 0\n# panel_turn_center_y_mm = 0\n# compare: how far an opening of the drawing may go past its pad before it is said (0 to 5 mm)\ncompare_tolerance_mm = {}\n# compare: the least part of the area of a pad that must be open, or the drawing fails (0 to 100 percent, 0 for no minimum)\ncompare_min_open_percent = {}\n# the sheet of the stencil material in the table of sheets that the tool crib exports (export-sheets-csv): its thickness, reduction of the openings, kerf and ratio limits replace those of the material; take the # off to use it\n# sheet_file = sheets.csv\n# sheet_name = Mylar 0.12\n# the language of what the server answers, of the translated refusals of the command and of the window (auto for the one of the system, or en, es, de, fr, it, ja, zh, pt)\nlanguage = auto\n",
        d.lead_in_mm,
        d.lead_out_mm,
        d.laser_wait_s,
        d.rapid_mm_min,
        d.lead_in_mm,
        d.lead_out_mm,
        d.lead_in_mm,
        d.lead_out_mm,
        d.feed_mm_min,
        d.smax,
        d.passes,
        d.min_web_mm,
        ASPECT_LIMIT_RANGE.0,
        ASPECT_LIMIT_RANGE.1,
        d.min_aspect,
        AREA_LIMIT_RANGE.0,
        AREA_LIMIT_RANGE.1,
        d.min_area,
        d.region_fit_percent,
        if d.unite_flash_shapes { "yes" } else { "no" },
        if d.polygon_openings { "yes" } else { "no" },
        if d.compose_layers { "yes" } else { "no" },
        d.step_repeat_max_commands,
        d.compose_max_items,
        d.compose_max_cuts,
        if d.inconclusive_exit_zero { "yes" } else { "no" },
        -crate::layout::MAX_EXTRA_REDUCTION_MM,
        crate::layout::MAX_EXTRA_REDUCTION_MM,
        d.layout.extra_round_mm,
        d.layout.extra_rect_mm,
        d.layout.extra_obround_mm,
        d.layout.pane_min_mm,
        d.layout.pane_mm,
        d.layout.pane_web_mm,
        d.layout.panel_columns,
        d.layout.panel_rows,
        d.layout.panel_pitch_x_mm,
        d.layout.panel_pitch_y_mm,
        d.layout.turn_deg,
        d.layout.turn_every.name(),
        d.compare_tolerance_mm,
        d.compare_min_open_percent
    )
}

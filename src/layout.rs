// =============================================================================
// EH3D-STENCILCAM - src/layout.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What changes the openings after the pads are read (requirements `STNC-063` and `STNC-064`): an extra reduction by the form of the opening, a large rectangle split into
//! panes (a "window pane", so that a thermal pad is not one big hole) and a board repeated as a panel, with all or every second board turned. Everything is off by default.

use crate::openings::{shrunk, Form, Opening};
use crate::polygon::Ring;
use crate::profile::Profile;

/// The most that may be added or taken from each side by form, in mm.
pub const MAX_EXTRA_REDUCTION_MM: f64 = 0.5;
/// The smallest side from which a rectangle is split into panes, at most, in mm (0 splits none).
pub const MAX_PANE_MIN_MM: f64 = 50.0;
/// The range of the largest side of a pane, in mm.
pub const PANE_RANGE_MM: (f64, f64) = (0.2, 20.0);
/// The range of the web between two panes, in mm.
pub const PANE_WEB_RANGE_MM: (f64, f64) = (0.05, 5.0);
/// The most columns and the most rows of a panel.
pub const MAX_PANEL_COUNT: u32 = 50;
/// The largest distance between two boards of a panel, in mm.
pub const MAX_PANEL_PITCH_MM: f64 = 2000.0;
/// The most openings (and polygons) a panel or the panes may give.
pub const MAX_OPENINGS: usize = 200_000;

/// Which boards of a panel are turned by `panel_turn_deg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TurnEvery {
    /// Every board.
    #[default]
    All,
    /// Every second column: the second, the fourth and so on.
    Columns,
    /// Every second row.
    Rows,
    /// Every second board of the panel, as the squares of one colour of a draughts board.
    Checker,
}

impl TurnEvery {
    pub const NAMES: [&'static str; 4] = ["all", "columns", "rows", "checker"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    pub fn parse(text: &str) -> Option<TurnEvery> {
        match text.trim() {
            "all" => Some(TurnEvery::All),
            "columns" => Some(TurnEvery::Columns),
            "rows" => Some(TurnEvery::Rows),
            "checker" => Some(TurnEvery::Checker),
            _ => None,
        }
    }

    fn turns(self, column: u32, row: u32) -> bool {
        match self {
            TurnEvery::All => true,
            TurnEvery::Columns => column % 2 == 1,
            TurnEvery::Rows => row % 2 == 1,
            TurnEvery::Checker => (column + row) % 2 == 1,
        }
    }
}

/// What is done to the openings. The default changes nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// Taken from each side of a round opening on top of the reduction of the material, in mm (negative makes it larger).
    pub extra_round_mm: f64,
    /// The same for a rectangle, with its round corners or without them.
    pub extra_rect_mm: f64,
    /// The same for an obround opening.
    pub extra_obround_mm: f64,
    /// A rectangle whose smaller side, as the paste sees it, is at least this is split into panes (0: none).
    pub pane_min_mm: f64,
    /// The largest side of a pane, in mm.
    pub pane_mm: f64,
    /// The sheet that stays between two panes, in mm.
    pub pane_web_mm: f64,
    /// How many boards of the panel side by side.
    pub panel_columns: u32,
    /// How many boards of the panel one above another.
    pub panel_rows: u32,
    /// The distance from a board to the next one of the same row, in mm.
    pub panel_pitch_x_mm: f64,
    /// The distance from a board to the next one of the same column, in mm.
    pub panel_pitch_y_mm: f64,
    /// The boards that are turned are turned by this, counterclockwise: 0, 90, 180 or 270 degrees.
    pub turn_deg: u32,
    /// Which boards are turned.
    pub turn_every: TurnEvery,
    /// The point a board is turned about, as the paste layer gives it (both or none; none takes the middle of the box of its openings).
    pub turn_center_x_mm: Option<f64>,
    pub turn_center_y_mm: Option<f64>,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            extra_round_mm: 0.0,
            extra_rect_mm: 0.0,
            extra_obround_mm: 0.0,
            pane_min_mm: 0.0,
            pane_mm: 1.5,
            pane_web_mm: 0.3,
            panel_columns: 1,
            panel_rows: 1,
            panel_pitch_x_mm: 0.0,
            panel_pitch_y_mm: 0.0,
            turn_deg: 0,
            turn_every: TurnEvery::All,
            turn_center_x_mm: None,
            turn_center_y_mm: None,
        }
    }
}

fn within(name: &str, v: f64, low: f64, high: f64) -> Result<(), String> {
    if v.is_finite() && (low..=high).contains(&v) {
        Ok(())
    } else {
        Err(format!("{name} is {v}: it must be from {low} to {high}"))
    }
}

impl Layout {
    pub fn validate(&self) -> Result<(), String> {
        let extra = MAX_EXTRA_REDUCTION_MM;
        within(
            "extra_reduction_round_mm",
            self.extra_round_mm,
            -extra,
            extra,
        )?;
        within("extra_reduction_rect_mm", self.extra_rect_mm, -extra, extra)?;
        within(
            "extra_reduction_obround_mm",
            self.extra_obround_mm,
            -extra,
            extra,
        )?;
        within("windowpane_min_mm", self.pane_min_mm, 0.0, MAX_PANE_MIN_MM)?;
        within(
            "windowpane_pane_mm",
            self.pane_mm,
            PANE_RANGE_MM.0,
            PANE_RANGE_MM.1,
        )?;
        within(
            "windowpane_web_mm",
            self.pane_web_mm,
            PANE_WEB_RANGE_MM.0,
            PANE_WEB_RANGE_MM.1,
        )?;
        for (name, count, pitch_name, pitch) in [
            (
                "panel_columns",
                self.panel_columns,
                "panel_pitch_x_mm",
                self.panel_pitch_x_mm,
            ),
            (
                "panel_rows",
                self.panel_rows,
                "panel_pitch_y_mm",
                self.panel_pitch_y_mm,
            ),
        ] {
            if !(1..=MAX_PANEL_COUNT).contains(&count) {
                return Err(format!(
                    "{name} is {count}: it must be from 1 to {MAX_PANEL_COUNT}"
                ));
            }
            within(pitch_name, pitch, 0.0, MAX_PANEL_PITCH_MM)?;
            if count > 1 && pitch <= 0.0 {
                return Err(format!(
                    "a panel with {name} {count} needs {pitch_name}, the distance from a board to the next one"
                ));
            }
        }
        if ![0, 90, 180, 270].contains(&self.turn_deg) {
            return Err(format!(
                "panel_turn_deg is {}: it must be 0, 90, 180 or 270",
                self.turn_deg
            ));
        }
        match (self.turn_center_x_mm, self.turn_center_y_mm) {
            (None, None) => Ok(()),
            (Some(x), Some(y)) => {
                let most = MAX_PANEL_PITCH_MM;
                within("panel_turn_center_x_mm", x, -most, most)?;
                within("panel_turn_center_y_mm", y, -most, most)
            }
            _ => Err("panel_turn_center_x_mm and panel_turn_center_y_mm go together".to_string()),
        }
    }

    /// One board turned by `turn_deg` about its centre.
    fn turned(&self, openings: &[Opening], polygons: &[Ring]) -> (Vec<Opening>, Vec<Ring>) {
        let (cx, cy) = match (self.turn_center_x_mm, self.turn_center_y_mm) {
            (Some(x), Some(y)) => (x, y),
            _ => middle(openings, polygons),
        };
        let deg = self.turn_deg;
        let turn = |x: f64, y: f64| {
            let (dx, dy) = (x - cx, y - cy);
            match deg {
                90 => (cx - dy, cy + dx),
                180 => (cx - dx, cy - dy),
                270 => (cx + dy, cy - dx),
                _ => (x, y),
            }
        };
        let openings = openings
            .iter()
            .map(|o| {
                let (x, y) = turn(o.x, o.y);
                let (w, h) = if deg == 90 || deg == 270 {
                    (o.h, o.w)
                } else {
                    (o.w, o.h)
                };
                Opening { x, y, w, h, ..*o }
            })
            .collect();
        let polygons = polygons
            .iter()
            .map(|r| r.iter().map(|p| turn(p.0, p.1)).collect())
            .collect();
        (openings, polygons)
    }

    /// The openings and the polygons of one board repeated as the panel says, row by row from the lower left board.
    pub fn panel(
        &self,
        openings: &[Opening],
        polygons: &[Ring],
    ) -> Result<(Vec<Opening>, Vec<Ring>), String> {
        self.validate()?;
        let copies = self.panel_columns as usize * self.panel_rows as usize;
        let total = (openings.len() + polygons.len()).saturating_mul(copies);
        if copies > 1 && total > MAX_OPENINGS {
            return Err(format!(
                "the panel would have {total} openings: it must be at most {MAX_OPENINGS}"
            ));
        }
        let mut out = Vec::with_capacity(openings.len() * copies);
        let mut rings = Vec::with_capacity(polygons.len() * copies);
        let other = (self.turn_deg != 0).then(|| self.turned(openings, polygons));
        for row in 0..self.panel_rows {
            for column in 0..self.panel_columns {
                let (openings, polygons) = match &other {
                    Some((o, r)) if self.turn_every.turns(column, row) => {
                        (o.as_slice(), r.as_slice())
                    }
                    _ => (openings, polygons),
                };
                let dx = f64::from(column) * self.panel_pitch_x_mm;
                let dy = f64::from(row) * self.panel_pitch_y_mm;
                out.extend(openings.iter().map(|o| Opening {
                    x: o.x + dx,
                    y: o.y + dy,
                    ..*o
                }));
                rings.extend(
                    polygons
                        .iter()
                        .map(|r| r.iter().map(|p| (p.0 + dx, p.1 + dy)).collect::<Ring>()),
                );
            }
        }
        Ok((out, rings))
    }

    /// The openings with the extra reduction of their form and the large rectangles split into panes. They are still the openings before the shrink and the reduction of the
    /// material, so that [`shrunk`] of what comes out gives the holes asked for. The centres do not move; polygons are not touched.
    pub fn shaped(&self, openings: &[Opening], p: &Profile) -> Result<Vec<Opening>, String> {
        self.validate()?;
        p.validate()?;
        let scale = 1.0 - p.shrink_percent / 100.0;
        let mut out = Vec::with_capacity(openings.len());
        for o in openings {
            let extra = match o.form {
                Form::Round => self.extra_round_mm,
                Form::Rectangle | Form::Rounded { .. } => self.extra_rect_mm,
                Form::Obround => self.extra_obround_mm,
            };
            let o = reduced(o, extra / scale)?;
            let rectangle = matches!(o.form, Form::Rectangle | Form::Rounded { .. });
            if self.pane_min_mm <= 0.0 || !rectangle {
                out.push(o);
                continue;
            }
            let seen = shrunk(&o, p)?;
            if seen.w.min(seen.h) < self.pane_min_mm {
                out.push(o);
                continue;
            }
            let count = |side: f64| {
                ((side + self.pane_web_mm) / (self.pane_mm + self.pane_web_mm) - 1e-9)
                    .ceil()
                    .max(1.0) as usize
            };
            let (columns, rows) = (count(seen.w), count(seen.h));
            if columns == 1 && rows == 1 {
                out.push(o);
                continue;
            }
            if out.len().saturating_add(columns.saturating_mul(rows)) > MAX_OPENINGS {
                return Err(format!(
                    "the panes would give more than {MAX_OPENINGS} openings: windowpane_pane_mm must be larger"
                ));
            }
            let side =
                |length: f64, n: usize| (length - (n - 1) as f64 * self.pane_web_mm) / n as f64;
            let (w, h) = (side(seen.w, columns), side(seen.h, rows));
            let back = |v: f64| (v + 2.0 * p.reduction_mm) / scale;
            for row in 0..rows {
                for column in 0..columns {
                    out.push(Opening {
                        x: seen.x - seen.w / 2.0 + w / 2.0 + column as f64 * (w + self.pane_web_mm),
                        y: seen.y - seen.h / 2.0 + h / 2.0 + row as f64 * (h + self.pane_web_mm),
                        w: back(w),
                        h: back(h),
                        form: Form::Rectangle,
                    });
                }
            }
        }
        Ok(out)
    }
}

/// The middle of the box of the openings and the polygons of a board.
fn middle(openings: &[Opening], polygons: &[Ring]) -> (f64, f64) {
    let corners = openings
        .iter()
        .flat_map(|o| {
            [
                (o.x - o.w / 2.0, o.y - o.h / 2.0),
                (o.x + o.w / 2.0, o.y + o.h / 2.0),
            ]
        })
        .chain(polygons.iter().flatten().copied());
    let mut b = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for p in corners {
        b = (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1));
    }
    if b.0 > b.2 {
        return (0.0, 0.0);
    }
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

/// The opening with `by` taken from each side.
fn reduced(o: &Opening, by: f64) -> Result<Opening, String> {
    if by == 0.0 {
        return Ok(*o);
    }
    let (w, h) = (o.w - 2.0 * by, o.h - 2.0 * by);
    if w <= 0.0 || h <= 0.0 {
        return Err(format!(
            "the opening of {:.3} x {:.3} mm at ({:.3}, {:.3}) is gone after the extra reduction of its form",
            o.w, o.h, o.x, o.y
        ));
    }
    let form = match o.form {
        Form::Rounded { .. } => Form::rounded(o.form.pad_radius_mm() - by),
        other => other,
    };
    Ok(Opening { w, h, form, ..*o })
}

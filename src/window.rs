// =============================================================================
// EH3D-STENCILCAM - src/window.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The state of the window, without any screen: the paste layer that is open, the material and the parameters being edited, the openings and the paths worked out from them, what was
//! last said to the person and the zoom of the picture. The screen (`gui`, built with the `gui` feature) only draws this and passes on what the person does, so everything here is
//! tested as plain code.

use crate::config;
use crate::crib::{sheet_from_file, sheets_from_file, SheetSpec};
use crate::dxf_in::{drawing_doubts, from_dxf_rules, is_drawing};
use crate::dxf_out;
use crate::eh3dfile;
use crate::lang::{fill, Lang, Msg};
use crate::layer::{read_layer, read_layer_file};
use crate::layout::Layout;
use crate::openings::{
    cut_larger, deduplicated, from_gerber_rules, ratios, shrunk, weak_with, Limits, NarrowWeb,
    Opening, Ratios, ShapeRules,
};
use crate::output::{
    duration_text, estimate_time_with_forms, forms, gcode_with_form_leads, hpgl, move_to_origin,
    outside_bed_with_leads, paths, repeated, write_atomic, FormLeads, Lead, Path as CutPath,
};
use crate::polygon::{self, Ring};
use crate::profile::{Material, Profile};
use crate::reasons;
use crate::viewport::Viewport;
use eh3d_parser_gcode::emit::{header, sha256_hex, Header};
use eh3d_project::manufacturing::{self as suite, JobFile};
use eh3d_project::suitetext::{Said, S};
use eh3d_project::suiteview;
use std::fs;
use std::path::{Path, PathBuf};

/// The extensions of the files the window offers to open: a Gerber layer, a drawing or a project.
pub const LAYER_EXTENSIONS: [&str; 16] = [
    "gtp", "gbp", "gbr", "ger", "pho", "art", "gtl", "gbl", "gts", "gbs", "gto", "gbo", "gko",
    "gm1", "dxf", "eh3d",
];
/// The extensions of a table of sheets.
pub const TABLE_EXTENSIONS: [&str; 1] = ["csv"];
/// The extension of a settings file (`stencil.cfg`).
pub const CONFIG_EXTENSIONS: [&str; 1] = ["cfg"];

/// The materials of the stencil, in the order the window offers them.
pub const MATERIALS: [Material; 3] = [Material::Mylar, Material::Kapton, Material::Steel];

/// The sentence that names a material.
pub fn material_msg(m: Material) -> Msg {
    match m {
        Material::Mylar => Msg::MaterialMylar,
        Material::Kapton => Msg::MaterialKapton,
        Material::Steel => Msg::MaterialSteel,
    }
}

/// A parameter of the window: the sentence that names it and the text being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub key: &'static str,
    pub label: Msg,
    pub text: String,
}

/// The parameters of the leads of the round and of the rectangular openings: left empty, an opening takes the lead-in and the lead-out of every other one.
pub const SHAPE_LEAD_KEYS: [&str; 4] = [
    "lead_in_round_mm",
    "lead_out_round_mm",
    "lead_in_rect_mm",
    "lead_out_rect_mm",
];

/// The parameters of the layout (extra reductions, panes, panel and turn of its boards): the keys of the settings file, shown together.
pub const LAYOUT_KEYS: [&str; 14] = [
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
];

/// The sentence that names each of [`LAYOUT_KEYS`].
const LAYOUT_LABELS: [Msg; 14] = [
    Msg::ExtraRound,
    Msg::ExtraRect,
    Msg::ExtraObround,
    Msg::PaneFrom,
    Msg::PaneSize,
    Msg::PaneWeb,
    Msg::PanelColumns,
    Msg::PanelRows,
    Msg::PitchX,
    Msg::PitchY,
    Msg::PanelTurn,
    Msg::TurnWhich,
    Msg::TurnCenterX,
    Msg::TurnCenterY,
];

/// The text of each of [`LAYOUT_KEYS`] for a layout.
fn layout_texts(l: &Layout) -> [String; 14] {
    let opt = |v: Option<f64>| v.map(|v| v.to_string()).unwrap_or_default();
    [
        l.extra_round_mm.to_string(),
        l.extra_rect_mm.to_string(),
        l.extra_obround_mm.to_string(),
        l.pane_min_mm.to_string(),
        l.pane_mm.to_string(),
        l.pane_web_mm.to_string(),
        l.panel_columns.to_string(),
        l.panel_rows.to_string(),
        l.panel_pitch_x_mm.to_string(),
        l.panel_pitch_y_mm.to_string(),
        l.turn_deg.to_string(),
        l.turn_every.name().to_string(),
        opt(l.turn_center_x_mm),
        opt(l.turn_center_y_mm),
    ]
}

/// The parameters the window offers, in the order they are shown: the four of the profile of the material, the feed and the power of the laser, and then how the contours are cut
/// (the leads, the wait of the laser and the passes) and where (the origin and the bed, both empty for none). Their starting values are those of the command line.
pub fn default_fields(material: Material) -> Vec<Field> {
    let p = Profile::of(material);
    let f = |key: &'static str, label: Msg, text: String| Field { key, label, text };
    vec![
        f("thickness_mm", Msg::Thickness, p.thickness_mm.to_string()),
        f("shrink_percent", Msg::Shrink, p.shrink_percent.to_string()),
        f(
            "corner_radius_mm",
            Msg::CornerRadius,
            p.corner_radius_mm.to_string(),
        ),
        f("kerf_mm", Msg::Kerf, p.kerf_mm.to_string()),
        f("feed", Msg::Feed, "600".to_string()),
        f("smax", Msg::LaserPower, "1000".to_string()),
        f(
            "lead_in_mm",
            Msg::LeadIn,
            config::DEFAULT_LEAD_MM.to_string(),
        ),
        f(
            "lead_out_mm",
            Msg::LeadOut,
            config::DEFAULT_LEAD_MM.to_string(),
        ),
        f("lead_in_round_mm", Msg::LeadInRound, String::new()),
        f("lead_out_round_mm", Msg::LeadOutRound, String::new()),
        f("lead_in_rect_mm", Msg::LeadInRect, String::new()),
        f("lead_out_rect_mm", Msg::LeadOutRect, String::new()),
        f("laser_wait_s", Msg::LaserWait, "0".to_string()),
        f("passes", Msg::Passes, "1".to_string()),
        f("origin_x", Msg::OriginX, String::new()),
        f("origin_y", Msg::OriginY, String::new()),
        f("bed_width", Msg::BedWidth, String::new()),
        f("bed_height", Msg::BedHeight, String::new()),
    ]
    .into_iter()
    .chain(
        LAYOUT_KEYS
            .into_iter()
            .zip(LAYOUT_LABELS)
            .zip(layout_texts(&Layout::default()))
            .map(|((key, label), text)| f(key, label, text)),
    )
    .collect()
}

/// The parameters of the material and of the laser, the first of the list: every one is a number that must be there.
const PROFILE_KEYS: [&str; 6] = [
    "thickness_mm",
    "shrink_percent",
    "corner_radius_mm",
    "kerf_mm",
    "feed",
    "smax",
];

/// How the contours are cut and where, as the options of `convert` say it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CutOptions {
    pub leads: FormLeads,
    pub laser_wait_s: f64,
    pub passes: u32,
    /// Where the lower-left corner of the openings goes (`--origin`).
    pub origin: Option<(f64, f64)>,
    /// The width and the height of the bed the head may not leave (`--bed`).
    pub bed: Option<(f64, f64)>,
}

/// What the window last said to the person.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ready,
    Computed {
        openings: usize,
        weak: usize,
    },
    Exported {
        file: String,
    },
    NoLayer,
    Failed(String),
    Incomplete(usize),
    /// The reader doubts that the shapes are the whole layer or have its size (cut short, other units).
    Doubtful,
    /// The file says it is a layer of another function than paste.
    NotPaste(String),
    /// Openings that lie inside another one.
    Enclosed(usize),
    /// The output is a layer or a drill file of a board.
    FileNotOurs {
        file: String,
    },
    Weak(usize),
    BadValue {
        label: Msg,
        why: String,
    },
    SameFile,
    /// The head would leave the bed: the first point outside it and the size of the bed.
    OutsideBed {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
    /// A paste layer of the job of a project was opened.
    ProjectOpened {
        name: String,
        layers: usize,
    },
    /// The stencil was kept in the branch of the program.
    ProjectSaved {
        file: String,
    },
    /// The stencils of the project were made from an older job.
    ProjectStale {
        name: String,
    },
    NoProject,
    /// Another program saved the project since it was read here: nothing was written.
    ProjectChanged {
        name: String,
    },
    SheetsRead {
        count: usize,
        file: String,
    },
    /// A settings file was read.
    ConfigRead {
        file: String,
    },
    /// The openings were written as a drawing; `left_out` obround ones are not in it.
    Drawn {
        file: String,
        openings: usize,
        left_out: usize,
    },
    /// A drawing is never written over a file that exists.
    DrawingExists {
        file: String,
    },
    /// A drawing has no origin and no bed.
    DrawingPlacement,
    /// The output is the settings file or a table that the stencil was made with.
    InputFile,
}

impl Status {
    /// The sentence, in the language of the person.
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Status::Ready => Msg::Ready.tr(lang).to_string(),
            Status::Computed { openings, weak } => {
                let (openings, weak) = (openings.to_string(), weak.to_string());
                fill(Msg::Computed.tr(lang), &[openings.as_str(), weak.as_str()])
            }
            Status::Exported { file } => fill(Msg::Exported.tr(lang), &[file.as_str()]),
            Status::NoLayer => Msg::NoLayer.tr(lang).to_string(),
            Status::Failed(why) => fill(Msg::Failed.tr(lang), &[reasons::say(why, lang).as_str()]),
            Status::Incomplete(n) => fill(Msg::Incomplete.tr(lang), &[n.to_string().as_str()]),
            Status::Doubtful => Msg::DoubtfulBlocked.tr(lang).to_string(),
            Status::NotPaste(function) => fill(Msg::NotPasteBlocked.tr(lang), &[function.as_str()]),
            Status::Enclosed(n) => fill(Msg::EnclosedBlocked.tr(lang), &[n.to_string().as_str()]),
            Status::FileNotOurs { file } => fill(Msg::FileNotOurs.tr(lang), &[file.as_str()]),
            Status::Weak(n) => fill(Msg::Weak.tr(lang), &[n.to_string().as_str()]),
            Status::BadValue { label, why } => fill(
                Msg::BadValue.tr(lang),
                &[label.tr(lang), reasons::say(why, lang).as_str()],
            ),
            Status::SameFile => Msg::SameFile.tr(lang).to_string(),
            Status::OutsideBed {
                x,
                y,
                width,
                height,
            } => fill(
                Msg::OutsideBed.tr(lang),
                &[
                    format!("{x:.3}").as_str(),
                    format!("{y:.3}").as_str(),
                    width.to_string().as_str(),
                    height.to_string().as_str(),
                ],
            ),
            Status::ProjectOpened { name, layers } => fill(
                Msg::ProjectOpened.tr(lang),
                &[name.as_str(), layers.to_string().as_str()],
            ),
            Status::ProjectSaved { file } => fill(Msg::ProjectSaved.tr(lang), &[file.as_str()]),
            Status::ProjectStale { name } => fill(Msg::ProjectStale.tr(lang), &[name.as_str()]),
            Status::NoProject => Msg::NoProject.tr(lang).to_string(),
            Status::ProjectChanged { name } => {
                Said(S::ChangedOnDisk, vec![name.clone()]).text(lang.code())
            }
            Status::SheetsRead { count, file } => fill(
                Msg::SheetsRead.tr(lang),
                &[count.to_string().as_str(), file.as_str()],
            ),
            Status::ConfigRead { file } => fill(Msg::ConfigRead.tr(lang), &[file.as_str()]),
            Status::Drawn {
                file,
                openings,
                left_out,
            } => {
                let drawn = fill(
                    Msg::Drawn.tr(lang),
                    &[openings.to_string().as_str(), file.as_str()],
                );
                if *left_out == 0 {
                    drawn
                } else {
                    let left = fill(Msg::LeftOut.tr(lang), &[left_out.to_string().as_str()]);
                    format!("{drawn}. {left}")
                }
            }
            Status::DrawingExists { file } => fill(Msg::DrawingExists.tr(lang), &[file.as_str()]),
            Status::DrawingPlacement => Msg::DrawingPlacement.tr(lang).to_string(),
            Status::InputFile => Msg::InputFile.tr(lang).to_string(),
        }
    }

    /// Whether the sentence is a problem or a warning (the window shows it in another colour).
    pub fn is_problem(&self) -> bool {
        !matches!(
            self,
            Status::Ready
                | Status::Computed { .. }
                | Status::Exported { .. }
                | Status::ProjectOpened { .. }
                | Status::ProjectSaved { .. }
                | Status::SheetsRead { .. }
                | Status::ConfigRead { .. }
                | Status::Drawn { .. }
        )
    }
}

/// The files the window is asked to open by the command line, the settings file first: no arguments, `gui [LAYER] [--config FILE]`, or a single file given by the system to open.
/// `None` when the arguments are a command.
pub fn window_files(args: &[String]) -> Option<Vec<PathBuf>> {
    match args {
        [] => Some(Vec::new()),
        [word, rest @ ..] if word == "gui" => {
            let (mut layer, mut settings) = (None, None);
            let mut rest = rest.iter();
            while let Some(arg) = rest.next() {
                if arg == "--config" {
                    if settings.replace(PathBuf::from(rest.next()?)).is_some() {
                        return None;
                    }
                } else if arg.starts_with('-') || layer.replace(PathBuf::from(arg)).is_some() {
                    return None;
                }
            }
            Some(settings.into_iter().chain(layer).collect())
        }
        [file]
            if !file.starts_with('-')
                && Path::new(file).extension().is_some()
                && Path::new(file).is_file() =>
        {
            Some(vec![PathBuf::from(file)])
        }
        _ => None,
    }
}

/// The paste layer that is open.
#[derive(Debug, Clone)]
pub struct Layer {
    pub path: PathBuf,
    pub name: String,
    /// The bytes of the file, kept for the hash that the G-code names its source with.
    pub bytes: Vec<u8>,
    pub openings: Vec<Opening>,
    /// The outlines of the openings that follow a polygon or a track at an angle (with `polygon_openings`).
    pub polygons: Vec<Ring>,
    /// What could not become an opening.
    pub notes: Vec<String>,
    /// What was opened as something a little different (`region_fit_percent`).
    pub approximated: Vec<String>,
    /// What the reader of the layer said, each line with its code (the lines `convert` prints).
    pub reader_notes: Vec<String>,
    /// The layer of the job of a project this one is.
    pub job: Option<JobFile>,
    /// Whether the reader doubts that the shapes are the whole layer or have this size (no end command, units supposed or maybe inches, and the like).
    pub doubtful: bool,
    /// What the attribute `.FileFunction` of the file says when it is not a paste layer (`Copper`, `Legend`...).
    pub other_function: Option<String>,
    /// The side the file says its paste layer is of: `Some(true)` the bottom, `Some(false)` the top.
    pub bottom: Option<bool>,
}

/// The window.
pub struct Window {
    pub lang: Lang,
    pub material: Material,
    pub fields: Vec<Field>,
    /// The stencil of the bottom side: the layer is seen from the other face.
    pub mirror: bool,
    /// Write although an opening will not release the paste or part of the layer could not become an opening.
    pub force: bool,
    pub layer: Option<Layer>,
    /// The sheet of the crib that was chosen: its thickness, reduction, kerf and ratio limits replace those of the material.
    pub sheet: Option<SheetSpec>,
    /// The pads as drawn (mirrored when asked), before the shrink.
    pub openings: Vec<Opening>,
    /// The polygons as drawn (mirrored when asked), before the shrink; their places come after those of `openings` in `cuts`, `weak` and `ratios`.
    pub polygons: Vec<Ring>,
    /// The closed paths to cut, one for each opening and then one for each polygon, in the same order.
    pub cuts: Vec<CutPath>,
    /// The places in `cuts` of those that will not release the paste (an opening, or a polygon after the openings).
    pub weak: Vec<usize>,
    /// The ratios of each opening and then of each polygon as the paste sees them (shrunk), in the same order as `cuts`.
    pub ratios: Vec<Ratios>,
    pub status: Status,
    pub viewport: Viewport,
    /// The project whose job is open.
    pub project: Option<PathBuf>,
    /// The paste layers of that job.
    pub job_layers: Vec<JobFile>,
    /// What the last write to the project says besides that it was kept (a signature that it removed).
    pub notices: Vec<String>,
    /// The sheets of the table of sheets that was read, to choose one.
    pub sheets: Vec<SheetSpec>,
    /// How many openings repeat another one (same form, size and place) and are left out, as the command line does.
    pub duplicates: usize,
    /// What a person has to agree to before the stencil is written into the project; `None` while nothing is asked.
    pub pending: Option<Vec<Said>>,
    /// The project a write was refused for because another program saved it meanwhile, until the person chooses what to do.
    pub changed: Option<PathBuf>,
    /// The mark of the project when it was read or written here: what another program saved since then is not written over.
    seen: Option<String>,
    /// The copy of the project that waits for the answer of the person, with the project and the mark to go back to.
    copy_asked: Option<(PathBuf, PathBuf, Option<String>)>,
    /// The settings in force: those of the settings file that was read, the defaults of the command otherwise.
    pub config: config::Settings,
    /// The name of the settings file that was read.
    pub config_file: Option<String>,
    /// The pairs of openings whose web is narrower than `min_web_mm`, by their numbers (from 1), as the command warns of them.
    pub webs: Vec<NarrowWeb>,
    /// How many openings lie inside another one.
    enclosed: usize,
    /// The estimated time of the last G-code written, when the settings give the speed of the moves with the laser off.
    pub estimate: Option<String>,
    /// The settings file and the tables that were read: none of them may be written over.
    read_files: Vec<PathBuf>,
}

impl Drop for Window {
    /// The program is closed while the question about a copy waits: the copy was never agreed to, so it is not left behind.
    fn drop(&mut self) {
        self.undo_copy();
    }
}

impl Window {
    pub fn new(lang: Lang) -> Window {
        let material = Material::Mylar;
        Window {
            lang,
            material,
            fields: default_fields(material),
            mirror: false,
            force: false,
            layer: None,
            sheet: None,
            openings: Vec::new(),
            polygons: Vec::new(),
            cuts: Vec::new(),
            weak: Vec::new(),
            ratios: Vec::new(),
            status: Status::Ready,
            viewport: Viewport::default(),
            project: None,
            job_layers: Vec::new(),
            notices: Vec::new(),
            sheets: Vec::new(),
            duplicates: 0,
            pending: None,
            changed: None,
            seen: None,
            copy_asked: None,
            config: config::Settings::default(),
            config_file: None,
            webs: Vec::new(),
            enclosed: 0,
            estimate: None,
            read_files: Vec::new(),
        }
    }

    /// The profile, the feed and the power of the laser from the values typed in the parameters. A value that is not valid says which parameter it is.
    pub fn params(&self) -> Result<(Profile, f64, u32), Status> {
        let mut p = Profile::of(self.material);
        let (mut feed, mut smax) = (600.0, 1000.0);
        for f in self.fields.iter().filter(|f| PROFILE_KEYS.contains(&f.key)) {
            let v = f
                .text
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| Status::BadValue {
                    label: f.label,
                    why: fill(Msg::NotANumber.tr(self.lang), &[f.text.trim()]),
                })?;
            match f.key {
                "thickness_mm" => p.thickness_mm = v,
                "shrink_percent" => p.shrink_percent = v,
                "corner_radius_mm" => p.corner_radius_mm = v,
                "kerf_mm" => p.kerf_mm = v,
                "feed" => feed = v,
                _ => smax = v,
            }
        }
        if let Some(s) = &self.sheet {
            p.reduction_mm = s.reduction_mm;
        }
        p.validate().map_err(Status::Failed)?;
        if !(1.0..=100_000.0).contains(&smax) || smax.fract() != 0.0 {
            return Err(Status::BadValue {
                label: Msg::LaserPower,
                why: fill(Msg::PowerRange.tr(self.lang), &[smax.to_string().as_str()]),
            });
        }
        Ok((p, feed, smax as u32))
    }

    /// The place of a parameter in `fields`.
    pub fn field_index(&self, key: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.key == key)
    }

    fn field(&self, key: &str) -> (Msg, &str) {
        self.fields
            .iter()
            .find(|f| f.key == key)
            .map_or((Msg::Parameters, ""), |f| (f.label, f.text.trim()))
    }

    /// A value read by one of the readers of the settings, so that the window takes exactly what the command line takes.
    fn read<T>(
        &self,
        key: &str,
        name: &str,
        reader: impl Fn(&str, &str) -> Result<T, String>,
    ) -> Result<T, Status> {
        let (label, text) = self.field(key);
        reader(name, text).map_err(|why| Status::BadValue { label, why })
    }

    /// Two values that are given together or not at all.
    fn pair(&self, first: &str, second: &str) -> Result<Option<(f64, f64)>, Status> {
        let read = |key: &str| {
            let (label, text) = self.field(key);
            text.parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| Status::BadValue {
                    label,
                    why: if text.is_empty() {
                        Msg::BothOrNone.tr(self.lang).to_string()
                    } else {
                        fill(Msg::NotANumber.tr(self.lang), &[text])
                    },
                })
        };
        if self.field(first).1.is_empty() && self.field(second).1.is_empty() {
            return Ok(None);
        }
        Ok(Some((read(first)?, read(second)?)))
    }

    /// The leads, the wait of the laser, the passes, the origin and the bed from the values typed, with the limits of the command line (the feed is checked here too).
    pub fn cut_options(&self) -> Result<CutOptions, Status> {
        self.read("feed", "feed", config::parse_feed)?;
        let lead = |key: &str, name: &str| self.read(key, name, config::parse_lead);
        let general = Lead {
            in_mm: lead("lead_in_mm", "lead-in")?,
            out_mm: lead("lead_out_mm", "lead-out")?,
        };
        // a lead of one form that is not given is the one of every other opening
        let of_form = |key: &str, name: &str, other: f64| {
            if self.field(key).1.is_empty() {
                Ok(other)
            } else {
                lead(key, name)
            }
        };
        let leads = FormLeads {
            general,
            round: Lead {
                in_mm: of_form("lead_in_round_mm", "lead-in-round", general.in_mm)?,
                out_mm: of_form("lead_out_round_mm", "lead-out-round", general.out_mm)?,
            },
            rect: Lead {
                in_mm: of_form("lead_in_rect_mm", "lead-in-rect", general.in_mm)?,
                out_mm: of_form("lead_out_rect_mm", "lead-out-rect", general.out_mm)?,
            },
        };
        let laser_wait_s = self.read("laser_wait_s", "laser wait", config::parse_wait)?;
        let passes = self.read("passes", "passes", config::parse_passes)?;
        let origin = self.pair("origin_x", "origin_y")?;
        let bed = self.pair("bed_width", "bed_height")?;
        if bed.is_some_and(|b| b.0 <= 0.0 || b.1 <= 0.0) {
            return Err(Status::BadValue {
                label: Msg::BedWidth,
                why: Msg::BedSize.tr(self.lang).to_string(),
            });
        }
        Ok(CutOptions {
            leads,
            laser_wait_s,
            passes,
            origin,
            bed,
        })
    }

    /// The layout from the values typed, read as the settings file reads them; an empty one keeps its default.
    pub fn layout(&self) -> Result<Layout, Status> {
        let mut layout = Layout::default();
        for key in LAYOUT_KEYS {
            let (label, text) = self.field(key);
            if !text.is_empty() {
                config::layout_key(&mut layout, key, text)
                    .map_err(|why| Status::BadValue { label, why })?;
            }
        }
        layout.validate().map_err(Status::Failed)?;
        Ok(layout)
    }

    /// Changes the text of a parameter and works the stencil out again.
    pub fn set_field(&mut self, index: usize, text: String) {
        if let Some(f) = self.fields.get_mut(index) {
            if f.text != text {
                f.text = text;
                self.update();
            }
        }
    }

    /// Chooses a material: its thickness, shrink, corner radius and kerf replace the four values typed (the feed and the power stay).
    pub fn set_material(&mut self, material: Material) {
        self.material = material;
        let fresh = default_fields(material);
        for (f, n) in self.fields.iter_mut().zip(fresh).take(4) {
            f.text = n.text;
        }
        // a sheet that was chosen keeps its figures over those of the material
        if let Some(s) = self.sheet.clone() {
            self.put_sheet_in_fields(&s);
        }
        self.update();
    }

    /// The ratio limits in force: those of the sheet when one was chosen (a limit of 0 leaves the one of the settings), those of the settings otherwise.
    pub fn limits(&self) -> Limits {
        let base = self.config.limits();
        match &self.sheet {
            Some(s) => s.limits(base).unwrap_or(base),
            None => base,
        }
    }

    /// Reads a settings file (`stencil.cfg`) the way `--config` of the command does: the same keys, ranges and refusals, with the sheet it names. Its values replace the
    /// feed, the power, the leads, the wait and the passes of the parameters. A file that is refused changes nothing.
    pub fn load_config(&mut self, path: &Path) -> bool {
        match self.apply_config(path) {
            Ok(()) => true,
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    fn apply_config(&mut self, path: &Path) -> Result<(), String> {
        let shown = path.display().to_string();
        let text = fs::read_to_string(path).map_err(|e| format!("{shown}: {e}"))?;
        let settings = config::parse(&text).map_err(|e| format!("{shown}: {e}"))?;
        let chosen = match config::sheet_choice(&text) {
            (Some(file), Some(name)) => {
                let sheet = sheet_from_file(&file, &name)?;
                sheet.limits(settings.limits())?;
                Some((sheets_from_file(&file)?, sheet, PathBuf::from(file)))
            }
            (None, None) => {
                // a sheet chosen in the window stays, with the limits of this file under it
                if let Some(s) = &self.sheet {
                    s.limits(settings.limits())?;
                }
                None
            }
            _ => {
                return Err(
                    "the sheet file and the sheet name go together (sheet_file and sheet_name)"
                        .into(),
                )
            }
        };
        // the shapes of the layer that is open depend on `region_fit_percent` and on how it is composed
        let layer = match &self.layer {
            Some(old) => {
                let mut layer = paste_from_bytes_with(
                    &old.path,
                    &old.name,
                    old.bytes.clone(),
                    &settings.shape_rules(),
                )?;
                layer.job = old.job.clone();
                Some(layer)
            }
            None => None,
        };
        let text_of = |v: Option<f64>| v.map(|v| v.to_string()).unwrap_or_default();
        let values = [
            ("feed", settings.feed_mm_min.to_string()),
            ("smax", settings.smax.to_string()),
            ("lead_in_mm", settings.lead_in_mm.to_string()),
            ("lead_out_mm", settings.lead_out_mm.to_string()),
            ("lead_in_round_mm", text_of(settings.lead_in_round_mm)),
            ("lead_out_round_mm", text_of(settings.lead_out_round_mm)),
            ("lead_in_rect_mm", text_of(settings.lead_in_rect_mm)),
            ("lead_out_rect_mm", text_of(settings.lead_out_rect_mm)),
            ("laser_wait_s", settings.laser_wait_s.to_string()),
            ("passes", settings.passes.to_string()),
        ];
        let layout = LAYOUT_KEYS.into_iter().zip(layout_texts(&settings.layout));
        for (key, value) in values.into_iter().chain(layout) {
            if let Some(k) = self.field_index(key) {
                self.fields[k].text = value;
            }
        }
        if let Some(lang) = settings.language {
            self.lang = lang;
        }
        self.config = settings;
        self.config_file = Some(name_of(path));
        self.read_files.push(path.to_path_buf());
        if let Some((sheets, sheet, file)) = chosen {
            self.put_sheet_in_fields(&sheet);
            self.sheets = sheets;
            self.sheet = Some(sheet);
            self.read_files.push(file);
        }
        self.pending = None;
        self.estimate = None;
        let file = name_of(path);
        if layer.is_some() {
            self.clear_drawing();
            self.layer = layer;
            self.update();
            if matches!(self.status, Status::Computed { .. }) {
                self.status = Status::ConfigRead { file };
            }
        } else {
            self.status = Status::ConfigRead { file };
        }
        Ok(())
    }

    /// The line that says which settings file is in force and the values of it that have no box of their own; `None` when no file was read.
    pub fn config_text(&self) -> Option<String> {
        let file = self.config_file.as_ref()?;
        let c = &self.config;
        Some(fill(
            Msg::ConfigLine.tr(self.lang),
            &[
                file.as_str(),
                c.min_web_mm.to_string().as_str(),
                c.min_aspect.to_string().as_str(),
                c.min_area.to_string().as_str(),
                c.region_fit_percent.to_string().as_str(),
            ],
        ))
    }

    /// The warnings about the layer that is open, in the language chosen: it may be cut short or in other units, or its file says it is not a paste layer. Empty when there are none.
    pub fn layer_warnings(&self) -> Vec<String> {
        let Some(layer) = &self.layer else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if layer.doubtful {
            out.push(Msg::LayerDoubtful.tr(self.lang).to_string());
        }
        if let Some(function) = &layer.other_function {
            out.push(fill(Msg::LayerNotPaste.tr(self.lang), &[function.as_str()]));
        }
        match layer.bottom {
            Some(true) if !self.mirror => {
                out.push(Msg::BottomNotMirrored.tr(self.lang).to_string())
            }
            Some(false) if self.mirror => out.push(Msg::TopMirrored.tr(self.lang).to_string()),
            _ => {}
        }
        out
    }

    /// The warning of the narrow webs in the language chosen: first how many pairs there are, then at most `count` of them by the numbers of their openings. Empty when there are none.
    pub fn web_texts(&self, count: usize) -> Vec<String> {
        if self.webs.is_empty() {
            return Vec::new();
        }
        let mut out = vec![fill(
            Msg::WebsSummary.tr(self.lang),
            &[
                self.webs.len().to_string().as_str(),
                self.config.min_web_mm.to_string().as_str(),
            ],
        )];
        for w in self.webs.iter().take(count) {
            let (first, second) = (w.first.to_string(), w.second.to_string());
            out.push(if w.web_mm <= 0.0 {
                fill(
                    Msg::WebTouch.tr(self.lang),
                    &[first.as_str(), second.as_str()],
                )
            } else {
                fill(
                    Msg::WebNarrow.tr(self.lang),
                    &[
                        first.as_str(),
                        second.as_str(),
                        format!("{:.3}", w.web_mm).as_str(),
                    ],
                )
            });
        }
        out
    }

    fn put_sheet_in_fields(&mut self, s: &SheetSpec) {
        let had_kerf = self.sheet.as_ref().is_some_and(|old| old.kerf_mm > 0.0);
        let of_material = default_fields(self.material)
            .into_iter()
            .find(|f| f.key == "kerf_mm")
            .map(|f| f.text)
            .unwrap_or_default();
        for f in &mut self.fields {
            match f.key {
                "thickness_mm" => f.text = s.thickness_mm.to_string(),
                "shrink_percent" => f.text = "0".to_string(),
                // a sheet that takes its kerf from a laser of the crib leaves the kerf of the material
                "kerf_mm" if s.kerf_mm > 0.0 => f.text = s.kerf_mm.to_string(),
                // not the kerf of the sheet that was chosen before
                "kerf_mm" if had_kerf => f.text = of_material.clone(),
                _ => {}
            }
        }
    }

    /// Chooses a sheet of the crib (or none): its thickness, kerf and reduction replace the values of the material, and the limits of its ratios replace the defaults. A sheet whose
    /// limits this program cannot take is refused and the old one stays.
    pub fn set_sheet(&mut self, sheet: Option<SheetSpec>) -> bool {
        if let Some(s) = &sheet {
            if let Err(why) = s.limits(self.config.limits()) {
                self.status = Status::Failed(why);
                return false;
            }
        }
        match sheet {
            Some(s) => {
                self.put_sheet_in_fields(&s);
                self.sheet = Some(s);
            }
            None => {
                self.sheet = None;
                let fresh = default_fields(self.material);
                for (f, n) in self.fields.iter_mut().zip(fresh).take(4) {
                    f.text = n.text;
                }
            }
        }
        self.update();
        true
    }

    /// Reads the table of sheets in `file` (with the limits of the crib reader) and chooses the sheet called `name`; the status says what went wrong.
    pub fn load_sheet(&mut self, file: &str, name: &str) -> bool {
        match sheet_from_file(file, name) {
            Ok(s) => {
                self.read_files.push(PathBuf::from(file));
                self.set_sheet(Some(s))
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// The sentence that says which sheet is chosen and its figures, in the language of the person; `None` when no sheet is chosen.
    pub fn sheet_text(&self) -> Option<String> {
        let s = self.sheet.as_ref()?;
        let kerf = self
            .fields
            .iter()
            .find(|f| f.key == "kerf_mm")
            .map(|f| f.text.trim().to_string())
            .unwrap_or_default();
        Some(fill(
            Msg::SheetLine.tr(self.lang),
            &[
                s.name.as_str(),
                s.thickness_mm.to_string().as_str(),
                s.reduction_mm.to_string().as_str(),
                kerf.as_str(),
            ],
        ))
    }

    /// Mirrors the stencil (the bottom side) or not.
    pub fn set_mirror(&mut self, mirror: bool) {
        self.mirror = mirror;
        self.update();
    }

    /// Switches "write anyway" on or off.
    pub fn set_force(&mut self, force: bool) {
        self.force = force;
        self.update();
    }

    /// The box of the picture: every pad.
    fn extent(&self) -> Option<((f64, f64), (f64, f64))> {
        let mut lo = (f64::INFINITY, f64::INFINITY);
        let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for o in &self.openings {
            lo = (lo.0.min(o.x - o.w / 2.0), lo.1.min(o.y - o.h / 2.0));
            hi = (hi.0.max(o.x + o.w / 2.0), hi.1.max(o.y + o.h / 2.0));
        }
        for ring in &self.polygons {
            let (x0, y0, x1, y1) = polygon::bounds(ring);
            lo = (lo.0.min(x0), lo.1.min(y0));
            hi = (hi.0.max(x1), hi.1.max(y1));
        }
        (lo.0 <= hi.0 && lo.1 <= hi.1).then_some((lo, hi))
    }

    /// Shows the whole stencil in a picture of this size.
    pub fn fit(&mut self, width_px: f64, height_px: f64) {
        if let Some((lo, hi)) = self.extent() {
            self.viewport = Viewport::fit(lo, hi, width_px, height_px, 24.0);
        }
    }

    /// Reads a table of sheets so that one can be chosen; the sheet that was chosen stays until another one is.
    pub fn load_sheet_table(&mut self, path: &Path) -> bool {
        match sheets_from_file(&path.to_string_lossy()) {
            Ok(sheets) => {
                self.status = Status::SheetsRead {
                    count: sheets.len(),
                    file: name_of(path),
                };
                self.sheets = sheets;
                self.read_files.push(path.to_path_buf());
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Chooses the sheet of the table at `index`, or the material alone with `None`.
    pub fn choose_sheet(&mut self, index: Option<usize>) -> bool {
        match index {
            None => self.set_sheet(None),
            Some(i) => match self.sheets.get(i).cloned() {
                Some(s) => self.set_sheet(Some(s)),
                None => false,
            },
        }
    }

    /// Opens the first paste layer of the job of a project, and says when the stencils kept in it are out of date. The old layer stays open when the job cannot be used.
    pub fn open_project(&mut self, path: &Path) -> bool {
        // the mark is taken before the layers are read: what is saved after it is not written over
        let read = suiteview::view(path, eh3dfile::KIT.branch).and_then(|view| {
            let layers = eh3dfile::paste_layers(path)?;
            Ok((view.own_hash, layers, suite::state(&eh3dfile::KIT, path)?))
        });
        match read {
            Ok((mark, layers, state)) => {
                self.undo_copy();
                let before = (self.project.take(), std::mem::take(&mut self.job_layers));
                self.project = Some(path.to_path_buf());
                self.job_layers = layers;
                self.notices.clear();
                self.pending = None;
                if !self.choose_job_layer(0) {
                    (self.project, self.job_layers) = before;
                    return false;
                }
                self.seen = mark;
                self.changed = None;
                let name = name_of(path);
                if state.out_of_date {
                    self.status = Status::ProjectStale { name };
                } else if matches!(self.status, Status::Computed { .. }) {
                    self.status = Status::ProjectOpened {
                        name,
                        layers: self.job_layers.len(),
                    };
                }
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Works with the paste layer of the job at `index` (the top and the bottom side are two layers).
    pub fn choose_job_layer(&mut self, index: usize) -> bool {
        self.undo_copy();
        let (Some(project), Some(file)) = (&self.project, self.job_layers.get(index)) else {
            return false;
        };
        // the stencil is suggested next to the project, with the name of the layer
        let beside = project.with_file_name(file.file_name());
        let rules = self.config.shape_rules();
        match paste_from_bytes_with(&beside, file.file_name(), file.bytes.clone(), &rules) {
            Ok(mut layer) => {
                self.pending = None;
                layer.job = Some(file.clone());
                let rel = |l: &Layer| l.job.as_ref().map(|j| j.rel.clone());
                if self.layer.as_ref().and_then(rel) != rel(&layer) {
                    self.forget_choices();
                    self.clear_drawing();
                }
                self.layer = Some(layer);
                self.update();
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Reads again the project that another program saved, with the same paste layer when the job still has it.
    pub fn reopen_project(&mut self) -> bool {
        let Some(path) = self.changed.take() else {
            return false;
        };
        let layer = self
            .layer
            .as_ref()
            .and_then(|l| l.job.as_ref())
            .map(|f| f.rel.clone());
        if !self.open_project(&path) {
            self.changed = Some(path);
            return false;
        }
        let at = self
            .job_layers
            .iter()
            .position(|f| Some(&f.rel) == layer.as_ref());
        if let Some(at) = at.filter(|at| *at != 0) {
            self.choose_job_layer(at);
        }
        true
    }

    /// What writing the stencil into the project would take away: its signature, or the one of the branch of this program. Refused when another
    /// program saved the project since the mark `seen` was taken.
    fn signature_warnings(project: &Path, seen: Option<&str>) -> Result<Vec<Said>, String> {
        suiteview::warnings(project, Some(project), seen, eh3dfile::KIT.branch)
    }

    /// The mark of the project as it is now.
    fn mark_of(project: &Path) -> Option<String> {
        suiteview::view(project, eh3dfile::KIT.branch)
            .ok()
            .and_then(|view| view.own_hash)
    }

    /// A write that failed. When the reason is that another program saved the project, it is said in the language of the window and
    /// the window offers to read it again or to save under another name.
    fn refused(&mut self, project: &Path, why: String) {
        if suiteview::is_changed_refusal(&why) {
            self.changed = Some(project.to_path_buf());
            self.status = Status::ProjectChanged {
                name: project
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            };
        } else {
            self.status = Status::Failed(why);
        }
    }

    /// The person closed the notice of a project that another program saved: nothing is read and nothing is written.
    pub fn dismiss_changed(&mut self) {
        self.changed = None;
    }

    /// Keeps the stencil in a copy of the project under another name, with every branch as it is now: the way out when another program saved
    /// the project meanwhile. A file that is there is never written over.
    pub fn save_project_as(&mut self, target: &Path) -> bool {
        let Some(from) = self.project.clone() else {
            self.status = Status::NoProject;
            return false;
        };
        let target = suiteview::with_extension(target);
        if !suiteview::is_project(&target) {
            self.status = Status::Failed(S::NeedExtension.tr(self.lang.code()).to_string());
            return false;
        }
        if target.exists() {
            let name = target.display().to_string();
            self.status = Status::Failed(fill(Msg::ProjectExists.tr(self.lang), &[name.as_str()]));
            return false;
        }
        if let Err(why) = suiteview::copy_project(&from, &target) {
            self.status = Status::Failed(why);
            return false;
        }
        let before = self.seen.clone();
        self.project = Some(target.clone());
        self.seen = Self::mark_of(&target);
        if self.save_project() {
            return true;
        }
        if self.pending.is_some() {
            // the copy stays only if the person agrees
            self.copy_asked = Some((target, from, before));
            return true;
        }
        // a copy that could not be written to is not left behind
        let _ = fs::remove_file(&target);
        self.project = Some(from);
        self.seen = before;
        self.changed = None;
        false
    }

    /// Keeps the stencil of the layer of the job in the project, but asks first (`pending`) when writing would remove a signature: nothing is written until
    /// [`Window::confirm_save`].
    pub fn save_project(&mut self) -> bool {
        self.pending = None;
        self.changed = None;
        let (Some(project), Some(_)) = (
            self.project.clone(),
            self.layer.as_ref().and_then(|l| l.job.as_ref()),
        ) else {
            self.status = Status::NoProject;
            return false;
        };
        match Self::signature_warnings(&project, self.seen.as_deref()) {
            Ok(asked) if asked.is_empty() => self.write_project(),
            Ok(asked) => {
                self.pending = Some(asked);
                false
            }
            Err(why) => {
                self.refused(&project, why);
                false
            }
        }
    }

    /// The person agreed: the stencil is written. Nothing happens when nothing was asked.
    pub fn confirm_save(&mut self) -> bool {
        if self.pending.take().is_none() {
            return false;
        }
        let written = self.write_project();
        if written {
            self.copy_asked = None;
        } else {
            self.undo_copy();
        }
        written
    }

    /// The person did not agree: the project stays as it is.
    pub fn cancel_save(&mut self) {
        self.pending = None;
        self.undo_copy();
    }

    /// Makes the G-code of the layer of the job and keeps it in the branch `stencilcam/` of the project. What stops an export stops this too.
    fn write_project(&mut self) -> bool {
        let (Some(project), Some(job)) = (
            self.project.clone(),
            self.layer.as_ref().and_then(|l| l.job.clone()),
        ) else {
            self.status = Status::NoProject;
            return false;
        };
        let name = eh3dfile::result_name(&self.job_layers, &job, "nc");
        let dir = match eh3dfile::scratch_dir() {
            Ok(dir) => dir,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let out = dir.join(&name);
        let made = self.export(&out);
        let bytes = if made { fs::read(&out).ok() } else { None };
        let _ = fs::remove_dir_all(&dir);
        let Some(bytes) = bytes else {
            return false;
        };
        // the person may have taken long to answer, and the program takes time to make: the write looks at the project again
        let seen = self.seen.clone().unwrap_or_default();
        match eh3dfile::save_stencil_since(&project, &seen, &job, &name, bytes) {
            Ok(said) => {
                // a signature that the write removed is told in the words of the window
                let (words, other) = eh3d_project::suiteview::notices(&said);
                self.notices = words.iter().map(|w| w.text(self.lang.code())).collect();
                self.notices.extend(other);
                self.seen = Self::mark_of(&project);
                self.status = Status::ProjectSaved { file: name };
                true
            }
            Err(why) => {
                self.refused(&project, why);
                false
            }
        }
    }

    /// Opens a paste layer and works the stencil out. The old layer stays open when the new one cannot be read. A `.eh3d` project opens the paste layer of its job, a `.csv` file
    /// is read as a table of sheets and a `.cfg` file as the settings file.
    pub fn open(&mut self, path: &Path) -> bool {
        if suite::is_project(path) {
            return self.open_project(path);
        }
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("csv"))
        {
            return self.load_sheet_table(path);
        }
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("cfg"))
        {
            return self.load_config(path);
        }
        match read_paste_layer_with(path, self.lang, &self.config.shape_rules()) {
            Ok(layer) => {
                self.undo_copy();
                self.project = None;
                self.job_layers.clear();
                self.notices.clear();
                self.pending = None;
                self.changed = None;
                self.seen = None;
                self.forget_choices();
                self.clear_drawing();
                self.layer = Some(layer);
                self.update();
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Forgets the drawing of the layer that was open: a value that is not valid must not leave it on the screen for another one.
    fn clear_drawing(&mut self) {
        self.openings.clear();
        self.polygons.clear();
        self.cuts.clear();
        self.weak.clear();
        self.ratios.clear();
        self.duplicates = 0;
    }

    /// A copy made to keep the stencil, whose question was not answered with yes, is removed and the window goes back to the project.
    fn undo_copy(&mut self) {
        if let Some((copy, from, seen)) = self.copy_asked.take() {
            let _ = fs::remove_file(copy);
            self.project = Some(from);
            self.seen = seen;
            self.changed = None;
        }
    }

    /// "Write anyway" and the mirror were ticked for the layer that is open: another one does not inherit them. With no layer open yet they are for the one that comes.
    fn forget_choices(&mut self) {
        if self.layer.is_some() {
            self.force = false;
            self.mirror = false;
        }
    }

    /// What stops the stencil being written: parts of the layer that are not openings, or openings that will not release the paste. The box "write anyway" lifts it.
    fn blocker(&self) -> Option<Status> {
        if self.layer.as_ref().is_some_and(|l| cut_larger(&l.notes)) {
            return Some(Status::Failed(Msg::ClearNotCut.tr(self.lang).to_string()));
        }
        if self.force {
            return None;
        }
        let (incomplete, doubtful) = self.layer.as_ref().map(|l| (l.notes.len(), l.doubtful))?;
        if incomplete > 0 {
            return Some(Status::Incomplete(incomplete));
        }
        if doubtful {
            return Some(Status::Doubtful);
        }
        if let Some(function) = self.layer.as_ref().and_then(|l| l.other_function.clone()) {
            return Some(Status::NotPaste(function));
        }
        if self.enclosed > 0 {
            return Some(Status::Enclosed(self.enclosed));
        }
        (!self.weak.is_empty()).then_some(Status::Weak(self.weak.len()))
    }

    /// Works the openings, the cutting paths and the checks out with the parameters. Returns whether the paths could be made.
    pub fn update(&mut self) -> bool {
        self.webs.clear();
        self.estimate = None;
        self.enclosed = 0;
        if self.layer.is_none() {
            self.status = Status::NoLayer;
            return false;
        }
        let (p, _, _) = match self.params() {
            Ok(v) => v,
            Err(st) => {
                self.status = st;
                return false;
            }
        };
        if let Err(st) = self.cut_options() {
            self.status = st;
            return false;
        }
        let raw = self
            .layer
            .as_ref()
            .map(|l| l.openings.clone())
            .unwrap_or_default();
        // the same hole twice is cut once, as the command line does: the second burns the edge of the first
        let (unique, repeats) = deduplicated(&raw, 0.001);
        let raw = if repeats > 0 { unique } else { raw };
        self.duplicates = repeats;
        let rings = self
            .layer
            .as_ref()
            .map(|l| l.polygons.clone())
            .unwrap_or_default();
        // the panel, the turn for the bottom side and the shapes, in the order of the command line
        let layout = match self.layout() {
            Ok(v) => v,
            Err(st) => {
                self.openings.clear();
                self.polygons.clear();
                self.cuts.clear();
                self.weak.clear();
                self.ratios.clear();
                self.status = st;
                return false;
            }
        };
        let laid = layout.panel(&raw, &rings).and_then(|(raw, rings)| {
            let (raw, rings) = if self.mirror {
                polygon::mirrored_with(&raw, &rings)
            } else {
                (raw, rings)
            };
            Ok((layout.shaped(&raw, &p)?, rings))
        });
        (self.openings, self.polygons) = match laid {
            Ok(v) => v,
            Err(why) => {
                self.openings.clear();
                self.polygons.clear();
                self.cuts.clear();
                self.weak.clear();
                self.ratios.clear();
                self.status = Status::Failed(why);
                return false;
            }
        };
        self.cuts.clear();
        self.weak.clear();
        self.ratios.clear();
        let limits = self.limits();
        let shown: Result<Vec<Opening>, String> =
            self.openings.iter().map(|o| shrunk(o, &p)).collect();
        let shown_rings: Result<Vec<Ring>, String> = self
            .polygons
            .iter()
            .map(|r| polygon::shown(r, &p))
            .collect();
        let min_web = self.config.min_web_mm;
        let found = shown.and_then(|s| {
            let rings = shown_rings?;
            let webs = polygon::narrow_webs_with(&s, &rings, min_web);
            let mut all = s
                .iter()
                .map(|o| ratios(o, p.thickness_mm))
                .collect::<Result<Vec<_>, _>>()?;
            for ring in &rings {
                all.push(polygon::ratios(ring, p.thickness_mm)?);
            }
            let mut weak: Vec<usize> = weak_with(&s, p.thickness_mm, &limits)?
                .into_iter()
                .map(|(i, _)| i)
                .collect();
            weak.extend(
                polygon::weak_with(&rings, p.thickness_mm, &limits, s.len())?
                    .into_iter()
                    .map(|(i, _)| s.len() + i),
            );
            let inside = polygon::enclosed(&s, &rings).len();
            Ok((weak, all, webs, inside))
        });
        match found {
            Ok((list, all, webs, inside)) => {
                self.enclosed = inside;
                self.webs = webs;
                self.weak = list;
                self.ratios = all;
            }
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        }
        let cuts = paths(&self.openings, &p).and_then(|mut c| {
            polygon::paths(&self.polygons, &p).map(|rings| {
                c.extend(rings);
                c
            })
        });
        match cuts {
            Ok(cuts) => self.cuts = cuts,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        }
        self.status = self.blocker().unwrap_or(Status::Computed {
            openings: self.openings.len() + self.polygons.len(),
            weak: self.weak.len(),
        });
        true
    }

    /// The smallest aspect ratio and the smallest area ratio of the openings as the paste sees them; `None` when there are none.
    pub fn smallest_ratios(&self) -> Option<(f64, f64)> {
        let aspect = self.ratios.iter().map(|r| r.aspect).reduce(f64::min)?;
        let area = self.ratios.iter().map(|r| r.area).reduce(f64::min)?;
        Some((aspect, area))
    }

    /// The `count` openings with the lowest aspect ratio (then the lowest area ratio), by their places in `openings`, worst first.
    pub fn weakest(&self, count: usize) -> Vec<(usize, Ratios)> {
        let mut all: Vec<(usize, Ratios)> = self.ratios.iter().copied().enumerate().collect();
        all.sort_by(|a, b| {
            a.1.aspect
                .total_cmp(&b.1.aspect)
                .then(a.1.area.total_cmp(&b.1.area))
                .then(a.0.cmp(&b.0))
        });
        all.truncate(count);
        all
    }

    /// The sentences the window shows for the ratios, in the language chosen: the smallest ones, then the `count` weakest openings by their numbers (from 1). Empty when there are no openings.
    pub fn ratio_texts(&self, count: usize) -> Vec<String> {
        let Some((aspect, area)) = self.smallest_ratios() else {
            return Vec::new();
        };
        let mut out = vec![fill(
            Msg::RatiosSmallest.tr(self.lang),
            &[
                format!("{aspect:.2}").as_str(),
                format!("{area:.2}").as_str(),
            ],
        )];
        for (i, r) in self.weakest(count) {
            out.push(fill(
                Msg::RatiosLine.tr(self.lang),
                &[
                    (i + 1).to_string().as_str(),
                    format!("{:.2}", r.aspect).as_str(),
                    format!("{:.2}", r.area).as_str(),
                ],
            ));
        }
        out
    }

    /// The name suggested for a copy of the project under another name, next to it.
    pub fn suggested_project_copy(&self) -> Option<PathBuf> {
        let project = self.project.as_ref()?;
        let stem = project
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "job".to_string());
        Some(project.with_file_name(format!("{stem}-stencilcam.eh3d")))
    }

    /// The name suggested for the file of the stencil: the name of the layer with `.nc`, next to it.
    pub fn suggested_output(&self) -> Option<PathBuf> {
        self.layer.as_ref().map(|l| l.path.with_extension("nc"))
    }

    /// Writes the stencil: a drawing of the openings for a name that ends in `.dxf`, HP-GL for one that ends in `.plt` (whatever their case), laser G-code for any other. The
    /// file is the one `convert` writes with the same values: the origin, the bed (which the leads of G-code may not leave either), the passes, the leads and the wait of the
    /// laser; a drawing has no origin and no bed and never replaces a file.
    pub fn export(&mut self, out: &Path) -> bool {
        let Some(layer_path) = self.layer.as_ref().map(|l| l.path.clone()) else {
            self.status = Status::NoLayer;
            return false;
        };
        if !self.update() {
            return false;
        }
        let same = match (fs::canonicalize(&layer_path), fs::canonicalize(out)) {
            (Ok(a), Ok(b)) => a == b,
            _ => layer_path == out,
        };
        // nor over a project of the suite, which holds the work of other programs
        let a_project = out
            .extension()
            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("eh3d"));
        if same || a_project {
            self.status = Status::SameFile;
            return false;
        }
        let an_input = fs::canonicalize(out).is_ok_and(|b| {
            self.read_files
                .iter()
                .any(|f| fs::canonicalize(f).is_ok_and(|a| a == b))
        });
        if an_input {
            self.status = Status::InputFile;
            return false;
        }
        if crate::output::output_kind(&out.to_string_lossy()).is_none() {
            self.status = Status::Failed(fill(
                Msg::UnknownOutput.tr(self.lang),
                &[out.display().to_string().as_str()],
            ));
            return false;
        }
        if crate::output::is_board_file(out) {
            self.status = Status::FileNotOurs {
                file: out.display().to_string(),
            };
            return false;
        }
        if let Some(block) = self.blocker() {
            self.status = block;
            return false;
        }
        let (p, feed, smax) = match self.params() {
            Ok(v) => v,
            Err(st) => {
                self.status = st;
                return false;
            }
        };
        let cut = match self.cut_options() {
            Ok(v) => v,
            Err(st) => {
                self.status = st;
                return false;
            }
        };
        if is_drawing(&out.to_string_lossy()) {
            return self.draw(out, &p, &cut);
        }
        let (name, hash) = self
            .layer
            .as_ref()
            .map(|l| (l.name.clone(), sha256_hex(&l.bytes)))
            .unwrap_or_default();
        let is_plot = crate::output::output_kind(&out.to_string_lossy())
            == Some(crate::output::OutputKind::Plot);
        let mut once = self.cuts.clone();
        if let Some(origin) = cut.origin {
            move_to_origin(&mut once, origin);
        }
        let mut once_forms = forms(&self.openings);
        // a polygon is cut with the lead of a rectangle, as `convert` does
        once_forms.extend(std::iter::repeat_n(
            crate::openings::Form::Rectangle,
            self.polygons.len(),
        ));
        if let Some(bed) = cut.bed {
            // a plot has no leads
            let walked = if is_plot {
                FormLeads::uniform(0.0, 0.0)
            } else {
                cut.leads
            };
            if let Some((x, y)) = outside_bed_with_leads(&once, &once_forms, &walked, bed) {
                self.status = Status::OutsideBed {
                    x,
                    y,
                    width: bed.0,
                    height: bed.1,
                };
                return false;
            }
        }
        let (all, all_forms) = repeated(&once, &once_forms, cut.passes);
        let rapid = self.config.rapid_mm_min;
        let estimate = if rapid > 0.0 && !is_plot {
            match estimate_time_with_forms(
                &all,
                &all_forms,
                feed,
                cut.laser_wait_s,
                &cut.leads,
                rapid,
            ) {
                Ok(t) => Some(duration_text(t.total_s())),
                Err(why) => {
                    self.status = Status::Failed(why);
                    return false;
                }
            }
        } else {
            None
        };
        let text = if is_plot {
            Ok(hpgl(&all))
        } else {
            let head = header(&Header {
                generator: "eh3d-stencilcam",
                version: env!("CARGO_PKG_VERSION"),
                source: Some((name.as_str(), hash)),
                tools: "laser",
            });
            gcode_with_form_leads(&all, &all_forms, feed, smax, cut.laser_wait_s, &cut.leads)
                .map(|g| format!("{head}{g}"))
        };
        let text = match text {
            Ok(t) => t,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        match write_atomic(out, &text) {
            Ok(()) => {
                self.estimate = estimate;
                self.status = Status::Exported { file: name_of(out) };
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// The openings as the stencil has them, written as a drawing the way `convert` does.
    fn draw(&mut self, out: &Path, p: &Profile, cut: &CutOptions) -> bool {
        if cut.origin.is_some() || cut.bed.is_some() {
            self.status = Status::DrawingPlacement;
            return false;
        }
        let drawing = self
            .openings
            .iter()
            .map(|o| shrunk(o, p))
            .collect::<Result<Vec<_>, _>>()
            .and_then(|shown| {
                let rings = self
                    .polygons
                    .iter()
                    .map(|r| polygon::shown(r, p))
                    .collect::<Result<Vec<_>, _>>()?;
                let (text, left_out) = dxf_out::to_dxf_with_polygons(&shown, &rings, self.force)?;
                Ok((text, shown.len() - left_out + rings.len(), left_out))
            });
        let (text, openings, left_out) = match drawing {
            Ok(v) => v,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        if out.exists() {
            self.status = Status::DrawingExists { file: name_of(out) };
            return false;
        }
        match dxf_out::write_new(out, &text) {
            Ok(()) => {
                self.status = Status::Drawn {
                    file: name_of(out),
                    openings,
                    left_out,
                };
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }
}

/// The name of a file without its folders.
fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Reads a paste layer the way the command line does: with the size limit (refused in the language of the person), the notices of the reader counted, and the pads turned into openings.
pub fn read_paste_layer(path: &Path, lang: Lang) -> Result<Layer, String> {
    read_paste_layer_with(path, lang, &ShapeRules::default())
}

/// [`read_paste_layer`] with the rules for the shapes that are not flashed pads.
pub fn read_paste_layer_with(path: &Path, lang: Lang, rules: &ShapeRules) -> Result<Layer, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let max_bytes = eh3d_parser_gerber::InputLimits::default().max_bytes;
    let bytes = read_layer_file(&path.to_string_lossy(), max_bytes, lang.code())
        .map_err(|e| format!("{name}: {e}"))?;
    paste_from_bytes_with(path, &name, bytes, rules)
}

/// The paste layer drawn from the bytes of a file.
pub fn paste_from_bytes(path: &Path, name: &str, bytes: Vec<u8>) -> Result<Layer, String> {
    paste_from_bytes_with(path, name, bytes, &ShapeRules::default())
}

/// [`paste_from_bytes`] with the rules for the shapes that are not flashed pads.
pub fn paste_from_bytes_with(
    path: &Path,
    name: &str,
    bytes: Vec<u8>,
    rules: &ShapeRules,
) -> Result<Layer, String> {
    let name = name.to_string();
    // a drawing (.dxf) is read as `convert` reads it
    if is_drawing(&name) {
        let text = String::from_utf8_lossy(&bytes);
        let (openings, polygons, notes) = from_dxf_rules(&text, rules.polygon_openings)
            .map_err(|e| format!("{name}: {e}"))?;
        let doubtful = drawing_doubts(&text).is_some();
        if openings.is_empty() && polygons.is_empty() {
            return Err(format!("{name}: has no pads to turn into openings"));
        }
        return Ok(Layer {
            path: path.to_path_buf(),
            name,
            bytes,
            openings,
            polygons,
            notes,
            approximated: Vec::new(),
            reader_notes: Vec::new(),
            job: None,
            doubtful,
            other_function: None,
            bottom: None,
        });
    }
    let max_bytes = eh3d_parser_gerber::InputLimits::default().max_bytes;
    let reading = read_layer(&bytes, max_bytes, &[]).map_err(|e| format!("{name}: {e}"))?;
    let shaped = from_gerber_rules(
        &reading.file,
        eh3d_gerberviewer::scene::DEFAULT_ARC_TOLERANCE_MM,
        rules,
    );
    let (openings, polygons, mut notes) = (shaped.openings, shaped.polygons, shaped.notes);
    // what the reader lost is lost from the stencil too
    for _ in 0..reading.errors {
        notes.push(String::from("reader error"));
    }
    if openings.is_empty() && polygons.is_empty() {
        return Err(format!("{name}: has no pads to turn into openings"));
    }
    Ok(Layer {
        path: path.to_path_buf(),
        name,
        bytes,
        openings,
        polygons,
        notes,
        approximated: shaped.approximated,
        reader_notes: reading.shown,
        job: None,
        doubtful: eh3d_gerberviewer::doubtful(&reading.file.diagnostics),
        other_function: other_function(&reading.file.attributes),
        bottom: paste_side(&reading.file.attributes),
    })
}

/// The side of a paste layer that says so with `.FileFunction,Paste,Top` or `Paste,Bot`: `Some(true)` for the bottom one.
pub fn paste_side(attributes: &[eh3d_parser_gerber::Attribute]) -> Option<bool> {
    let values = &attributes
        .iter()
        .find(|a| a.kind == "TF" && a.name == ".FileFunction")?
        .values;
    if !values.first()?.trim().eq_ignore_ascii_case("Paste") {
        return None;
    }
    let side = values.get(1)?.trim();
    if side.eq_ignore_ascii_case("Bot") {
        Some(true)
    } else {
        side.eq_ignore_ascii_case("Top").then_some(false)
    }
}

/// The function that a file declares for itself with `.FileFunction` when it is not a paste layer. None when it says paste or says nothing.
pub fn other_function(attributes: &[eh3d_parser_gerber::Attribute]) -> Option<String> {
    let function = attributes
        .iter()
        .find(|a| a.kind == "TF" && a.name == ".FileFunction")
        .and_then(|a| a.values.first())?
        .trim()
        .to_string();
    (!function.is_empty() && !function.eq_ignore_ascii_case("Paste")).then_some(function)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_PADS: &str =
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,1.0X0.5*%\n%ADD11R,2.0X0.5*%\nD10*\nX20000Y20000D03*\nD11*\nX80000Y20000D03*\nM02*\n";
    const WITH_POLYGON: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,1.0X0.5*%\n%ADD11P,0.8X6*%\nD10*\nX20000Y20000D03*\nD11*\nX40000Y20000D03*\nM02*\n";
    const SMALL_PAD: &str =
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,0.3X0.3*%\nD10*\nX20000Y20000D03*\nM02*\n";

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "eh3d-stencilcam-window-{}-{tag}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn layer_in(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, text).unwrap();
        p
    }

    const NO_END: &str =
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,1.0X0.5*%\nD10*\nX20000Y20000D03*\nX40000Y20000D03*\n";

    fn with_function(function: &str) -> String {
        format!(
            "%FSLAX24Y24*%\n%MOMM*%\n%TF.FileFunction,{function}*%\n%ADD10R,1.0X0.5*%\nD10*\nX20000Y20000D03*\nM02*\n"
        )
    }

    #[test]
    fn a_layer_that_was_read_whole_has_no_layer_warning() {
        let dir = scratch("warn-none");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&layer_in(&dir, "paste.gtp", TWO_PADS)));
        assert!(w.layer_warnings().is_empty());
        assert!(w.open(&layer_in(&dir, "paste_x2.gtp", &with_function("Paste,Top"))));
        assert!(w.layer_warnings().is_empty());
        assert!(Window::new(Lang::En).layer_warnings().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_layer_that_may_be_cut_short_shows_a_warning_in_every_language() {
        let dir = scratch("warn-cut");
        let file = layer_in(&dir, "cut.gtp", NO_END);
        let mut seen = Vec::new();
        for lang in Lang::ALL {
            let mut w = Window::new(lang);
            assert!(w.open(&file));
            let warnings = w.layer_warnings();
            assert_eq!(warnings.len(), 1, "{}", lang.code());
            assert_eq!(warnings[0], Msg::LayerDoubtful.tr(lang));
            seen.push(warnings[0].clone());
        }
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 8, "every language has its own text");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_says_it_is_not_a_paste_layer_shows_a_warning_with_its_function() {
        let dir = scratch("warn-function");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&layer_in(
            &dir,
            "copper.gtp",
            &with_function("Copper,L1,Top")
        )));
        let warnings = w.layer_warnings();
        assert_eq!(warnings.len(), 1);
        assert!(
            warnings[0].contains("Copper") && warnings[0].contains("paste"),
            "{warnings:?}"
        );
        // the stencil is still worked out: the warning does not stop it
        assert_eq!(w.openings.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_layer_that_may_be_cut_short_blocks_the_export_unless_forced() {
        let dir = scratch("doubtful-block");
        let layer = layer_in(&dir, "cut.gtp", NO_END);
        let out = dir.join("out.nc");
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        assert_eq!(w.status, Status::Doubtful);
        assert!(w.status.is_problem());
        assert!(!w.export(&out));
        assert_eq!(w.status, Status::Doubtful);
        assert!(!out.exists(), "nothing is written");
        w.set_force(true);
        assert!(w.export(&out), "{:?}", w.status);
        assert!(out.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_layer_that_was_read_whole_is_written_without_the_box() {
        let dir = scratch("doubtful-whole");
        let layer = layer_in(&dir, "whole.gtp", TWO_PADS);
        let out = dir.join("out.nc");
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        assert!(w.export(&out), "{:?}", w.status);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_refusal_for_a_doubtful_layer_is_told_in_the_eight_languages() {
        let mut window = Vec::new();
        let mut command = Vec::new();
        for lang in Lang::ALL {
            let text = Status::Doubtful.text(lang);
            assert_eq!(text, Msg::DoubtfulBlocked.tr(lang));
            assert!(
                !text.contains("--force"),
                "{}: the window has a box",
                lang.code()
            );
            window.push(text);
            let line = Msg::DoubtfulRefused.tr(lang);
            assert!(line.contains("--force"), "{}: {line}", lang.code());
            command.push(line.to_string());
        }
        for list in [&mut window, &mut command] {
            list.sort();
            list.dedup();
            assert_eq!(list.len(), 8, "every language has its own text");
        }
    }

    #[test]
    fn a_layer_with_both_doubts_shows_both_warnings_and_a_new_layer_replaces_them() {
        let dir = scratch("warn-both");
        let text = NO_END.replace("%ADD10", "%TF.FileFunction,Legend,Top*%\n%ADD10");
        let mut w = Window::new(Lang::Es);
        assert!(w.open(&layer_in(&dir, "both.gtp", &text)));
        assert_eq!(w.layer_warnings().len(), 2);
        assert!(w.open(&layer_in(&dir, "paste.gtp", TWO_PADS)));
        assert!(w.layer_warnings().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_parameters_start_with_the_profile_of_mylar() {
        let w = Window::new(Lang::En);
        let (p, feed, smax) = w.params().unwrap();
        assert_eq!(p, Profile::of(Material::Mylar));
        assert_eq!((feed, smax), (600.0, 1000));
        assert_eq!(w.fields[0].key, "thickness_mm");
        assert_eq!(w.fields[0].text, "0.12");
    }

    #[test]
    fn choosing_a_material_changes_the_four_values_and_keeps_the_feed() {
        let mut w = Window::new(Lang::En);
        w.set_field(4, "450".into());
        w.set_material(Material::Kapton);
        assert_eq!(w.fields[0].text, "0.075");
        assert_eq!(w.fields[1].text, "8");
        assert_eq!(w.fields[4].text, "450");
        assert_eq!(w.params().unwrap().0, Profile::of(Material::Kapton));
    }

    #[test]
    fn a_value_that_is_not_a_number_names_its_parameter() {
        let mut w = Window::new(Lang::En);
        w.set_field(3, "abc".into());
        match w.params() {
            Err(Status::BadValue { label, .. }) => assert_eq!(label, Msg::Kerf),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_value_outside_the_limits_is_refused_with_its_reason() {
        let mut w = Window::new(Lang::En);
        w.set_field(0, "5".into());
        assert!(matches!(w.params(), Err(Status::Failed(_))));
        w.set_field(0, "0.12".into());
        w.set_field(5, "0".into());
        assert!(matches!(w.params(), Err(Status::BadValue { .. })));
    }

    #[test]
    fn opening_a_layer_makes_the_openings_and_the_paths() {
        let dir = scratch("open");
        let layer = layer_in(&dir, "paste.gtp", TWO_PADS);
        let mut w = Window::new(Lang::En);
        assert!(w.open(&layer));
        assert_eq!(w.openings.len(), 2);
        assert_eq!(w.cuts.len(), 2);
        assert!(w.weak.is_empty());
        assert_eq!(
            w.status,
            Status::Computed {
                openings: 2,
                weak: 0
            }
        );
        w.fit(800.0, 600.0);
        assert!(w.viewport.px_per_mm > 1.0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_sample_of_the_repository_opens() {
        let mut w = Window::new(Lang::En);
        let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/paste.gtp");
        assert!(w.open(&sample));
        assert_eq!(w.openings.len(), 4);
        assert_eq!(w.cuts.len(), 4);
    }

    #[test]
    fn a_file_that_has_no_pads_is_refused_and_the_old_layer_stays() {
        let dir = scratch("nopads");
        let good = layer_in(&dir, "paste.gtp", TWO_PADS);
        let bad = layer_in(&dir, "notes.gtp", "this is not a Gerber file\n");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&good));
        assert!(!w.open(&bad));
        assert!(matches!(w.status, Status::Failed(_)));
        assert!(w.status.is_problem());
        assert_eq!(w.layer.as_ref().unwrap().name, "paste.gtp");
        assert_eq!(w.openings.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_is_an_error_and_not_a_panic() {
        let mut w = Window::new(Lang::En);
        assert!(!w.open(Path::new("/this/file/does/not/exist.gtp")));
        assert!(matches!(w.status, Status::Failed(_)));
    }

    #[test]
    fn mirroring_flips_the_x_of_the_pads_and_of_the_cuts() {
        let dir = scratch("mirror");
        let layer = layer_in(&dir, "paste.gtp", TWO_PADS);
        let mut w = Window::new(Lang::En);
        assert!(w.open(&layer));
        let before: Vec<f64> = w.openings.iter().map(|o| o.x).collect();
        let cut_before = w.cuts[0][0].0;
        w.set_mirror(true);
        let after: Vec<f64> = w.openings.iter().map(|o| o.x).collect();
        assert!(after[0] > before[0] && after[1] < before[1]);
        assert!((w.cuts[0][0].0 - cut_before).abs() > 1.0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_opening_that_will_not_release_the_paste_blocks_the_export_unless_forced() {
        let dir = scratch("weak");
        let layer = layer_in(&dir, "paste.gtp", SMALL_PAD);
        let out = dir.join("out.nc");
        let mut w = Window::new(Lang::En);
        w.set_field(3, "0".into());
        w.set_field(0, "0.2".into());
        assert!(w.open(&layer));
        assert_eq!(w.weak, [0]);
        assert_eq!(w.status, Status::Weak(1));
        assert!(!w.export(&out));
        assert!(!out.exists());
        w.set_force(true);
        assert!(w.status.text(Lang::En).contains("1 openings"));
        assert!(w.export(&out));
        assert!(out.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_layer_with_parts_that_are_not_openings_is_incomplete_unless_forced() {
        let dir = scratch("incomplete");
        let layer = layer_in(&dir, "paste.gtp", WITH_POLYGON);
        let out = dir.join("out.nc");
        let mut w = Window::new(Lang::En);
        // the polygons are on by default: with them off the polygon pad is a part that cannot become an opening
        w.config.polygon_openings = false;
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        assert!(matches!(w.status, Status::Incomplete(n) if n > 0));
        assert!(!w.export(&out));
        assert!(!out.exists());
        w.set_force(true);
        assert!(w.export(&out));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_polygon_is_measured_cut_and_drawn_with_the_polygons_on() {
        let dir = scratch("polygons");
        let layer = layer_in(&dir, "paste.gtp", WITH_POLYGON);
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        assert_eq!(
            (
                w.openings.len(),
                w.polygons.len(),
                w.cuts.len(),
                w.ratios.len()
            ),
            (1, 1, 2, 2)
        );
        assert!(w.layer.as_ref().is_some_and(|l| l.notes.is_empty()));
        assert!(matches!(
            w.status,
            Status::Computed {
                openings: 2,
                weak: 0
            }
        ));
        // the picture takes in the polygon too
        let (lo, hi) = w.extent().expect("a box");
        assert!(hi.0 > lo.0 && hi.1 > lo.1);
        // the program has one contour for the pad and one for the polygon
        let out = dir.join("out.nc");
        assert!(w.export(&out));
        let program = fs::read_to_string(&out).unwrap();
        assert_eq!(program.matches("M3 S").count(), 2, "{program}");
        // the drawing has the pad and the polygon, and reads back as the same two
        let drawing = dir.join("out.dxf");
        assert!(w.export(&drawing));
        let text = fs::read_to_string(&drawing).unwrap();
        assert_eq!(text.matches("LWPOLYLINE").count(), 2, "{text}");
        let (o, rings, notes) = crate::dxf_in::from_dxf_rules(&text, true).unwrap();
        assert_eq!((o.len(), rings.len()), (1, 1));
        assert!(notes.is_empty(), "{notes:?}");
        // the mirror turns the polygon with the pad
        let before = w.polygons[0].clone();
        w.set_mirror(true);
        assert_eq!(w.polygons.len(), 1);
        assert_ne!(w.polygons[0], before);
        w.set_mirror(false);
        // a thick sheet makes the polygon weak, and it is numbered after the openings
        w.set_field(0, "0.5".into());
        assert!(w.weak.contains(&1), "{:?}", w.weak);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_the_reader_said_is_kept_with_its_code_and_an_error_blocks_the_export() {
        let dir = scratch("reader_notes");
        let text = TWO_PADS.replacen("%MOMM*%", "%MOMM*%\n%MOIN*%", 1);
        assert_ne!(text, TWO_PADS);
        let layer = layer_in(&dir, "paste.gtp", &text);
        let out = dir.join("out.nc");
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        let notes = &w.layer.as_ref().unwrap().reader_notes;
        assert!(
            notes.iter().any(|n| n.contains("[units-conflict]")),
            "{notes:?}"
        );
        assert!(matches!(w.status, Status::Incomplete(n) if n > 0));
        assert!(!w.export(&out));
        assert!(!out.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_extension_chooses_hpgl_or_laser_gcode_whatever_its_case() {
        let dir = scratch("formats");
        let layer = layer_in(&dir, "paste.gtp", TWO_PADS);
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        for (name, starts) in [
            ("a.PLT", "IN;SP1;"),
            ("a.plt", "IN;SP1;"),
            ("a.nc", "; generator: eh3d-stencilcam "),
            ("noext", "; generator: eh3d-stencilcam "),
        ] {
            let out = dir.join(name);
            assert!(w.export(&out), "{name}");
            let text = fs::read_to_string(&out).unwrap();
            assert!(text.starts_with(starts), "{name}");
            if starts.starts_with(';') {
                assert!(text.contains("; source: paste.gtp sha256:"), "{name}");
                assert!(text.contains("\nG21\nG90\n"), "{name}");
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_export_that_cannot_be_written_says_why_and_leaves_no_temporary_file() {
        let dir = scratch("failexport");
        let layer = layer_in(&dir, "paste.gtp", TWO_PADS);
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        // an old program is replaced whole, with nothing left beside it
        let out = dir.join("out.nc");
        fs::write(
            &out,
            "an old program
",
        )
        .unwrap();
        assert!(w.export(&out));
        assert!(fs::read_to_string(&out)
            .unwrap()
            .starts_with("; generator: eh3d-stencilcam "));
        assert!(!dir.join("out.nc.tmp").exists());
        // a folder cannot be replaced by a file: the folder stays and the reason has its code
        let folder = dir.join("folder.nc");
        fs::create_dir_all(&folder).unwrap();
        assert!(!w.export(&folder));
        assert!(matches!(&w.status, Status::Failed(e) if e.starts_with("file_unwritable: ")));
        assert!(folder.is_dir());
        assert!(!dir.join("folder.nc.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_output_may_not_be_the_layer_itself() {
        let dir = scratch("same");
        let layer = layer_in(&dir, "paste.gtp", TWO_PADS);
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        assert!(!w.export(&layer));
        assert_eq!(w.status, Status::SameFile);
        assert_eq!(fs::read_to_string(&layer).unwrap(), TWO_PADS);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exporting_without_a_layer_says_so() {
        let mut w = Window::new(Lang::En);
        assert!(!w.export(Path::new("nothing.nc")));
        assert_eq!(w.status, Status::NoLayer);
        assert!(!w.update());
    }

    #[test]
    fn the_window_shows_the_ratios_of_each_opening() {
        let dir = scratch("ratios");
        let layer = layer_in(&dir, "paste.gtp", TWO_PADS);
        let mut w = Window::new(Lang::En);
        assert!(
            w.ratio_texts(5).is_empty(),
            "nothing before a layer is open"
        );
        assert_eq!(w.smallest_ratios(), None);
        w.set_field(0, "0.1".into());
        assert!(w.open(&layer));
        assert_eq!(w.ratios.len(), 2);
        // the pads shrunk by 10 % on a sheet of 0.1 mm: both have aspect ratio 4.5, the first has the smaller area ratio
        let (aspect, area) = w.smallest_ratios().unwrap();
        assert!(
            (aspect - 4.5).abs() < 1e-9 && (area - 1.5).abs() < 1e-9,
            "{aspect} {area}"
        );
        let texts = w.ratio_texts(5);
        assert_eq!(texts.len(), 3, "{texts:?}");
        assert_eq!(
            texts[0],
            "Smallest aspect ratio 4.50, smallest area ratio 1.50"
        );
        assert_eq!(texts[1], "Opening 1: aspect 4.50, area 1.50");
        assert_eq!(texts[2], "Opening 2: aspect 4.50, area 1.80");
        assert_eq!(w.ratio_texts(1).len(), 2, "only the weakest one is listed");
        assert!(w.ratio_texts(0).len() == 1, "the summary alone");
        assert_eq!(w.weakest(9).len(), 2);
        // a thicker sheet moves the numbers and the language moves the words
        w.set_field(0, "0.3".into());
        let (aspect, _) = w.smallest_ratios().unwrap();
        assert!((aspect - 1.5).abs() < 1e-9, "{aspect}");
        w.lang = Lang::Pt;
        assert!(
            w.ratio_texts(1)[0].starts_with("Rácio de aspeto mínimo 1.50"),
            "{:?}",
            w.ratio_texts(1)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_sentences_of_the_status_are_in_the_language_chosen() {
        let st = Status::Computed {
            openings: 12,
            weak: 3,
        };
        assert_eq!(
            st.text(Lang::En),
            "12 openings, 3 will not release the paste"
        );
        assert_eq!(st.text(Lang::Es), "12 aberturas, 3 no soltarán la pasta");
        assert_eq!(Status::Ready.text(Lang::De), "Bereit");
        assert!(!st.is_problem());
        assert!(Status::Weak(1).is_problem());
    }
}

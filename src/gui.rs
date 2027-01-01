// =============================================================================
// EH3D-STENCILCAM - src/gui.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window itself (built with the `gui` feature): it draws the state of `window::Window` and passes on what the person does. Everything that can be decided without a screen is
//! decided there, in code that is tested.

use crate::browse::{self, Browser};
use crate::lang::{fill, Lang, Msg};
use crate::shot::{ShotRequest, ShotTheme, PATIENCE_FRAMES};
use crate::window::{
    material_msg, Window, CONFIG_EXTENSIONS, LAYER_EXTENSIONS, LAYOUT_KEYS, MATERIALS,
    SHAPE_LEAD_KEYS, TABLE_EXTENSIONS,
};
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, Pos2, Rect, Stroke, Vec2,
};
use eh3d_project::suitetext::S;
use eh3d_update_notice::{words, Notifier};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// the colours of the theme Forge, the one the other programs of the suite start with: amber on charcoal
const BACKGROUND: Color32 = Color32::from_rgb(0x0f, 0x0d, 0x0b);
const PANEL: Color32 = Color32::from_rgb(0x17, 0x13, 0x10);
const RAISED: Color32 = Color32::from_rgb(0x22, 0x1c, 0x17);
const TEXT: Color32 = Color32::from_rgb(0xf4, 0xec, 0xe0);
const DIM: Color32 = Color32::from_rgb(0x9c, 0x8d, 0x7a);
const ACCENT: Color32 = Color32::from_rgb(0xff, 0xb0, 0x00);
const OK: Color32 = Color32::from_rgb(0x9b, 0xe3, 0x4a);
const DANGER: Color32 = Color32::from_rgb(0xff, 0x54, 0x70);
const PAD: Color32 = Color32::from_rgb(0x9a, 0xa0, 0xa6);
const CUT: Color32 = Color32::from_rgb(0x4c, 0xc9, 0xf0);

/// The extensions the window offers for the file of the paths.
const OUTPUT_EXTENSIONS: [&str; 3] = ["nc", "plt", "dxf"];

enum Outcome {
    Cancel,
    Pick(PathBuf),
}

/// The window that opens a layer or asks for the name of the file to write.
struct Dialog {
    browser: Browser,
    /// The name being typed when the window asks for a file to write.
    export: Option<String>,
    /// The file to write is a copy of the project under another name.
    project_copy: bool,
}

struct App {
    win: Window,
    /// The picture mode, while the window is there only to be photographed.
    shot: Option<ShotState>,
    dialog: Option<Dialog>,
    fit_pending: bool,
    /// The notice of a new version: only in the window a person runs, never in the picture mode.
    notice: Option<Notifier>,
}

/// What the notice of a new version says about this program.
const THIS_PROGRAM: eh3d_update_notice::App = eh3d_update_notice::App {
    repository: "EH3D-STENCILCAM",
    program: "eh3d-stencilcam",
    version: env!("CARGO_PKG_VERSION"),
};

impl App {
    fn new(lang: Lang, initial: Vec<PathBuf>) -> App {
        let mut win = Window::new(lang);
        for p in &initial {
            // a settings file that is refused stops here: its reason stays on the screen
            if !win.open(p) {
                break;
            }
        }
        let fit_pending = win.layer.is_some();
        App {
            win,
            shot: None,
            dialog: None,
            fit_pending,
            notice: None,
        }
    }

    /// The line with the new version, when the notice is on and there is one.
    fn notice_bar(&mut self, ui: &mut egui::Ui) {
        let Some(notice) = self.notice.as_mut() else {
            return;
        };
        if notice.poll() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Some(text) = notice.message(self.win.lang) {
            egui::Panel::bottom("new_version").show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(text).color(ACCENT)).selectable(true));
            });
        }
    }

    fn folder(&self) -> PathBuf {
        self.win
            .layer
            .as_ref()
            .and_then(|l| l.path.parent().map(|p| p.to_path_buf()))
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(browse::start_dir)
    }

    fn open_dialog(&mut self) {
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &LAYER_EXTENSIONS),
            export: None,
            project_copy: false,
        });
    }

    fn save_as_dialog(&mut self) {
        let name = self
            .win
            .suggested_project_copy()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "job.eh3d".to_string());
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &["eh3d"]),
            export: Some(name),
            project_copy: true,
        });
    }

    fn table_dialog(&mut self) {
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &TABLE_EXTENSIONS),
            export: None,
            project_copy: false,
        });
    }

    fn config_dialog(&mut self) {
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &CONFIG_EXTENSIONS),
            export: None,
            project_copy: false,
        });
    }

    fn export_dialog(&mut self) {
        let name = self
            .win
            .suggested_output()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "paths.nc".to_string());
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &OUTPUT_EXTENSIONS),
            export: Some(name),
            project_copy: false,
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("EH3D-STENCILCAM")
                        .strong()
                        .size(18.0)
                        .color(ACCENT),
                );
                ui.separator();
                if ui.button(Msg::Open.tr(lang)).clicked() {
                    self.open_dialog();
                }
                let has_layer = self.win.layer.is_some();
                if ui
                    .add_enabled(has_layer, egui::Button::new(Msg::Export.tr(lang)))
                    .clicked()
                {
                    self.export_dialog();
                }
                if ui
                    .add_enabled(has_layer, egui::Button::new(Msg::Fit.tr(lang)))
                    .clicked()
                {
                    self.fit_pending = true;
                }
                if ui
                    .add_enabled(
                        self.win.project.is_some(),
                        egui::Button::new(Msg::SaveProject.tr(lang)),
                    )
                    .clicked()
                {
                    self.win.save_project();
                }
                if ui.button(Msg::SheetTable.tr(lang)).clicked() {
                    self.table_dialog();
                }
                if ui.button(Msg::SettingsFile.tr(lang)).clicked() {
                    self.config_dialog();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.win.lang.name())
                        .show_ui(ui, |ui| {
                            for l in Lang::ALL {
                                ui.selectable_value(&mut self.win.lang, l, l.name());
                            }
                        });
                    ui.label(egui::RichText::new(Msg::Language.tr(lang)).color(DIM));
                    if let Some(notice) = self.notice.as_mut() {
                        ui.separator();
                        let mut on = notice.enabled();
                        if ui
                            .checkbox(&mut on, words::switch(lang))
                            .on_hover_text(words::explain(lang))
                            .changed()
                        {
                            // a settings folder that cannot be written keeps the switch for this run only
                            let _ = notice.set_enabled(on);
                        }
                    }
                });
            });
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::left("parameters")
            .default_size(260.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(Msg::Parameters.tr(lang))
                            .strong()
                            .color(ACCENT),
                    );
                    ui.separator();
                    if !self.win.job_layers.is_empty() {
                        ui.label(Msg::JobLayer.tr(lang));
                        let current = self
                            .win
                            .layer
                            .as_ref()
                            .and_then(|l| l.job.as_ref())
                            .map(|j| j.rel.clone())
                            .unwrap_or_default();
                        let mut picked = None;
                        egui::ComboBox::from_id_salt("job_layer")
                            .selected_text(current.clone())
                            .show_ui(ui, |ui| {
                                for (i, f) in self.win.job_layers.iter().enumerate() {
                                    if ui.selectable_label(f.rel == current, &f.rel).clicked() {
                                        picked = Some(i);
                                    }
                                }
                            });
                        if let Some(i) = picked {
                            if self.win.choose_job_layer(i) {
                                self.fit_pending = true;
                            }
                        }
                    }
                    if !self.win.sheets.is_empty() {
                        ui.label(Msg::Sheet.tr(lang));
                        let current = self
                            .win
                            .sheet
                            .as_ref()
                            .map_or_else(|| Msg::NoSheet.tr(lang).to_string(), |s| s.name.clone());
                        let mut picked = None;
                        egui::ComboBox::from_id_salt("sheet")
                            .selected_text(current.clone())
                            .show_ui(ui, |ui| {
                                let none = self.win.sheet.is_none();
                                if ui.selectable_label(none, Msg::NoSheet.tr(lang)).clicked() {
                                    picked = Some(None);
                                }
                                for (i, s) in self.win.sheets.iter().enumerate() {
                                    if ui.selectable_label(s.name == current, &s.name).clicked() {
                                        picked = Some(Some(i));
                                    }
                                }
                            });
                        if let Some(choice) = picked {
                            self.win.choose_sheet(choice);
                        }
                    }
                    ui.label(Msg::Material.tr(lang));
                    let mut chosen = self.win.material;
                    egui::ComboBox::from_id_salt("material")
                        .selected_text(material_msg(chosen).tr(lang))
                        .show_ui(ui, |ui| {
                            for m in MATERIALS {
                                ui.selectable_value(&mut chosen, m, material_msg(m).tr(lang));
                            }
                        });
                    if chosen != self.win.material {
                        self.win.set_material(chosen);
                    }
                    for i in 0..self.win.fields.len() {
                        let key = self.win.fields[i].key;
                        if !SHAPE_LEAD_KEYS.contains(&key) && !LAYOUT_KEYS.contains(&key) {
                            self.parameter(ui, i);
                        }
                        // after the leads of every opening come the ones of one form, closed until wanted
                        if key == "lead_out_mm" {
                            egui::CollapsingHeader::new(Msg::LeadsByShape.tr(lang))
                                .id_salt("leads_by_shape")
                                .show(ui, |ui| {
                                    for key in SHAPE_LEAD_KEYS {
                                        if let Some(k) = self.win.field_index(key) {
                                            self.parameter(ui, k);
                                        }
                                    }
                                });
                        }
                    }
                    egui::CollapsingHeader::new(Msg::LayoutGroup.tr(lang))
                        .id_salt("layout")
                        .show(ui, |ui| {
                            for key in LAYOUT_KEYS {
                                if let Some(k) = self.win.field_index(key) {
                                    self.parameter(ui, k);
                                }
                            }
                        });
                    ui.add_space(8.0);
                    let mut mirror = self.win.mirror;
                    if ui.checkbox(&mut mirror, Msg::Mirror.tr(lang)).changed() {
                        self.win.set_mirror(mirror);
                    }
                    let mut force = self.win.force;
                    if ui.checkbox(&mut force, Msg::Force.tr(lang)).changed() {
                        self.win.set_force(force);
                    }
                    if let Some(line) = self.win.config_text() {
                        ui.add_space(8.0);
                        ui.label(line);
                    }
                    if let Some(line) = self.win.sheet_text() {
                        ui.add_space(8.0);
                        ui.label(line);
                    }
                    let lines = self.win.ratio_texts(5);
                    if !lines.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(Msg::RatiosTitle.tr(lang))
                                .strong()
                                .color(ACCENT),
                        );
                        for line in lines {
                            ui.label(line);
                        }
                    }
                    let webs = self.win.web_texts(5);
                    if !webs.is_empty() {
                        ui.add_space(8.0);
                        for line in webs {
                            ui.colored_label(DANGER, line);
                        }
                    }
                    if let Some(layer) = &self.win.layer {
                        // every part that was left out is named, also when "write anyway" is ticked
                        for note in &layer.notes {
                            ui.colored_label(DANGER, note.as_str());
                        }
                        for note in &layer.reader_notes {
                            ui.colored_label(DANGER, note.as_str());
                        }
                        for note in &layer.approximated {
                            ui.label(egui::RichText::new(note.as_str()).color(DIM));
                        }
                    }
                });
            });
    }

    /// One parameter: its name and the box it is typed in.
    fn parameter(&mut self, ui: &mut egui::Ui, index: usize) {
        let label = self.win.fields[index].label.tr(self.win.lang);
        let mut text = self.win.fields[index].text.clone();
        ui.label(label);
        let edit = egui::TextEdit::singleline(&mut text).desired_width(f32::INFINITY);
        if ui.add(edit).changed() {
            self.win.set_field(index, text);
        }
    }

    /// Asks before a write that would remove a signature of the project.
    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(asked) = &self.win.pending else {
            return;
        };
        let lang = self.win.lang;
        let lines: Vec<String> = asked.iter().map(|w| w.text(lang.code())).collect();
        let (mut write, mut cancel) = (false, false);
        let answer = egui::Modal::new(egui::Id::unique("confirm_signature")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.label(
                egui::RichText::new(S::ConfirmTitle.tr(lang.code()))
                    .strong()
                    .color(ACCENT),
            );
            ui.separator();
            for line in &lines {
                ui.colored_label(DANGER, line.as_str());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                write = ui.button(S::Write.tr(lang.code())).clicked();
                cancel = ui.button(Msg::Cancel.tr(lang)).clicked();
            });
        });
        if write {
            self.win.confirm_save();
        } else if cancel || answer.should_close() {
            self.win.cancel_save();
        }
    }

    /// What is offered when a write is refused because another program saved the project: read it again, or save under another name.
    fn changed_window(&mut self, ctx: &egui::Context) {
        let Some(file) = &self.win.changed else {
            return;
        };
        let lang = self.win.lang;
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let line = eh3d_project::suitetext::Said(S::ChangedOnDisk, vec![name]).text(lang.code());
        let (mut again, mut save_as, mut close) = (false, false, false);
        let answer = egui::Modal::new(egui::Id::unique("project_changed")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.colored_label(DANGER, line.as_str());
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                again = ui.button(S::ReadAgain.tr(lang.code())).clicked();
                save_as = ui.button(S::MenuSaveAs.tr(lang.code())).clicked();
                close = ui.button(S::Close.tr(lang.code())).clicked();
            });
        });
        if again {
            if self.win.reopen_project() {
                self.fit_pending = true;
            }
        } else if save_as {
            self.win.dismiss_changed();
            self.save_as_dialog();
        } else if close || answer.should_close() {
            self.win.dismiss_changed();
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                let text = self.win.status.text(lang);
                let colour = if self.win.status.is_problem() {
                    DANGER
                } else {
                    OK
                };
                ui.label(egui::RichText::new(text).color(colour));
                for warning in self.win.layer_warnings() {
                    ui.label(egui::RichText::new(warning.as_str()).color(DANGER));
                }
                if let Some(warning) = self.win.web_texts(0).first() {
                    ui.label(egui::RichText::new(warning.as_str()).color(DANGER));
                }
                if let Some(time) = &self.win.estimate {
                    ui.label(
                        egui::RichText::new(fill(Msg::Estimate.tr(lang), &[time.as_str()]))
                            .color(DIM),
                    );
                }
                if self.win.duplicates > 0 {
                    let count = self.win.duplicates.to_string();
                    ui.label(
                        egui::RichText::new(fill(Msg::Duplicates.tr(lang), &[count.as_str()]))
                            .color(DIM),
                    );
                }
                for notice in &self.win.notices {
                    ui.label(egui::RichText::new(notice.as_str()).color(DANGER));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(Msg::ZoomHint.tr(lang)).color(DIM));
                });
            });
        });
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let size = ui.available_size();
            let (response, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
            let rect = response.rect;
            let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
            painter.rect_filled(rect, 0.0, BACKGROUND);
            if self.win.layer.is_none() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    Msg::DropHint.tr(lang),
                    egui::FontId::proportional(18.0),
                    DIM,
                );
                return;
            }
            if self.fit_pending && w > 40.0 && h > 40.0 {
                self.win.fit(w, h);
                self.fit_pending = false;
            }
            if response.double_clicked() {
                self.fit_pending = true;
            }
            if response.dragged() {
                let d = response.drag_delta();
                self.win.viewport.pan_px(f64::from(d.x), f64::from(d.y));
            }
            if let Some(p) = response.hover_pos() {
                let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
                let factor = (f64::from(scroll) * 0.0015).exp() * f64::from(pinch);
                if (factor - 1.0).abs() > 1e-9 {
                    let at = p - rect.min;
                    self.win
                        .viewport
                        .zoom_at(f64::from(at.x), f64::from(at.y), w, h, factor);
                }
            }
            self.paint(&painter, rect);
        });
    }

    fn paint(&self, painter: &egui::Painter, rect: Rect) {
        use crate::openings::Form;
        let vp = self.win.viewport;
        let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
        let scale = vp.px_per_mm;
        let at = |x: f64, y: f64| -> Pos2 {
            let (px, py) = vp.to_screen(x, y, w, h);
            Pos2::new(rect.min.x + px as f32, rect.min.y + py as f32)
        };
        let px = |mm: f64| (mm * scale) as f32;
        let painter = painter.with_clip_rect(rect);
        for o in &self.win.openings {
            let size = Vec2::new(px(o.w).max(1.0), px(o.h).max(1.0));
            let round = match o.form {
                Form::Rectangle => 0.0,
                Form::Rounded { .. } => px(o.form.pad_radius_mm()),
                Form::Round | Form::Obround => size.x.min(size.y) / 2.0,
            };
            painter.rect_filled(Rect::from_center_size(at(o.x, o.y), size), round, PAD);
        }
        // a polygon pad is drawn by its outline (it may not be convex, so it is not filled)
        for ring in &self.win.polygons {
            let line: Vec<Pos2> = ring.iter().map(|p| at(p.0, p.1)).collect();
            painter.add(egui::Shape::closed_line(line, Stroke::new(3.0, PAD)));
        }
        for (k, cut) in self.win.cuts.iter().enumerate() {
            let colour = if self.win.weak.contains(&k) {
                DANGER
            } else {
                CUT
            };
            let line: Vec<Pos2> = cut.iter().map(|p| at(p.0, p.1)).collect();
            painter.add(egui::Shape::line(line, Stroke::new(1.5, colour)));
        }
        // the key of the colours
        let lang = self.win.lang;
        let mut y = rect.min.y + 12.0;
        let mut key = |colour: Color32, text: &str| {
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(rect.min.x + 12.0, y), Vec2::new(14.0, 14.0)),
                2.0,
                colour,
            );
            painter.text(
                Pos2::new(rect.min.x + 32.0, y + 7.0),
                egui::Align2::LEFT_CENTER,
                text,
                egui::FontId::proportional(13.0),
                TEXT,
            );
            y += 20.0;
        };
        key(PAD, Msg::LegendPads.tr(lang));
        key(CUT, Msg::LegendCut.tr(lang));
        if !self.win.weak.is_empty() {
            key(DANGER, Msg::LegendWeak.tr(lang));
        }
    }

    fn dialog_window(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        match show_dialog(ctx, &mut dialog, self.win.lang) {
            None => self.dialog = Some(dialog),
            Some(Outcome::Cancel) => {}
            Some(Outcome::Pick(path)) => {
                if dialog.project_copy {
                    if !self.win.save_project_as(&path) {
                        self.dialog = Some(dialog);
                    }
                } else if dialog.export.is_some() {
                    if !self.win.export(&path) {
                        // the window stays open so that another name can be tried
                        self.dialog = Some(dialog);
                    }
                } else if self.win.open(&path) {
                    self.fit_pending = true;
                } else {
                    self.dialog = Some(dialog);
                }
            }
        }
    }
}

/// Draws the window that opens a file (or asks for the name of the file to write) and says what the person chose.
fn show_dialog(ctx: &egui::Context, d: &mut Dialog, lang: Lang) -> Option<Outcome> {
    let mut outcome = None;
    let mut open = true;
    let title = if d.export.is_some() {
        Msg::ExportTitle
    } else {
        Msg::OpenTitle
    };
    let (title, write) = if d.project_copy {
        (S::MenuSaveAs.tr(lang.code()), S::Write.tr(lang.code()))
    } else {
        (title.tr(lang), Msg::Export.tr(lang))
    };
    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .default_size([620.0, 460.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(Msg::Up.tr(lang)).clicked() {
                    d.browser.up();
                }
                let edit = egui::TextEdit::singleline(&mut d.browser.path_text)
                    .desired_width(ui.available_width());
                let response = ui.add(edit);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(p) = d.browser.go_typed() {
                        if d.export.is_none() {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                }
            });
            if let Some(e) = &d.browser.error {
                ui.colored_label(DANGER, e.as_str());
            }
            if ui
                .checkbox(&mut d.browser.show_all, Msg::AllFiles.tr(lang))
                .changed()
            {
                d.browser.refresh();
            }
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    if d.browser.entries.is_empty() {
                        ui.label(egui::RichText::new(Msg::EmptyFolder.tr(lang)).color(DIM));
                    }
                    for e in d.browser.entries.clone() {
                        let label = if e.is_dir {
                            format!("{}/", e.name)
                        } else {
                            format!("{}    ({})", e.name, browse::size_text(e.size))
                        };
                        if !ui.selectable_label(false, label).clicked() {
                            continue;
                        }
                        if e.is_dir {
                            d.browser.enter(&e.name);
                        } else if d.export.is_some() {
                            d.export = Some(e.name.clone());
                        } else if let Some(p) = d.browser.enter(&e.name) {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                if let Some(name) = d.export.as_mut() {
                    ui.label(Msg::FileName.tr(lang));
                    ui.add(egui::TextEdit::singleline(name).desired_width(260.0));
                    if ui.button(write).clicked() && !name.trim().is_empty() {
                        outcome = Some(Outcome::Pick(d.browser.dir.join(name.trim())));
                    }
                }
                if ui.button(Msg::Cancel.tr(lang)).clicked() {
                    outcome = Some(Outcome::Cancel);
                }
            });
        });
    if !open && outcome.is_none() {
        outcome = Some(Outcome::Cancel);
    }
    outcome
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // a file dropped on the window is opened
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if let Some(p) = dropped.first() {
            if self.win.open(p) {
                self.fit_pending = true;
            }
            if dropped.len() > 1 {
                let left = (dropped.len() - 1).to_string();
                self.win.notices.push(fill(
                    Msg::DroppedIgnored.tr(self.win.lang),
                    &[left.as_str()],
                ));
            }
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
            self.open_dialog();
        }
        self.top_bar(ui);
        self.notice_bar(ui);
        self.status_bar(ui);
        self.side_panel(ui);
        self.canvas(ui);
        self.dialog_window(&ctx);
        self.confirm_window(&ctx);
        self.changed_window(&ctx);
        self.shot_tick(&ctx);
    }
}

/// The icon of the program for the window, from the file of the brand.
fn window_icon() -> Option<egui::IconData> {
    let bytes: &[u8] = include_bytes!("../images/brand/icon-256.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some(egui::IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

/// The fonts of the system that draw Japanese and Chinese are added to the ones of egui, which have no such letters.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/YuGothM.ttc",
        "C:/Windows/Fonts/meiryo.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
            for family in [FontFamily::Monospace, FontFamily::Proportional] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

/// The colours of the theme Forge for the controls of egui.
fn apply_theme(ctx: &egui::Context, theme: ShotTheme) {
    match theme {
        ShotTheme::Forge => {}
        ShotTheme::Dark => {
            ctx.set_visuals(egui::Visuals::dark());
            return;
        }
        ShotTheme::Light => {
            ctx.set_visuals(egui::Visuals::light());
            return;
        }
    }
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = RAISED;
    v.extreme_bg_color = Color32::from_rgb(0x14, 0x11, 0x0e);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110);
    v.selection.stroke = Stroke::new(1.5, ACCENT);
    v.widgets.inactive.bg_stroke =
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110));
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x33, 0x28, 0x1c);
    v.widgets.active.bg_stroke = Stroke::new(2.0, ACCENT);
    v.widgets.inactive.corner_radius = 6.0.into();
    v.widgets.hovered.corner_radius = 6.0.into();
    v.widgets.active.corner_radius = 6.0.into();
    ctx.set_visuals(v);
}

/// Opens the window. The files given here (a settings file, a layer) are opened at once, in their order.
pub fn run(initial: Vec<PathBuf>, lang: Lang) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([760.0, 480.0])
        .with_title("EH3D-STENCILCAM");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "EH3D-STENCILCAM",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, ShotTheme::Forge);
            let mut app = App::new(lang, initial);
            let mut notice = Notifier::new(THIS_PROGRAM);
            // nothing is asked while the notice is off
            notice.start();
            app.notice = Some(notice);
            Ok(Box::new(app))
        }),
    )
}

/// How the picture mode ended: nothing yet, the file was written, or the reason it was not.
type ShotOutcome = Arc<Mutex<Option<Result<(), String>>>>;

/// The picture being taken.
struct ShotState {
    request: ShotRequest,
    frame: u32,
    outcome: ShotOutcome,
}

impl App {
    /// Counts the frames, asks for the picture after the frames waited, writes it and closes the window when it is written or when it does not come.
    fn shot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        shot.frame += 1;
        ctx.request_repaint();
        let due = 3 + shot.request.wait;
        let finished = match shot.outcome.lock() {
            Ok(slot) => slot.is_some(),
            Err(_) => true,
        };
        if finished {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if shot.frame == due {
            let (output, replace) = (shot.request.output.clone(), shot.request.replace);
            let (outcome, repaint) = (shot.outcome.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |image| {
                    let result = save_shot_png(&image, &output, replace);
                    if let Ok(mut slot) = outcome.lock() {
                        *slot = Some(result);
                    }
                    repaint.request_repaint();
                }),
            ));
        } else if shot.frame > due + PATIENCE_FRAMES {
            if let Ok(mut slot) = shot.outcome.lock() {
                *slot = Some(Err(
                    "the picture did not come back from the window".to_owned()
                ));
            }
        }
    }
}

/// Writes the picture the window gave back as a PNG file, a new file unless `replace` is true.
fn save_shot_png(image: &egui::ColorImage, path: &Path, replace: bool) -> Result<(), String> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if replace {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    let file = open
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.size[0] as u32,
        image.size[1] as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    // the end of the file is written here, so that a failure is reported and not lost in a drop
    writer.finish().map_err(|e| e.to_string())
}

/// Opens the window at the size asked, shows the files, saves the picture as the request says and closes by itself. The window keeps no settings. The answer is the reason when the
/// picture could not be written.
pub fn run_shot(
    files: Vec<PathBuf>,
    asked: Option<Lang>,
    request: ShotRequest,
) -> Result<(), String> {
    if !request.replace && request.output.exists() {
        return Err(format!(
            "{} exists; give --replace to write over it",
            request.output.display()
        ));
    }
    let folder = request
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    if folder.is_some_and(|dir| !dir.is_dir()) {
        return Err(format!(
            "the folder of {} does not exist",
            request.output.display()
        ));
    }
    if let Some(missing) = files.iter().find(|f| !f.is_file()) {
        return Err(format!("{} is not a file", missing.display()));
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([request.size.0 as f32, request.size.1 as f32])
        .with_title("EH3D-STENCILCAM");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let outcome: ShotOutcome = Arc::new(Mutex::new(None));
    let outcome_for_app = outcome.clone();
    let theme = request.theme;
    eframe::run_native(
        "EH3D-STENCILCAM",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, theme);
            let mut app = App::new(asked.unwrap_or_else(Lang::from_env), files);
            // --lang wins over the settings file among the files
            if let Some(lang) = asked {
                app.win.lang = lang;
            }
            app.shot = Some(ShotState {
                request,
                frame: 0,
                outcome: outcome_for_app,
            });
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())?;
    let taken = outcome.lock().map_err(|e| e.to_string())?.take();
    match taken {
        Some(result) => result,
        None => Err("the window closed before the picture was taken".to_owned()),
    }
}

// =============================================================================
// EH3D-STENCILCAM - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-STENCILCAM - command line.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]

mod cli_args;

use cli_args::{finish, flag, num, switch};
use eh3d_parser_gcode::emit::{header, sha256_hex, Header};
use eh3d_project::manufacturing as suite;
use eh3d_serverclient::Settings as LinkSettings;
use eh3d_stencilcam::compare;
use eh3d_stencilcam::config;
use eh3d_stencilcam::crib::SheetSpec;
use eh3d_stencilcam::dxf_in::{drawing_doubts, from_dxf_rules, is_drawing};
use eh3d_stencilcam::dxf_out;
use eh3d_stencilcam::eh3dfile;
use eh3d_stencilcam::layer::{hidden_codes, read_layer, read_layer_file};
use eh3d_stencilcam::openings;
use eh3d_stencilcam::openings::{
    check_json_with_polygons, deduplicated, from_gerber_rules, ratios, shrunk, summary, weak_with,
};
use eh3d_stencilcam::output::{
    duration_text, estimate_time_with_forms, forms, gcode_with_form_leads, hpgl, may_replace,
    move_to_origin, output_kind, outside_bed_with_leads, paths, repeated, write_atomic, FormLeads,
    Lead, OutputKind,
};
use eh3d_stencilcam::profile::{Material, Profile};
use eh3d_stencilcam::server;
use std::env;
use std::fs;
use std::process::ExitCode;

const HELP: &str = "eh3d-stencilcam: solder paste stencils from the paste layer of a board

  eh3d-stencilcam convert LAYER.gtp|DRAWING.dxf OUT.nc|OUT.plt [--material mylar|kapton|steel] [--thickness MM] [--shrink PERCENT] [--radius MM]
                  [--kerf MM | --crib FILE.csv --crib-laser NAME] [--sheet-file SHEETS.csv --sheet NAME] [--feed 600] [--smax 1000] [--passes 1] [--laser-wait SECONDS] [--lead-in MM] [--lead-out MM]
                  [--lead-in-round MM] [--lead-out-round MM] [--lead-in-rect MM] [--lead-out-rect MM] [--rapid MM_MIN] [--origin X,Y] [--bed WIDTH,HEIGHT] [--config FILE] [--mirror] [--polygons | --no-polygons] [--force] [--create | --overwrite]
                  [--extra-reduction-round MM] [--extra-reduction-rect MM] [--extra-reduction-obround MM] [--windowpane-min MM] [--windowpane-pane MM] [--windowpane-web MM] [--panel CxR] [--panel-pitch X,Y] [--panel-turn DEG] [--panel-turn-every all|columns|rows|checker] [--panel-turn-center X,Y]
  eh3d-stencilcam compare LAYER.gtp STENCIL.dxf [--tolerance MM] [--panel CxR --panel-pitch X,Y] [--mirror] [--json]   the openings of a drawing against the pads of the paste layer
  eh3d-stencilcam project info FILE.eh3d            the paste layers of the job of a project, the stencils kept in it and whether they are out of date (then it ends with 1)
  eh3d-stencilcam project convert FILE.eh3d [--layer NAME] [--plt] [options of convert]   a stencil for each paste layer of the job (or the one named), kept in the branch stencilcam/ of the project
  eh3d-stencilcam config                            every setting with its default, as a file (stencil.cfg)
  eh3d-stencilcam server [status] [--config FILE]   the link to the EH3D server (server_address, server_token, server_machine, server_timeout_s, server_retries, server_mdns and server_max_answer_mib of stencil.cfg) and what the server answers
  eh3d-stencilcam check LAYER.gtp|DRAWING.dxf [--material ...] [--thickness MM] [--shrink PERCENT] [--min-web MM] [--sheet-file SHEETS.csv --sheet NAME] [--min-aspect N] [--min-area N] [--region-fit PERCENT] [--extra-reduction-* MM] [--windowpane-* MM] [--panel CxR --panel-pitch X,Y] [--json]
  eh3d-stencilcam [gui] [LAYER.gtp]  the window (a build with --features gui): with no arguments, or with a single layer, it opens; `gui` also takes --config FILE; the commands above never open it
  eh3d-stencilcam gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window (a build with --features gui)

Both read the layer with a size limit (--max-bytes N, 268435456 by default; the refusal is written in the language of the `language` setting, that of the system by default) and show what the reader says about the file, each notice with its code; --hide CODE[,CODE] leaves
out the notices of those codes (for example units-missing). --arc-tolerance MM (0.005 by default) is how closely the arcs of the layer are followed.

--to-server (convert, and check --json) keeps the file that convert writes, or the JSON of check, on the EH3D server as an artifact, with the values it was cut with; it needs --config FILE with server_address and server_token and is refused before any work when they are missing.
--laser-wait SECONDS writes a G4 wait after each M3 so that the laser reaches its power before the head moves (0 by default: no wait).
--lead-in MM and --lead-out MM (0.3 by default, 0 to 5) add a straight lead-in before each contour and a lead-out after it, inside the opening, from the first point of the contour along the line that halves its corner and never past the middle of the opening, with the laser off until the start of the lead-in; 0 writes none. G-code only.
--lead-in-round MM, --lead-out-round MM, --lead-in-rect MM and --lead-out-rect MM give the leads of the round openings and of the rectangular ones (0 to 5); one that is not given is the --lead-in or --lead-out value. The obround openings use --lead-in and --lead-out.
--crib FILE.csv --crib-laser NAME takes the kerf from the beam width of a laser tool in the CSV that the tool crib of the suite exports (a file over 1 MiB is refused); it replaces --kerf.
--sheet-file SHEETS.csv --sheet NAME (or sheet_file and sheet_name of the settings file) takes a sheet of the table of sheets that the tool crib exports (export-sheets-csv; a file over 1 MiB is refused): its thickness, its reduction of every opening on each side (replacing the percent of --shrink, which is then refused), its kerf (a kerf of 0 takes the beam width of the laser of --crib and --crib-laser, or --kerf) and the ratio limits it gives (a limit of 0 gives none, and --min-aspect and --min-area win over the sheet, which wins over the settings file). --thickness is refused with a sheet; --kerf and --crib are refused when the sheet has a kerf of its own.
--rapid MM_MIN (0 by default: no estimate; otherwise 100 to 100000) is the speed of the moves with the laser off: convert then prints the estimated time of the G-code job.
--origin X,Y moves the stencil so that the lower-left corner of its openings is at X,Y (the coordinates of the board are used as they are when it is not given). --bed WIDTH,HEIGHT refuses to write when the head would leave the bed 0..WIDTH by 0..HEIGHT: a point of a contour and, in G-code, the start of a lead-in or the end of a lead-out.
--config FILE reads stencil.cfg (lead_in_mm, lead_out_mm, lead_in_round_mm, lead_out_round_mm, lead_in_rect_mm, lead_out_rect_mm, laser_wait_s, rapid_mm_min, feed_mm_min, smax, passes, min_web_mm, min_aspect, min_area, region_fit_percent, unite_flash_shapes, polygon_openings, compose_layers, step_repeat_max_commands, compose_max_items, compose_max_cuts, inconclusive_exit_zero, extra_reduction_round_mm, extra_reduction_rect_mm, extra_reduction_obround_mm, windowpane_min_mm, windowpane_pane_mm, windowpane_web_mm, panel_columns, panel_rows, panel_pitch_x_mm, panel_pitch_y_mm, panel_turn_deg, panel_turn_every, panel_turn_center_x_mm, panel_turn_center_y_mm, compare_tolerance_mm, compare_min_open_percent, sheet_file, sheet_name, language (auto, en, es, de, fr, it, ja, zh, pt: what the server answers, the translated refusals and the window), and the keys of the link to the EH3D server, server_address, server_token, server_machine, server_timeout_s, server_retries, server_mdns and server_max_answer_mib, which only `server` and --to-server read); the options win over the file.
--polygons and --no-polygons (polygon_openings of the settings file, on by default) say whether a region that is not a rectangle and a track at an angle are opened along their outline; with it off they are left out and it is said.
--min-aspect N (0.5 to 10, 1.5 by default) and --min-area N (0.1 to 2, 0.66 by default) are the limits under which an opening does not release the paste; each reason in check and in convert names the ratio, its limit and the thickest sheet for which the opening would do. A track along an axis and a region that is a rectangle become openings; --region-fit PERCENT (0 to 20, 0 by default) also opens a region that fills at least 100 minus PERCENT of its enclosing rectangle (a pad with rounded corners) as that rectangle, with a note. A region that is not a rectangle and a track at an angle are opened along their outline, with sharp corners (polygon_openings = yes, the default; --no-polygons or polygon_openings = no leaves them out and says so, --polygons asks for them over a file that says no): check measures their ratios with their area and their edge, and convert writes them to G-code, HP-GL and a drawing (a closed polyline of their corners).
--min-web MM (0.1 by default, 0 to 5; 0 gives no warning) warns, in check and in convert, of two openings whose web (the sheet that stays between them) is narrower, or that touch or overlap; it never stops convert. Two openings of the same form, size and place are one hole: the second is left out, with a note on the standard error. check prints how many openings there are of each form and the paste they hold; check --json prints that and the rest of the result as one JSON object.
--feed MM_MIN (1 to 30000, 600 by default) is the speed of the cut, --smax N (1 to 100000, 1000 by default) the top of the laser power scale and --passes N (1 to 10, 1 by default) how many times every contour is cut, all the contours once before the next pass.
A file ending in .dxf is a drawing: its circles are round openings and its closed rectangles with the sides along the axes are rectangular ones (the unit of the drawing is read); any other entity is a note and, as for a layer, convert refuses to write unless --force is given.
--extra-reduction-round MM, --extra-reduction-rect MM and --extra-reduction-obround MM (0 by default, -0.5 to 0.5) take that much more from each side of the openings of one form (negative makes them larger), on top of the reduction of the material.
--windowpane-min MM (0 by default: none, up to 50) splits a rectangular opening whose smaller side is at least that into panes no larger than --windowpane-pane MM (1.5) with --windowpane-web MM (0.3) of sheet between them, so that a thermal pad is not one hole.
--panel CxR (1x1 by default, up to 50x50) repeats the board C times side by side and R times one above another, with --panel-pitch X,Y mm from a board to the next one; the panel is made before --mirror. --panel-turn DEG (0, 90, 180 or 270, counterclockwise; panel_turn_deg) turns boards of the panel, all of them or every second column, row or board (--panel-turn-every), about the middle of the openings of the board or about --panel-turn-center X,Y.
compare reads the pads of the paste layer (with --panel and --mirror as convert has them) and the openings of a drawing, and says which pads have no opening, which openings are on no pad or go more than --tolerance MM (compare_tolerance_mm, 0.05 by default) past their pad, and how much of the area of the pads is open; a pad and a polygon are compared by the box that holds them. It ends with 1 when the places do not agree, when a pad is less open than compare_min_open_percent of the settings file (40 by default, 0 for no minimum) or part of a file could not be looked at.

OUT ending in .plt (or .hpgl, .hp, .hgl) is HP-GL for a plotter, OUT ending in .dxf is the drawing of the openings as the stencil has them (circles and rectangles in mm, the counterpart of the drawing that convert reads; an obround opening is refused unless --force leaves it out; --create, the default, refuses a file that exists and --overwrite replaces it; --origin and --bed do not apply); OUT ending in .nc, .ngc, .gcode, .gc, .tap, .cnc or .txt, or with no ending, is G-code for a laser; any other ending is refused. A G-code or HP-GL file that exists is replaced when it is a program of eh3d-stencilcam; another file only with --overwrite, --create replaces none, and a layer or drill file of a board is never written over. convert refuses to write when an opening cannot release the paste (aspect ratio under 1.5 or
area ratio under 0.66), or when the layer has pads, tracks or regions that cannot become openings, or when the reader doubts that the layer is whole or in these units (it may be cut short), unless --force is given. It also refuses, without --force, a layer whose file says it is not a paste layer, a drawing that may be cut short or does not say its unit, and an opening that lies inside another one; check does not pass any of them. --mirror is for the stencil of the bottom side: a layer that says which side it is of is warned about when the two do not agree.

Exit codes: 0 done; 1 a check that did not pass (an opening that will not release the paste in check or convert, or a layer that cannot all become openings, also in check, where it is inconclusive: a part that cannot become an opening, a file that may be cut short, no opening at all; inconclusive_exit_zero = yes in stencil.cfg ends an inconclusive check with 0) or a file that cannot be read or written; 2 a mistake in what was asked (an unknown command, option or setting, a value that does not make sense or something a command needs that is missing).";

/// The mark in front of an error that is a check that did not pass; it ends with 1 like a failure of the work, and not with 2 like a wrong use of the command line.
const NOT_PASSED: char = '\u{1}';

fn not_passed(text: String) -> String {
    format!("{NOT_PASSED}{text}")
}

/// The link to the EH3D server for `--to-server`: the keys of the settings file, which must name a server and hold its token.
fn link_settings(config: Option<&str>) -> Result<LinkSettings, String> {
    let path =
        config.ok_or("--to-server needs --config FILE with server_address and server_token")?;
    let settings = server::settings_from_file(path)?;
    server::require(&settings)?;
    Ok(settings)
}

/// `server [status] [--config FILE]`: the link, with the token as `***`, and what the server answers.
fn server_command(mut args: Vec<String>) -> Result<(), String> {
    let config = flag(&mut args, "--config")?;
    let word = args.first().cloned().unwrap_or_else(|| "status".into());
    finish(&args, 1)?;
    if word != "status" {
        return Err(format!("server {word}: unknown (use: server status)"));
    }
    let (settings, chosen) = match config {
        Some(path) => {
            let settings = server::settings_from_file(&path)?;
            let text = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
            let chosen = config::language_choice(&text).map_err(|e| format!("{path}: {e}"))?;
            (settings, chosen)
        }
        None => (LinkSettings::default(), None),
    };
    print!(
        "{}",
        server::status_report(settings, server::language(chosen))?
    );
    Ok(())
}

/// Keeps a file on the server and says so; the file was already written, so a refusal is told as such.
fn keep(
    link: &LinkSettings,
    name: &str,
    format: &str,
    data: &[u8],
    params: &[(&str, &str)],
    chosen: Option<eh3d_stencilcam::lang::Lang>,
) -> Result<(), String> {
    let lang = server::language(chosen);
    let line = server::keep(link.clone(), name, format, data, params, lang)
        .map_err(|e| format!("{name}: not kept on the server: {e}"))?;
    println!("{line}");
    Ok(())
}

/// An option that is two numbers, `X,Y`.
fn pair_arg(name: &str, text: &str) -> Result<(f64, f64), String> {
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() != 2 {
        return Err(format!("{name} needs two numbers, X,Y"));
    }
    Ok((num(parts[0], name)?, num(parts[1], name)?))
}

/// A lead of one form: the option when it is given, otherwise what the file says (`None`: the lead of every other opening).
fn lead_option(
    args: &mut Vec<String>,
    name: &str,
    from_file: Option<f64>,
) -> Result<Option<f64>, String> {
    match flag(args, name)? {
        Some(v) => config::parse_lead(name, &v).map(Some),
        None => Ok(from_file),
    }
}

/// The profile of the material and of the sheet, and the sheet when one was chosen (`--sheet-file` and `--sheet`, or `sheet_file` and `sheet_name` of the settings file).
fn profile(
    args: &mut Vec<String>,
    cfg_sheet: (Option<String>, Option<String>),
) -> Result<(Profile, Option<SheetSpec>), String> {
    let mut p = Profile::of(match flag(args, "--material")? {
        Some(m) => Material::parse(&m)?,
        None => Material::Mylar,
    });
    let thickness = flag(args, "--thickness")?;
    let shrink = flag(args, "--shrink")?;
    let sheet_file = flag(args, "--sheet-file")?.or(cfg_sheet.0);
    let sheet_name = flag(args, "--sheet")?.or(cfg_sheet.1);
    let sheet = match (&sheet_file, &sheet_name) {
        (Some(file), Some(name)) => Some(eh3d_stencilcam::crib::sheet_from_file(file, name)?),
        (None, None) => None,
        _ => {
            return Err(
                "the sheet file and the sheet name go together (--sheet-file and --sheet, or sheet_file and sheet_name)"
                    .into(),
            )
        }
    };
    if let Some(s) = &sheet {
        if thickness.is_some() || shrink.is_some() {
            return Err(format!(
                "the sheet '{}' gives the thickness and the reduction: do not give {} too",
                s.name,
                if thickness.is_some() {
                    "--thickness"
                } else {
                    "--shrink"
                }
            ));
        }
        s.apply(&mut p);
    }
    if let Some(v) = thickness {
        p.thickness_mm = num(&v, "--thickness")?;
    }
    if let Some(v) = shrink {
        p.shrink_percent = num(&v, "--shrink")?;
    }
    if let Some(v) = flag(args, "--radius")? {
        p.corner_radius_mm = num(&v, "--radius")?;
    }
    let crib = flag(args, "--crib")?;
    let laser = flag(args, "--crib-laser")?;
    let kerf = flag(args, "--kerf")?;
    let crib_kerf = match (&crib, &laser) {
        (Some(file), Some(name)) => {
            if kerf.is_some() {
                return Err("--kerf and --crib give the kerf twice: use one".into());
            }
            Some(eh3d_stencilcam::crib::kerf_from_file(file, name)?)
        }
        (None, None) => None,
        _ => return Err("--crib FILE and --crib-laser NAME go together".into()),
    };
    let kerf = kerf.map(|v| num(&v, "--kerf")).transpose()?;
    match &sheet {
        Some(s) if s.kerf_mm > 0.0 => {
            if crib_kerf.is_some() || kerf.is_some() {
                return Err(format!(
                    "the sheet '{}' has a kerf of its own ({} mm): do not give --kerf or --crib too",
                    s.name, s.kerf_mm
                ));
            }
            p.kerf_mm = s.kerf_mm;
        }
        Some(s) => {
            p.kerf_mm = crib_kerf.or(kerf).ok_or_else(|| {
                format!(
                    "the sheet '{}' takes its kerf from a laser of the crib: give --crib FILE and --crib-laser NAME (or --kerf MM)",
                    s.name
                )
            })?;
        }
        None => {
            if let Some(k) = crib_kerf.or(kerf) {
                p.kerf_mm = k;
            }
        }
    }
    p.validate().map_err(|e| match &sheet {
        Some(s) => format!("sheet '{}': {e}", s.name),
        None => e,
    })?;
    Ok((p, sheet))
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    if args.is_empty() || args[0] == "help" || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let cmd = args.remove(0);
    if cmd == "gui" {
        // the window takes one layer at most and the settings file
        flag(&mut args, "--config")?;
        if let Some(option) = args.iter().find(|a| a.starts_with('-')) {
            return Err(format!("{option}: unknown option (see help)"));
        }
        finish(&args, 1)?;
        // a build with the window never gets here (main opens it): this one is only a command line
        return Err("this build has no window: build it with --features gui".into());
    }
    if cmd == "config" {
        finish(&args, 0)?;
        print!("{}", config::default_file());
        return Ok(());
    }
    if cmd == "project" {
        return project(args);
    }
    if cmd == "server" {
        return server_command(args);
    }
    let mut settings = config::Settings::default();
    let mut cfg_sheet = (None, None);
    // the files the options name, noted before the options are taken from the line: none of them may be written over
    let mut read_files: Vec<String> = args
        .windows(2)
        .filter(|w| matches!(w[0].as_str(), "--config" | "--crib" | "--sheet-file"))
        .map(|w| w[1].clone())
        .collect();
    let config_path = flag(&mut args, "--config")?;
    if let Some(path) = &config_path {
        let text = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        settings = config::parse(&text).map_err(|e| format!("{path}: {e}"))?;
        cfg_sheet = config::sheet_choice(&text);
        read_files.extend(cfg_sheet.0.clone());
    }
    // the language of the translated sentences: the one chosen in the file, or that of the system
    let spoken = settings
        .language
        .unwrap_or_else(eh3d_stencilcam::lang::Lang::from_env);
    let lead_in = match flag(&mut args, "--lead-in")? {
        Some(v) => config::parse_lead("--lead-in", &v)?,
        None => settings.lead_in_mm,
    };
    let lead_out = match flag(&mut args, "--lead-out")? {
        Some(v) => config::parse_lead("--lead-out", &v)?,
        None => settings.lead_out_mm,
    };
    let round_in = lead_option(&mut args, "--lead-in-round", settings.lead_in_round_mm)?;
    let round_out = lead_option(&mut args, "--lead-out-round", settings.lead_out_round_mm)?;
    let rect_in = lead_option(&mut args, "--lead-in-rect", settings.lead_in_rect_mm)?;
    let rect_out = lead_option(&mut args, "--lead-out-rect", settings.lead_out_rect_mm)?;
    let leads = FormLeads {
        general: Lead {
            in_mm: lead_in,
            out_mm: lead_out,
        },
        round: Lead {
            in_mm: round_in.unwrap_or(lead_in),
            out_mm: round_out.unwrap_or(lead_out),
        },
        rect: Lead {
            in_mm: rect_in.unwrap_or(lead_in),
            out_mm: rect_out.unwrap_or(lead_out),
        },
    };
    let (p, sheet) = profile(&mut args, cfg_sheet)?;
    let origin = flag(&mut args, "--origin")?
        .map(|v| pair_arg("--origin", &v))
        .transpose()?;
    let bed = flag(&mut args, "--bed")?
        .map(|v| pair_arg("--bed", &v))
        .transpose()?;
    if bed.is_some_and(|b| b.0 <= 0.0 || b.1 <= 0.0) {
        return Err("--bed needs a width and a height above 0".into());
    }
    let min_web = match flag(&mut args, "--min-web")? {
        Some(v) => config::parse_min_web("--min-web", &v)?,
        None => settings.min_web_mm,
    };
    // the command line wins over the sheet, and the sheet over the settings file
    let base = openings::Limits {
        min_aspect: settings.min_aspect,
        min_area: settings.min_area,
    };
    let base = match &sheet {
        Some(s) => s.limits(base)?,
        None => base,
    };
    let limits = openings::Limits {
        min_aspect: match flag(&mut args, "--min-aspect")? {
            Some(v) => config::parse_min_aspect("--min-aspect", &v)?,
            None => base.min_aspect,
        },
        min_area: match flag(&mut args, "--min-area")? {
            Some(v) => config::parse_min_area("--min-area", &v)?,
            None => base.min_area,
        },
    };
    let polygons_flag = switch(&mut args, "--polygons");
    let no_polygons_flag = switch(&mut args, "--no-polygons");
    if polygons_flag && no_polygons_flag {
        return Err("--polygons and --no-polygons say opposite things: use one".into());
    }
    let rules = openings::ShapeRules {
        region_fit_percent: match flag(&mut args, "--region-fit")? {
            Some(v) => config::parse_region_fit("--region-fit", &v)?,
            None => settings.region_fit_percent,
        },
        unite_flash_shapes: settings.unite_flash_shapes,
        compose: settings.compose(),
        polygon_openings: !no_polygons_flag && (settings.polygon_openings || polygons_flag),
    };
    let mut layout = settings.layout;
    for (name, slot) in [
        ("--extra-reduction-round", &mut layout.extra_round_mm),
        ("--extra-reduction-rect", &mut layout.extra_rect_mm),
        ("--extra-reduction-obround", &mut layout.extra_obround_mm),
        ("--windowpane-min", &mut layout.pane_min_mm),
        ("--windowpane-pane", &mut layout.pane_mm),
        ("--windowpane-web", &mut layout.pane_web_mm),
    ] {
        if let Some(v) = flag(&mut args, name)? {
            *slot = config::parse_mm(name, &v)?;
        }
    }
    if let Some(v) = flag(&mut args, "--panel")? {
        let (columns, rows) = v
            .split_once(['x', 'X'])
            .ok_or("--panel needs columns and rows, CxR")?;
        layout.panel_columns = config::parse_count("--panel", columns)?;
        layout.panel_rows = config::parse_count("--panel", rows)?;
    }
    if let Some(v) = flag(&mut args, "--panel-pitch")? {
        let (x, y) = pair_arg("--panel-pitch", &v)?;
        (layout.panel_pitch_x_mm, layout.panel_pitch_y_mm) = (x, y);
    }
    if let Some(v) = flag(&mut args, "--panel-turn")? {
        layout.turn_deg = config::parse_turn("--panel-turn", &v)?;
    }
    if let Some(v) = flag(&mut args, "--panel-turn-every")? {
        config::layout_key(&mut layout, "panel_turn_every", &v)?;
    }
    if let Some(v) = flag(&mut args, "--panel-turn-center")? {
        let (x, y) = pair_arg("--panel-turn-center", &v)?;
        (layout.turn_center_x_mm, layout.turn_center_y_mm) = (Some(x), Some(y));
    }
    layout.validate()?;
    let tolerance = flag(&mut args, "--tolerance")?;
    if tolerance.is_some() && cmd != "compare" {
        return Err("--tolerance is an option of compare".into());
    }
    let tolerance = match tolerance {
        Some(v) => config::parse_tolerance("--tolerance", &v)?,
        None => settings.compare_tolerance_mm,
    };
    let json = switch(&mut args, "--json");
    let to_server = switch(&mut args, "--to-server");
    if to_server && !(cmd == "convert" || (cmd == "check" && json)) {
        return Err("--to-server is an option of convert and of check --json".into());
    }
    // the link is checked before any work is done
    let link = if to_server {
        Some(link_settings(config_path.as_deref())?)
    } else {
        None
    };
    let mirror = switch(&mut args, "--mirror");
    let force = switch(&mut args, "--force");
    let create = switch(&mut args, "--create");
    let overwrite = switch(&mut args, "--overwrite");
    if create && overwrite {
        return Err("--create and --overwrite say opposite things: use one".into());
    }
    if (create || overwrite) && cmd != "convert" {
        return Err("--create and --overwrite are options of convert".into());
    }
    let feed = match flag(&mut args, "--feed")? {
        Some(v) => config::parse_feed("--feed", &v)?,
        None => settings.feed_mm_min,
    };
    let smax = match flag(&mut args, "--smax")? {
        Some(v) => config::parse_smax("--smax", &v)?,
        None => settings.smax,
    };
    let passes = match flag(&mut args, "--passes")? {
        Some(v) => config::parse_passes("--passes", &v)?,
        None => settings.passes,
    };
    let laser_wait = flag(&mut args, "--laser-wait")?
        .map(|v| num(&v, "--laser-wait"))
        .transpose()?
        .unwrap_or(settings.laser_wait_s);
    if !(0.0..=60.0).contains(&laser_wait) {
        return Err(format!(
            "--laser-wait {laser_wait} must be from 0 to 60 seconds"
        ));
    }
    let rapid = match flag(&mut args, "--rapid")? {
        Some(v) => config::parse_rapid("--rapid", &v)?,
        None => settings.rapid_mm_min,
    };
    let max_bytes = flag(&mut args, "--max-bytes")?
        .map(|v| {
            v.trim()
                .parse::<usize>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| format!("--max-bytes '{v}' must be a whole number of bytes above 0"))
        })
        .transpose()?
        .unwrap_or(eh3d_parser_gerber::InputLimits::default().max_bytes);
    let arc_tolerance = flag(&mut args, "--arc-tolerance")?
        .map(|v| num(&v, "--arc-tolerance"))
        .transpose()?
        .unwrap_or(eh3d_gerberviewer::scene::DEFAULT_ARC_TOLERANCE_MM);
    if !(0.0001..=1.0).contains(&arc_tolerance) {
        return Err(format!(
            "--arc-tolerance {arc_tolerance} must be from 0.0001 to 1 mm"
        ));
    }
    let hide = flag(&mut args, "--hide")?
        .map(|v| hidden_codes(&v))
        .transpose()?
        .unwrap_or_default();
    let layer = args
        .first()
        .ok_or_else(|| format!("{cmd} needs a paste layer"))?
        .clone();
    let two_files = cmd == "convert" || cmd == "compare";
    finish(&args, if two_files { 2 } else { 1 })?;
    // the output may not be the layer: the Gerber file would be overwritten with the G-code
    if cmd == "convert" {
        if let Some(out) = args.get(1) {
            if output_kind(out).is_none() {
                return Err(format!(
                    "{out}: unknown kind of output; name it .nc, .ngc, .gcode, .gc, .tap, .cnc or .txt for G-code, .plt, .hpgl, .hp or .hgl for a plot, .dxf for a drawing"
                ));
            }
            let same_as = |other: &str| match (
                std::path::Path::new(out).canonicalize(),
                std::path::Path::new(other).canonicalize(),
            ) {
                (Ok(a), Ok(b)) => a == b,
                _ => out == other,
            };
            if same_as(&layer) {
                return Err(format!(
                    "{out}: the output file is also the layer; write the stencil to a new file"
                ));
            }
            if std::path::Path::new(out)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("eh3d"))
            {
                return Err(format!(
                    "{out}: nothing is written over a project (.eh3d); `project convert` keeps a stencil inside it"
                ));
            }
            if read_files.iter().any(|f| same_as(f)) {
                return Err(format!(
                    "{out}: the output file is also an input of this run; write the stencil to a new file"
                ));
            }
        }
    }
    let bytes =
        read_layer_file(&layer, max_bytes, spoken.code()).map_err(|e| format!("{layer}: {e}"))?;
    let drawing = is_drawing(&layer);
    // whether the reader doubts that the shapes are the whole layer, or that they have this size
    let mut doubted = false;
    // what the file says it is: not a paste layer, or the paste layer of one side
    let mut function: Option<String> = None;
    let mut bottom: Option<bool> = None;
    let mut polygons: Vec<eh3d_stencilcam::polygon::Ring>;
    let (mut openings, mut notes, reader_notes, reader_errors) = if drawing {
        let text = String::from_utf8_lossy(&bytes);
        let (o, rings, n) =
            from_dxf_rules(&text, rules.polygon_openings).map_err(|e| format!("{layer}: {e}"))?;
        polygons = rings;
        if let Some(why) = drawing_doubts(&text) {
            eprintln!("warning: {layer}: {why}");
            doubted = true;
        }
        (o, n, Vec::new(), 0)
    } else {
        let reading = read_layer(&bytes, max_bytes, &hide).map_err(|e| format!("{layer}: {e}"))?;
        doubted = eh3d_gerberviewer::doubtful(&reading.file.diagnostics);
        function = eh3d_stencilcam::window::other_function(&reading.file.attributes);
        bottom = eh3d_stencilcam::window::paste_side(&reading.file.attributes);
        let shaped = from_gerber_rules(&reading.file, arc_tolerance, &rules);
        let mut shown = reading.shown;
        shown.extend(shaped.approximated);
        polygons = shaped.polygons;
        (shaped.openings, shaped.notes, shown, reading.errors)
    };
    match bottom {
        Some(true) if !mirror => eprintln!(
            "warning: {layer}: the file says it is the bottom paste layer; add --mirror, or the stencil is the wrong way round"
        ),
        Some(false) if mirror => eprintln!(
            "warning: {layer}: the file says it is the top paste layer, and --mirror turns it over"
        ),
        _ => {}
    }
    // the same hole twice is cut once: the second burns the edge of the first
    let (unique, duplicates_removed) = deduplicated(&openings, 0.001);
    if duplicates_removed > 0 {
        openings = unique;
        eprintln!("note: {duplicates_removed} opening(s) repeat another one (same form, size and place) and are left out");
    }
    // the panel is made of the board as it is read, and then the whole of it is turned over
    (openings, polygons) = layout.panel(&openings, &polygons)?;
    if mirror {
        // the polygons turn about the same line as the openings: the middle of the box of everything
        (openings, polygons) = eh3d_stencilcam::polygon::mirrored_with(&openings, &polygons);
    }
    for n in &notes {
        eprintln!("note: {n}");
    }
    for n in &reader_notes {
        eprintln!("note: {n}");
    }
    // what the reader lost is lost from the stencil too
    for _ in 0..reader_errors {
        notes.push(String::from("reader error"));
    }
    // an opening cut larger than its pad is refused even with --force
    if cmd == "convert" && openings::cut_larger(&notes) {
        return Err(not_passed(
            "clear polarity of the layer could not be cut out, so an opening would be larger than its pad; this is not lifted by --force (raise compose_max_cuts in the settings file)".into(),
        ));
    }
    // a stencil that leaves out pads is not the stencil of the board: it is written only when it is asked for
    if cmd == "convert" && !notes.is_empty() && !force {
        return Err(not_passed(format!(
            "{} part(s) of the layer cannot become openings (see the notes above): the stencil would be incomplete; use --force to write it anyway",
            notes.len()
        )));
    }
    // a layer that may be cut short or in other units may not be the whole stencil or have its size: it is written only when it is asked for
    if cmd == "convert" && doubted && !force {
        return Err(not_passed(
            eh3d_stencilcam::lang::Msg::DoubtfulRefused
                .tr(spoken)
                .to_string(),
        ));
    }
    let not_paste = function
        .as_ref()
        .map(|f| format!("the file says it is a {f} layer, not a paste layer"));
    if let Some(why) = &not_paste {
        eprintln!("warning: {layer}: {why}");
        if cmd == "convert" && !force {
            return Err(not_passed(format!("{why}; use --force to write it anyway")));
        }
    }
    if cmd == "compare" {
        let drawing = args
            .get(1)
            .ok_or("compare needs a paste layer and a drawing (.dxf) of the stencil")?;
        let mut unchecked: Vec<String> = Vec::new();
        if !notes.is_empty() {
            unchecked.push(format!(
                "{} part(s) of the layer cannot become openings",
                notes.len()
            ));
        }
        if doubted {
            unchecked.push("the layer file may be cut short or be in other units".to_string());
        }
        unchecked.extend(not_paste.clone());
        let text = read_layer_file(drawing, max_bytes, spoken.code())
            .map_err(|e| format!("{drawing}: {e}"))?;
        let (holes, rings, lost) = from_dxf_rules(&String::from_utf8_lossy(&text), true)
            .map_err(|e| format!("{drawing}: {e}"))?;
        for n in &lost {
            eprintln!("note: {drawing}: {n}");
        }
        if let Some(why) = drawing_doubts(&String::from_utf8_lossy(&text)) {
            eprintln!("warning: {drawing}: {why}");
            unchecked.push(why.to_string());
        }
        if !lost.is_empty() {
            unchecked.push(format!(
                "{} part(s) of the drawing are not openings",
                lost.len()
            ));
        }
        let found = compare::compare(&openings, &polygons, &holes, &rings, tolerance)?;
        if json {
            println!("{}", compare::json(&found, &unchecked));
        } else {
            for line in compare::report(&found) {
                println!("{line}");
            }
            for part in &unchecked {
                println!("  not checked: {part}");
            }
        }
        if !found.same_places() {
            return Err(not_passed(
                "the openings of the drawing do not agree with the pads of the paste layer".into(),
            ));
        }
        if let Some((pad, open)) = found.too_closed(settings.compare_min_open_percent) {
            return Err(not_passed(format!(
                "pad {pad} is only {open:.1} % open, under compare_min_open_percent ({})",
                settings.compare_min_open_percent
            )));
        }
        if found.pads == 0 {
            return Err(not_passed(
                "inconclusive: there is no pad to compare".into(),
            ));
        }
        if !unchecked.is_empty() && !settings.inconclusive_exit_zero {
            return Err(not_passed(format!(
                "inconclusive: {}",
                unchecked.join("; ")
            )));
        }
        return Ok(());
    }
    openings = layout.shaped(&openings, &p)?;
    let shown: Vec<_> = openings
        .iter()
        .map(|o| shrunk(o, &p))
        .collect::<Result<_, _>>()?;
    let mut problems = weak_with(&shown, p.thickness_mm, &limits)?;
    // the polygons as the paste sees them: their ratios are measured with their area and their edge
    let polygons_shown: Vec<eh3d_stencilcam::polygon::Ring> = polygons
        .iter()
        .map(|r| eh3d_stencilcam::polygon::shown(r, &p))
        .collect::<Result<_, _>>()?;
    let polygon_problems =
        eh3d_stencilcam::polygon::weak_with(&polygons_shown, p.thickness_mm, &limits, shown.len())?;
    let weak_openings = problems.len();
    // one list for the reasons, the openings first and the polygons after them (the numbers say which is which)
    problems.extend(
        polygon_problems
            .iter()
            .map(|(i, m)| (shown.len() + i, m.clone())),
    );
    let webs = eh3d_stencilcam::polygon::narrow_webs_with(&shown, &polygons_shown, min_web);
    if json && cmd != "check" {
        return Err("--json is an option of check".into());
    }
    if let Some(s) = &sheet {
        // the JSON of check is the whole of the standard output
        if json {
            eprintln!("note: {}", s.summary());
        } else {
            println!("{}", s.summary());
        }
    }
    for w in &webs {
        if w.web_mm <= 0.0 {
            eprintln!(
                "warning: openings {} and {} touch or overlap",
                w.first, w.second
            );
        } else {
            eprintln!(
                "warning: openings {} and {} are {:.3} mm apart (less than {min_web} mm): the sheet between them may break",
                w.first, w.second, w.web_mm
            );
        }
    }
    let enclosed = eh3d_stencilcam::polygon::enclosed(&shown, &polygons_shown);
    for (outer, inner) in &enclosed {
        eprintln!(
            "warning: opening {} lies inside opening {}: the cut of the outer one takes it away",
            inner + 1,
            outer + 1
        );
    }
    let swallowed = || {
        not_passed(format!(
            "{} opening(s) lie inside another one",
            enclosed.len()
        ))
    };
    // what `check` could not look at: with any of it, finding nothing is not a pass
    let mut unchecked: Vec<String> = Vec::new();
    if !notes.is_empty() {
        unchecked.push(format!(
            "{} part(s) of the layer cannot become openings",
            notes.len()
        ));
    }
    if doubted {
        unchecked.push("the layer file may be cut short or be in other units".to_string());
    }
    unchecked.extend(not_paste.clone());
    if openings.is_empty() && polygons.is_empty() {
        unchecked.push("there is no opening to check".to_string());
    }
    let unsure = || eh3d_stencilcam::lang::Msg::VerdictInconclusive.tr(spoken);
    let inconclusive = || {
        if unchecked.is_empty() || settings.inconclusive_exit_zero {
            Ok(())
        } else {
            Err(not_passed(format!(
                "inconclusive: {}",
                unchecked.join("; ")
            )))
        }
    };
    match cmd.as_str() {
        "check" if json => {
            let report = check_json_with_polygons(
                &shown,
                &polygons_shown,
                p.thickness_mm,
                p.shrink_percent,
                &problems[..weak_openings],
                &polygon_problems,
                &webs,
                duplicates_removed,
            )?;
            // the program that reads the report is told too that it is not the whole layer
            let report = if unchecked.is_empty() {
                report
            } else {
                eprintln!("{}", unsure());
                report.replacen('{', &format!("{{\"not_checked\":{},", unchecked.len()), 1)
            };
            println!("{report}");
            if let Some(link) = &link {
                let stem = std::path::Path::new(&layer)
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("layer");
                let (thickness, shrink) =
                    (p.thickness_mm.to_string(), p.shrink_percent.to_string());
                keep(
                    link,
                    &format!("{stem}.check.json"),
                    "application/json",
                    report.as_bytes(),
                    &[
                        ("command", "check"),
                        ("thickness_mm", thickness.as_str()),
                        ("shrink_percent", shrink.as_str()),
                    ],
                    settings.language,
                )?;
            }
            if problems.is_empty() && !enclosed.is_empty() {
                Err(swallowed())
            } else if problems.is_empty() {
                inconclusive()
            } else {
                Err(not_passed(format!(
                    "{} openings will not release the paste",
                    problems.len()
                )))
            }
        }
        "check" => {
            let mut all = shown
                .iter()
                .map(|o| ratios(o, p.thickness_mm))
                .collect::<Result<Vec<_>, _>>()?;
            for ring in &polygons_shown {
                all.push(eh3d_stencilcam::polygon::ratios(ring, p.thickness_mm)?);
            }
            println!(
                "{} openings; thickness {} mm, shrink {} %",
                openings.len() + polygons.len(),
                p.thickness_mm,
                p.shrink_percent
            );
            if let Some(a) = all.iter().map(|r| r.aspect).reduce(f64::min) {
                println!("smallest aspect ratio {a:.2} (at least {}), smallest area ratio {:.2} (at least {})", limits.min_aspect, all.iter().map(|r| r.area).fold(f64::INFINITY, f64::min), limits.min_area);
            }
            let s = summary(&shown, p.thickness_mm);
            let paste_ul =
                s.paste_ul + eh3d_stencilcam::polygon::paste_ul(&polygons_shown, p.thickness_mm);
            if polygons.is_empty() {
                println!(
                    "{} round, {} rectangular, {} obround; the openings hold {:.3} uL of paste",
                    s.round, s.rectangle, s.obround, paste_ul
                );
            } else {
                println!(
                    "{} round, {} rectangular, {} obround, {} polygon; the openings hold {:.3} uL of paste",
                    s.round,
                    s.rectangle,
                    s.obround,
                    polygons.len(),
                    paste_ul
                );
            }
            for (_, m) in &problems {
                println!("{m}");
            }
            if !unchecked.is_empty() {
                println!("{}", unsure());
                for part in &unchecked {
                    println!("  not checked: {part}");
                }
            }
            if problems.is_empty() && !enclosed.is_empty() {
                Err(swallowed())
            } else if problems.is_empty() {
                inconclusive()
            } else {
                Err(not_passed(format!(
                    "{} openings will not release the paste",
                    problems.len()
                )))
            }
        }
        "convert" => {
            let out = args.get(1).ok_or("convert needs an output file")?;
            // a program with no opening cuts nothing: it is not written, with --force either
            if openings.is_empty() && polygons.is_empty() {
                return Err(not_passed(
                    eh3d_stencilcam::lang::Msg::NoOpeningRefused
                        .tr(spoken)
                        .to_string(),
                ));
            }
            if !problems.is_empty() && !force {
                return Err(not_passed(format!("{} openings will not release the paste (run check to see them, or --force):\n{}", problems.len(), problems.iter().map(|(_, m)| m.as_str()).collect::<Vec<_>>().join("\n"))));
            }
            if !enclosed.is_empty() && !force {
                return Err(swallowed());
            }
            if is_drawing(out) {
                if origin.is_some() || bed.is_some() {
                    return Err("--origin and --bed are options of the G-code and HP-GL outputs, not of a drawing".into());
                }
                let (text, left_out) =
                    dxf_out::to_dxf_with_polygons(&shown, &polygons_shown, force)?;
                if left_out > 0 {
                    let name = dxf_out::undrawable_name(&shown);
                    eprintln!("note: {left_out} {name} opening(s) are not in the drawing");
                }
                let path = std::path::Path::new(out);
                if overwrite {
                    write_atomic(path, &text)?;
                } else {
                    dxf_out::write_new(path, &text)?;
                }
                println!(
                    "{} openings drawn in {out} (millimetres, after the reduction)",
                    shown.len() - left_out + polygons_shown.len()
                );
                return Ok(());
            }
            let target = std::path::Path::new(out);
            if create && target.exists() {
                return Err(format!(
                    "file_exists: {out} already exists; use --overwrite to replace it"
                ));
            }
            may_replace(target, overwrite)?;
            let mut once = paths(&openings, &p)?;
            let mut once_forms = forms(&openings);
            // the outlines of the polygons come after the openings; a lead-in follows them like the one of a rectangle
            once.extend(eh3d_stencilcam::polygon::paths(&polygons, &p)?);
            once_forms.extend(std::iter::repeat_n(
                openings::Form::Rectangle,
                polygons.len(),
            ));
            if let Some(o) = origin {
                move_to_origin(&mut once, o);
            }
            let is_plot = output_kind(out) == Some(OutputKind::Plot);
            if let Some(b) = bed {
                // a plot has no leads
                let walked = if is_plot {
                    FormLeads::uniform(0.0, 0.0)
                } else {
                    leads
                };
                if let Some(pt) = outside_bed_with_leads(&once, &once_forms, &walked, b) {
                    return Err(format!(
                        "the point {:.3},{:.3} falls outside the bed {},{} (the lead-in and the lead-out count); move the stencil with --origin",
                        pt.0, pt.1, b.0, b.1
                    ));
                }
            }
            // every contour is cut `passes` times: all the contours once, then all of them again
            let (all, all_forms) = repeated(&once, &once_forms, passes);
            let estimate = if rapid > 0.0 && !is_plot {
                Some(estimate_time_with_forms(
                    &all, &all_forms, feed, laser_wait, &leads, rapid,
                )?)
            } else {
                None
            };
            let text = if is_plot {
                hpgl(&all)
            } else {
                let head = header(&Header {
                    generator: "eh3d-stencilcam",
                    version: env!("CARGO_PKG_VERSION"),
                    source: Some((
                        std::path::Path::new(&layer)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("layer"),
                        sha256_hex(&bytes),
                    )),
                    tools: "laser",
                });
                format!(
                    "{head}{}",
                    gcode_with_form_leads(&all, &all_forms, feed, smax as u32, laser_wait, &leads)?
                )
            };
            write_atomic(std::path::Path::new(out), &text)?;
            println!("{} openings written to {out}", once.len());
            if passes > 1 {
                println!("{passes} passes over every contour");
            }
            if let Some(t) = estimate {
                println!(
                    "estimated time: {} ({} cutting, {} waiting for the laser, {} moving); the acceleration of the machine is not counted",
                    duration_text(t.total_s()),
                    duration_text(t.cutting_s),
                    duration_text(t.waiting_s),
                    duration_text(t.rapid_s)
                );
            }
            if let Some(link) = &link {
                let (thickness, shrink) =
                    (p.thickness_mm.to_string(), p.shrink_percent.to_string());
                let (feed_text, smax_text, passes_text, count) = (
                    feed.to_string(),
                    smax.to_string(),
                    passes.to_string(),
                    once.len().to_string(),
                );
                keep(
                    link,
                    out,
                    server::media_type(out),
                    text.as_bytes(),
                    &[
                        ("command", "convert"),
                        ("thickness_mm", thickness.as_str()),
                        ("shrink_percent", shrink.as_str()),
                        ("feed_mm_min", feed_text.as_str()),
                        ("smax", smax_text.as_str()),
                        ("passes", passes_text.as_str()),
                        ("openings", count.as_str()),
                    ],
                    settings.language,
                )?;
            }
            Ok(())
        }
        other => Err(format!("{other}: unknown command (see help)")),
    }
}

/// `project info FILE` and `project convert FILE [--layer NAME] [--plt] [options of convert]`: the paste layers of the job of a `.eh3d` project and the stencils kept in the branch
/// `stencilcam/`. Each layer is turned into a stencil by `convert` itself, with the same options and the same refusals.
fn project(mut args: Vec<String>) -> Result<(), String> {
    const USAGE: &str = "project needs info or convert and a project (project info FILE.eh3d, project convert FILE.eh3d [--layer NAME] [--plt] [options of convert])";
    if args.len() < 2 {
        return Err(USAGE.into());
    }
    let what = args.remove(0);
    let file = std::path::PathBuf::from(args.remove(0));
    match what.as_str() {
        "info" => {
            if let Some(extra) = args.first() {
                return Err(format!("{extra}: unexpected argument (see help)"));
            }
            let (lines, state) = suite::describe(&eh3dfile::KIT, &file)?;
            for line in lines {
                println!("{line}");
            }
            if state.out_of_date {
                let why = suite::out_of_date_message(&eh3dfile::KIT);
                return Err(format!("{NOT_PASSED}{why}"));
            }
            Ok(())
        }
        "convert" => {
            let named = flag(&mut args, "--layer")?;
            let plt = switch(&mut args, "--plt");
            if args
                .iter()
                .any(|a| matches!(a.as_str(), "--create" | "--overwrite"))
            {
                return Err("--create and --overwrite are options of a DXF output".into());
            }
            // the mark is taken before the layers are read: what another program saves after it is not written over
            let seen = eh3dfile::mark_of(&file)?;
            let layers = eh3dfile::paste_layers(&file)?;
            let chosen = match &named {
                Some(name) => vec![eh3dfile::choose(&layers, name)?.clone()],
                None => layers.clone(),
            };
            // every stencil is made before one is kept, so a refusal leaves the project as it was
            let mut made = Vec::new();
            for layer in chosen {
                let name = eh3dfile::result_name(&layers, &layer, if plt { "plt" } else { "nc" });
                let dir = eh3dfile::scratch_dir()?;
                let input = dir.join(layer.file_name());
                let output = dir.join(&name);
                let bytes = fs::write(&input, &layer.bytes)
                    .map_err(|e| format!("{}: {e}", input.display()))
                    .and_then(|()| {
                        let mut line = vec![
                            "convert".to_string(),
                            input.to_string_lossy().into_owned(),
                            output.to_string_lossy().into_owned(),
                        ];
                        line.extend(args.iter().cloned());
                        run(line)
                    })
                    .and_then(|()| {
                        fs::read(&output).map_err(|e| format!("{}: {e}", output.display()))
                    });
                let _ = fs::remove_dir_all(&dir);
                made.push((layer, name, bytes?));
            }
            for (layer, name, bytes) in made {
                for notice in eh3dfile::save_stencil_since(&file, &seen, &layer, &name, bytes)? {
                    eprintln!("note: {notice}");
                }
                println!(
                    "{name} kept in the branch {} of {}",
                    eh3dfile::KIT.branch,
                    file.display()
                );
            }
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

#[cfg(feature = "gui")]
fn open_window(files: Vec<std::path::PathBuf>) -> ExitCode {
    let lang = eh3d_stencilcam::lang::Lang::from_env();
    match eh3d_stencilcam::gui::run(files, lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the window could not be opened: {e}");
            ExitCode::from(1)
        }
    }
}

/// The picture mode: `--shot FILE.png` opens the window, saves what it draws as a PNG file and closes. The exit code is 0 when the file was written, 1 when it was not and 2 when the
/// arguments are wrong.
#[cfg(feature = "gui")]
fn take_picture(args: &[String]) -> ExitCode {
    let parsed = match eh3d_stencilcam::shot::parse_window_args(args, 1) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let Some(request) = parsed.shot else {
        eprintln!("error: --shot needs a file to write");
        return ExitCode::from(2);
    };
    match eh3d_stencilcam::gui::run_shot(parsed.files, parsed.lang, request) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the picture could not be taken: {e}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if eh3d_stencilcam::shot::wants_picture(&args) {
        #[cfg(feature = "gui")]
        return take_picture(&args);
        #[cfg(not(feature = "gui"))]
        {
            eprintln!("error: this build has no window: build it with --features gui");
            return ExitCode::from(1);
        }
    }
    #[cfg(feature = "gui")]
    if let Some(files) = eh3d_stencilcam::window::window_files(&args) {
        return open_window(files);
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => match e.strip_prefix(NOT_PASSED) {
            Some(text) => {
                eprintln!("error: {text}");
                ExitCode::from(1)
            }
            None => {
                eprintln!("error: {e}");
                ExitCode::from(if is_usage(&e) { 2 } else { 1 })
            }
        },
    }
}

/// Whether an error is a wrong use of the command line (an unknown command, option or setting, a value that does not make sense or something a command needs that
/// is missing), which ends with 2; every other error is a failure of the work (a file that cannot be read or written), which ends with 1 like a check that did not pass.
fn is_usage(message: &str) -> bool {
    const USAGE: [&str; 13] = [
        "unknown ",
        "(see help)",
        "unexpected argument",
        " needs ",
        "is not a number",
        "is not a material",
        "is an option of",
        "go together",
        ": line ",
        " must be ",
        "is not a setting",
        "has no value",
        "is given twice",
    ];
    USAGE.iter().any(|m| message.contains(m))
}

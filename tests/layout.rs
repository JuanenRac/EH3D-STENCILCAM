// =============================================================================
// EH3D-STENCILCAM - tests/layout.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The extra reduction by form, the panes, the panel, the comparison with the paste layer and the help that names every setting.

use eh3d_stencilcam::compare::{compare, json};
use eh3d_stencilcam::config::{default_file, parse, KEYS};
use eh3d_stencilcam::layout::Layout;
use eh3d_stencilcam::openings::{shrunk, Form, Opening};
use eh3d_stencilcam::profile::{Material, Profile};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-stencilcam");

/// A rectangle of 1 x 0.5 mm centred at (2, 2), a circle of 1 mm across centred at (8, 2) and a thermal pad of 4 x 4 mm centred at (15, 2).
const PADS: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,1.0X0.5*%\n%ADD11C,1.0*%\n%ADD12R,4.0X4.0*%\nD10*\nX20000Y20000D03*\nD11*\nX80000Y20000D03*\nD12*\nX150000Y20000D03*\nM02*\n";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "eh3d_stencilcam_layout_{tag}_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(BIN)
        .args(args)
        .output()
        .expect("the program runs");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Opening {
    Opening {
        x,
        y,
        w,
        h,
        form: Form::Rectangle,
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_default_layout_changes_nothing() {
    let p = Profile::of(Material::Mylar);
    let pads = [rect(1.0, 1.0, 4.0, 4.0), rect(10.0, 1.0, 0.5, 1.0)];
    let layout = Layout::default();
    assert_eq!(layout.shaped(&pads, &p).unwrap(), pads);
    let (copies, rings) = layout.panel(&pads, &[]).unwrap();
    assert_eq!(copies, pads);
    assert!(rings.is_empty());
}

#[test]
fn the_extra_reduction_is_taken_from_each_side_of_its_form_only() {
    let p = Profile::of(Material::Mylar);
    let pads = [
        rect(0.0, 0.0, 2.0, 1.0),
        Opening {
            form: Form::Round,
            ..rect(5.0, 0.0, 1.0, 1.0)
        },
    ];
    let layout = Layout {
        extra_rect_mm: 0.05,
        ..Layout::default()
    };
    let out = layout.shaped(&pads, &p).unwrap();
    let (before, after) = (shrunk(&pads[0], &p).unwrap(), shrunk(&out[0], &p).unwrap());
    assert!(near(before.w - after.w, 0.1) && near(before.h - after.h, 0.1));
    assert!(near(after.x, before.x) && near(after.y, before.y));
    assert_eq!(out[1], pads[1]);
    let eaten = Layout {
        extra_round_mm: 0.5,
        ..Layout::default()
    };
    assert!(eaten.shaped(&pads, &p).unwrap_err().contains("is gone"));
}

#[test]
fn a_large_rectangle_is_split_into_panes_with_the_web_between_them() {
    let p = Profile::of(Material::Mylar);
    let pads = [rect(3.0, 4.0, 4.0, 4.0), rect(20.0, 4.0, 1.0, 1.0)];
    let layout = Layout {
        pane_min_mm: 2.0,
        ..Layout::default()
    };
    let out = layout.shaped(&pads, &p).unwrap();
    let whole = shrunk(&pads[0], &p).unwrap();
    let panes: Vec<Opening> = out
        .iter()
        .take(out.len() - 1)
        .map(|o| shrunk(o, &p).unwrap())
        .collect();
    assert_eq!(panes.len(), 9, "{panes:?}");
    assert_eq!(out[9], pads[1], "a small pad stays as it is");
    for o in &panes {
        assert!(o.w <= layout.pane_mm + 1e-9 && o.h <= layout.pane_mm + 1e-9);
    }
    assert!(near(
        panes[1].x - panes[0].x,
        panes[0].w + layout.pane_web_mm
    ));
    // the panes fill the hole that the pad would have had, from edge to edge
    assert!(near(panes[0].x - panes[0].w / 2.0, whole.x - whole.w / 2.0));
    assert!(near(panes[2].x + panes[2].w / 2.0, whole.x + whole.w / 2.0));
    assert!(near(panes[8].y + panes[8].h / 2.0, whole.y + whole.h / 2.0));
}

#[test]
fn a_panel_repeats_the_board_row_by_row_and_needs_its_pitch() {
    let layout = Layout {
        panel_columns: 2,
        panel_rows: 3,
        panel_pitch_x_mm: 10.0,
        panel_pitch_y_mm: 5.0,
        ..Layout::default()
    };
    let ring = vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
    let (out, rings) = layout
        .panel(&[rect(1.0, 1.0, 1.0, 1.0)], std::slice::from_ref(&ring))
        .unwrap();
    assert_eq!(out.len(), 6);
    assert_eq!(rings.len(), 6);
    assert_eq!((out[1].x, out[1].y), (11.0, 1.0));
    assert_eq!((out[5].x, out[5].y), (11.0, 11.0));
    assert_eq!(rings[5][0], (10.0, 10.0));
    let no_pitch = Layout {
        panel_columns: 2,
        ..Layout::default()
    };
    assert!(no_pitch
        .validate()
        .unwrap_err()
        .contains("panel_pitch_x_mm"));
}

#[test]
fn the_comparison_finds_what_is_missing_extra_and_out_of_place() {
    let pads = [rect(0.0, 0.0, 2.0, 2.0), rect(10.0, 0.0, 2.0, 2.0)];
    let same = compare(&pads, &[], &pads, &[], 0.0).unwrap();
    assert!(same.same_places());
    assert_eq!(same.coverage_percent, Some(100.0));
    let holes = [rect(0.5, 0.0, 2.0, 1.0), rect(30.0, 0.0, 1.0, 1.0)];
    let found = compare(&pads, &[], &holes, &[], 0.05).unwrap();
    assert_eq!(found.missing, vec![(2, 10.0, 0.0)]);
    assert_eq!(found.extra, vec![(2, 30.0, 0.0)]);
    assert_eq!(found.outside.len(), 1);
    assert!(near(found.outside[0].1, 0.5));
    assert_eq!(found.smallest, Some((1, 50.0)));
    assert!(json(&found, &[]).contains("\"missing\":[2],\"extra\":[2],\"outside\":[1]"));
    assert!(compare(&pads, &[], &holes, &[], f64::NAN).is_err());
}

#[test]
fn the_settings_file_has_the_layout_and_refuses_what_is_out_of_range() {
    let s = parse("windowpane_min_mm = 2\nextra_reduction_rect_mm = -0.02\npanel_columns = 3\npanel_pitch_x_mm = 40\ncompare_tolerance_mm = 0.2\n").unwrap();
    assert_eq!(s.layout.pane_min_mm, 2.0);
    assert_eq!(s.layout.extra_rect_mm, -0.02);
    assert_eq!(s.layout.panel_columns, 3);
    assert_eq!(s.layout.panel_pitch_x_mm, 40.0);
    assert_eq!(s.compare_tolerance_mm, 0.2);
    for bad in [
        "windowpane_pane_mm = 0\n",
        "extra_reduction_round_mm = 0.6\n",
        "panel_rows = 51\n",
        "panel_pitch_y_mm = -1\n",
        "windowpane_web_mm = 0\n",
        "compare_tolerance_mm = 6\n",
    ] {
        assert!(parse(bad).unwrap_err().starts_with("line 1:"), "{bad}");
    }
}

#[test]
fn the_help_and_the_default_file_name_every_setting_and_option() {
    let (code, help, _) = run(&["help"]);
    assert_eq!(code, 0);
    let file = default_file();
    for key in KEYS {
        assert!(help.contains(key), "the help does not name {key}");
        assert!(
            file.contains(&format!("{key} = ")),
            "the default file does not give {key}"
        );
    }
    for key in [
        "server_address",
        "server_token",
        "server_machine",
        "server_timeout_s",
        "server_retries",
        "server_mdns",
        "server_max_answer_mib",
    ] {
        assert!(help.contains(key), "the help does not name {key}");
    }
    for option in [
        "compare",
        "--tolerance",
        "--extra-reduction-round",
        "--windowpane-min",
        "--windowpane-pane",
        "--windowpane-web",
        "--panel",
        "--panel-pitch",
    ] {
        assert!(help.contains(option), "the help does not name {option}");
    }
}

#[test]
fn a_panel_with_panes_is_drawn_and_compares_with_its_paste_layer() {
    let dir = scratch("cli");
    let layer = dir.join("pads.gtp");
    fs::write(&layer, PADS).unwrap();
    let (layer, out) = (
        layer.to_string_lossy().into_owned(),
        dir.join("stencil.dxf").to_string_lossy().into_owned(),
    );
    let panel = ["--panel", "2x1", "--panel-pitch", "30,0"];
    let mut line = vec!["convert", &layer, &out, "--windowpane-min", "2"];
    line.extend(panel);
    line.push("--mirror");
    let (code, said, err) = run(&line);
    assert_eq!(code, 0, "{said}{err}");
    // two boards of one rectangle, one circle and nine panes
    assert!(said.starts_with("22 openings"), "{said}");
    let mut line = vec!["compare", &layer, &out, "--mirror"];
    line.extend(panel);
    let (code, said, err) = run(&line);
    assert_eq!(code, 0, "{said}{err}");
    assert!(
        said.contains("6 pads in the paste layer, 22 openings"),
        "{said}"
    );
    // without the panel the openings of the second board are on no pad
    let (code, said, _) = run(&["compare", &layer, &out, "--json"]);
    assert_eq!(code, 1);
    assert!(said.contains("\"extra\":[") && !said.contains("\"extra\":[]"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_wrong_layout_on_the_command_line_ends_with_2() {
    let dir = scratch("wrong");
    let layer = dir.join("pads.gtp");
    fs::write(&layer, PADS).unwrap();
    let layer = layer.to_string_lossy().into_owned();
    for extra in [
        &["--panel", "2x1"][..],
        &["--panel", "2"],
        &["--windowpane-web", "0"],
        &["--tolerance", "1"],
    ] {
        let mut line = vec!["check", layer.as_str()];
        line.extend(extra);
        let (code, _, err) = run(&line);
        assert_eq!(code, 2, "{extra:?}: {err}");
    }
    let (code, _, err) = run(&["compare", &layer]);
    assert_eq!(code, 2, "{err}");
    let _ = fs::remove_dir_all(&dir);
}

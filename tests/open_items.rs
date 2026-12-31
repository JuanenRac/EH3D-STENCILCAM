// =============================================================================
// EH3D-STENCILCAM - tests/open_items.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Values that make no sense are refused, and nothing that was lost or closed passes without a word.

use eh3d_stencilcam::compare::compare;
use eh3d_stencilcam::config;
use eh3d_stencilcam::dxf_in::from_dxf;
use eh3d_stencilcam::openings::{cut_larger, paste_volume_mm3, Form, Opening};
use eh3d_stencilcam::output::{output_kind, OutputKind};
use std::process::Command;

fn pad(w: f64, h: f64, form: Form) -> Opening {
    Opening {
        x: 0.0,
        y: 0.0,
        w,
        h,
        form,
    }
}

#[test]
fn the_end_of_the_name_chooses_the_output_or_refuses_it() {
    assert_eq!(output_kind("a.NC"), Some(OutputKind::Gcode));
    assert_eq!(output_kind("noext"), Some(OutputKind::Gcode));
    assert_eq!(output_kind("a.hpgl"), Some(OutputKind::Plot));
    assert_eq!(output_kind("a.dxf"), Some(OutputKind::Drawing));
    assert_eq!(output_kind("a.svg"), None);
    assert_eq!(output_kind("a.gbp"), None);
}

#[test]
fn a_wrong_output_or_number_ends_with_2_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let layer = dir.path().join("paste.gtp");
    std::fs::write(
        &layer,
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,1.0X0.5*%\nD10*\nX20000Y20000D03*\nM02*\n",
    )
    .unwrap();
    for (name, extra) in [
        ("a.svg", &[][..]),
        ("a.nc", &["--max-bytes", "-5"]),
        ("a.nc", &["--smax", "1.5"]),
    ] {
        let out = dir.path().join(name);
        let status = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
            .arg("convert")
            .arg(&layer)
            .arg(&out)
            .args(extra)
            .output()
            .unwrap()
            .status;
        assert_eq!(status.code(), Some(2), "{name} {extra:?}");
        assert!(!out.exists(), "{name} {extra:?}");
    }
}

#[test]
fn an_obround_holds_the_paste_of_its_shape() {
    let circle = paste_volume_mm3(&pad(1.0, 1.0, Form::Round), 0.1);
    let obround = paste_volume_mm3(&pad(1.0, 1.0, Form::Obround), 0.1);
    assert!((circle - obround).abs() < 1e-12, "{circle} {obround}");
}

#[test]
fn a_hash_inside_a_name_is_not_a_comment() {
    let (file, name) =
        config::sheet_choice("sheet_file = sheets#2.csv # mine\nsheet_name = Mylar#1\n");
    assert_eq!(file.as_deref(), Some("sheets#2.csv"));
    assert_eq!(name.as_deref(), Some("Mylar#1"));
}

#[test]
fn every_entity_that_is_left_out_is_counted() {
    let arc = "0\nARC\n10\n0\n20\n0\n40\n1\n";
    let text = format!(
        "0\nSECTION\n2\nENTITIES\n{}0\nENDSEC\n0\nEOF\n",
        arc.repeat(10)
    );
    let (_, notes) = from_dxf(&text).unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("dxf ARC:") && n.ends_with("(10 entities)")),
        "{notes:?}"
    );
}

#[test]
fn openings_that_barely_open_their_pads_are_found() {
    let pads = [pad(1.0, 1.0, Form::Rectangle)];
    let holes = [pad(0.2, 0.25, Form::Rectangle)];
    let found = compare(&pads, &[], &holes, &[], 0.05).unwrap();
    assert!(found.same_places());
    let (number, open) = found.too_closed(40.0).unwrap();
    assert_eq!(number, 1);
    assert!((open - 5.0).abs() < 1e-9, "{open}");
    assert!(found.too_closed(0.0).is_none());
}

#[test]
fn a_clear_shape_that_was_not_cut_out_is_told_apart_from_other_notes() {
    assert!(cut_larger(&["clear polarity is drawn as dark".to_string()]));
    assert!(!cut_larger(&[
        "a track at an angle was left out".to_string()
    ]));
}

// =============================================================================
// EH3D-STENCILCAM - tests/polygon.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Openings that follow a polygon or a track at an angle (`STNC-062`): on by default, off with `polygon_openings = no` or `--no-polygons`, shrunk and offset like the others, measured by their area and edge, and written by `convert` to G-code, HP-GL and a drawing.

use eh3d_stencilcam::config::Settings;
use eh3d_stencilcam::dxf_in::{from_dxf, from_dxf_rules};
use eh3d_stencilcam::dxf_out::to_dxf_with_polygons;
use eh3d_stencilcam::openings::{
    from_gerber_rules, mirrored as mirrored_openings, Form, Limits, Opening, ShapeRules,
};
use eh3d_stencilcam::polygon::{
    adjusted, bounds, mirrored, mirrored_with, narrowest_width, paste_ul, paths, ratios,
    region_ring, shown, track_ring, weak_with, x_extent,
};
use eh3d_stencilcam::profile::{Material, Profile};
use std::fs;
use std::process::Command;

const HEAD: &str = "%FSLAX24Y24*%\n%MOMM*%\n";
/// A triangle pad, 2 mm wide and 2 mm high, flashed at (2, 3).
const TRIANGLE: &str =
    "%AMTRI*\n4,1,3,-1,-1,1,-1,0,1,-1,-1,0*%\n%ADD10TRI*%\nD10*\nX20000Y30000D03*\n";
/// A track from (0, 0) to (3, 2) drawn with a pen of 0.4 mm.
const ANGLED: &str = "%ADD11C,0.4*%\nD11*\nX0Y0D02*\nX30000Y20000D01*\n";

fn parse(body: &str) -> eh3d_parser_gerber::GerberFile {
    eh3d_parser_gerber::parse(&format!("{HEAD}{body}M02*\n"))
}

fn on() -> ShapeRules {
    ShapeRules {
        polygon_openings: true,
        ..ShapeRules::default()
    }
}

/// Twice the area of a ring: positive when it goes counterclockwise.
fn signed_twice_area(ring: &[(f64, f64)]) -> f64 {
    (0..ring.len())
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum()
}

#[test]
fn the_settings_turn_the_polygons_on_and_the_plain_rules_leave_them_a_note() {
    // the plain rules of the library keep a polygon as a note, so that a caller that reads only the openings loses nothing without a word
    assert!(!ShapeRules::default().polygon_openings);
    // the settings of the program turn them on
    assert!(Settings::default().polygon_openings);
    assert!(Settings::default().shape_rules().polygon_openings);
    let angled = from_gerber_rules(&parse(ANGLED), 0.005, &ShapeRules::default());
    assert!(angled.polygons.is_empty() && angled.openings.is_empty());
    assert!(
        angled
            .notes
            .iter()
            .any(|n| n.contains("a track at an angle") && n.contains("polygon_openings")),
        "{:?}",
        angled.notes
    );
    let triangle = from_gerber_rules(&parse(TRIANGLE), 0.005, &ShapeRules::default());
    assert!(triangle.polygons.is_empty() && !triangle.notes.is_empty());
}

#[test]
fn a_track_at_an_angle_is_the_outline_of_its_pen() {
    let shaped = from_gerber_rules(&parse(ANGLED), 0.005, &on());
    assert!(shaped.notes.is_empty(), "{:?}", shaped.notes);
    assert!(shaped.openings.is_empty() && shaped.polygons.len() == 1);
    let (x0, y0, x1, y1) = bounds(&shaped.polygons[0]);
    // from (0, 0) to (3, 2) with a pen of 0.4: the box is 0.2 mm larger on every side
    assert!(
        (x0 + 0.2).abs() < 0.01 && (y0 + 0.2).abs() < 0.01,
        "{x0} {y0}"
    );
    assert!(
        (x1 - 3.2).abs() < 0.01 && (y1 - 2.2).abs() < 0.01,
        "{x1} {y1}"
    );
}

#[test]
fn a_region_that_is_not_a_rectangle_is_its_own_outline() {
    let shaped = from_gerber_rules(&parse(TRIANGLE), 0.005, &on());
    assert!(shaped.notes.is_empty(), "{:?}", shaped.notes);
    assert_eq!(shaped.polygons.len(), 1);
    let ring = &shaped.polygons[0];
    assert_eq!(ring.len(), 3, "{ring:?}");
    let (x0, y0, x1, y1) = bounds(ring);
    assert!(
        (x0 - 1.0).abs() < 1e-6 && (x1 - 3.0).abs() < 1e-6,
        "{x0} {x1}"
    );
    assert!(
        (y0 - 2.0).abs() < 1e-6 && (y1 - 4.0).abs() < 1e-6,
        "{y0} {y1}"
    );
}

#[test]
fn the_pads_that_are_rectangles_stay_openings_with_the_rule_on() {
    let body = "%ADD12R,2.0X1.0*%\nD12*\nX0Y0D03*\n";
    let shaped = from_gerber_rules(&parse(body), 0.005, &on());
    assert_eq!(shaped.openings.len(), 1);
    assert!(shaped.polygons.is_empty() && shaped.notes.is_empty());
}

#[test]
fn bad_outlines_are_refused_with_their_reason() {
    assert!(region_ring(&[(0.0, 0.0), (1.0, 0.0)]).is_err());
    assert!(region_ring(&[(0.0, 0.0), (1.0, f64::NAN), (0.0, 1.0)]).is_err());
    // three corners on a line have no area
    assert!(region_ring(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]).is_err());
    assert!(track_ring((0.0, 0.0), (1.0, 1.0), 0.0, 0.005).is_err());
    assert!(track_ring((0.0, 0.0), (f64::INFINITY, 1.0), 0.2, 0.005).is_err());
    assert!(track_ring((0.0, 0.0), (1.0, 1.0), 0.2, 0.0).is_err());
    // a ring written clockwise comes out counterclockwise, and the closing corner is dropped
    let ring = region_ring(&[(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (0.0, 0.0)]).unwrap();
    assert_eq!(ring.len(), 3);
    assert!(ring.contains(&(1.0, 0.0)) && signed_twice_area(&ring) > 0.0);
}

#[test]
fn the_cut_line_is_shrunk_offset_and_closed() {
    let square = region_ring(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    // mylar: shrink 10 %, kerf 0.10: the side is 2 * 0.9 = 1.8 and the line moves in by 0.05 on each side
    let p = Profile::of(Material::Mylar);
    let line = adjusted(&square, &p).unwrap();
    assert_eq!(line.first(), line.last());
    let (x0, y0, x1, y1) = bounds(&line);
    assert!((x1 - x0 - 1.7).abs() < 0.01, "{}", x1 - x0);
    assert!((y1 - y0 - 1.7).abs() < 0.01, "{}", y1 - y0);
    assert!(((x0 + x1) / 2.0 - 1.0).abs() < 1e-6, "centred");
    // no shrink and no kerf is the ring as it is
    let flat = Profile {
        shrink_percent: 0.0,
        kerf_mm: 0.0,
        reduction_mm: 0.0,
        ..p
    };
    let same = adjusted(&square, &flat).unwrap();
    assert_eq!(same.len(), 5);
    assert_eq!(paths(&[square.clone(), square], &flat).unwrap().len(), 2);
}

#[test]
fn a_polygon_that_is_gone_after_the_offset_is_an_error_and_nothing_is_cut() {
    let tiny = region_ring(&[(0.0, 0.0), (0.05, 0.0), (0.05, 0.05), (0.0, 0.05)]).unwrap();
    let p = Profile::of(Material::Mylar);
    let why = adjusted(&tiny, &p).unwrap_err();
    assert!(why.contains("gone"), "{why}");
    let ok = region_ring(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    assert!(paths(&[ok, tiny], &p).is_err());
}

#[test]
fn polygons_turn_over_with_the_mirror() {
    let ring = region_ring(&[(1.0, 0.0), (3.0, 0.0), (2.0, 2.0)]).unwrap();
    assert_eq!(x_extent(std::slice::from_ref(&ring)), Some((1.0, 3.0)));
    let m = mirrored(std::slice::from_ref(&ring), 0.0, 4.0);
    assert_eq!(x_extent(&m), Some((1.0, 3.0)));
    assert_eq!(m[0].len(), 3);
    // the corner at x = 3 is now at x = 1
    assert!(m[0].contains(&(1.0, 0.0)) && m[0].contains(&(2.0, 2.0)));
    // still counterclockwise
    let area: f64 = (0..3)
        .map(|i| {
            let (a, b) = (m[0][i], m[0][(i + 1) % 3]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    assert!(area > 0.0);
    assert_eq!(x_extent(&[]), None);
}

#[test]
fn the_setting_is_read_from_the_file_and_the_command_line_writes_the_polygons() {
    let dir = std::env::temp_dir().join(format!("eh3d_stencil_poly_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let layer = dir.join("paste.gtp");
    fs::write(&layer, format!("{HEAD}{TRIANGLE}{ANGLED}M02*\n")).unwrap();
    let out = dir.join("out.nc");
    let (layer_s, out_s) = (layer.to_str().unwrap(), out.to_str().unwrap());
    let run = |extra: &[&str]| {
        let mut args = vec!["convert", layer_s, out_s, "--thickness", "0.1"];
        args.extend_from_slice(extra);
        let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
            .args(&args)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    // on by default: two contours, the triangle and the track
    let (code, why) = run(&[]);
    assert_eq!(code, Some(0), "{why}");
    let text = fs::read_to_string(&out).unwrap();
    assert_eq!(text.matches("M3 S").count(), 2, "{text}");
    // off with the option: the layer is incomplete and nothing is written
    let _ = fs::remove_file(&out);
    let (code, why) = run(&["--no-polygons"]);
    assert_eq!(code, Some(1), "{why}");
    assert!(why.contains("polygon_openings") && !out.exists(), "{why}");
    // off through the file of settings, and the option over it
    let cfg = dir.join("stencil.cfg");
    fs::write(&cfg, "polygon_openings = no\n").unwrap();
    let (code, why) = run(&["--config", cfg.to_str().unwrap()]);
    assert_eq!(code, Some(1), "{why}");
    assert!(!out.exists());
    let (code, why) = run(&["--config", cfg.to_str().unwrap(), "--polygons"]);
    assert_eq!(code, Some(0), "{why}");
    assert!(out.exists());
    // the two options say opposite things
    let (code, why) = run(&["--polygons", "--no-polygons"]);
    assert_eq!(code, Some(1), "{why}");
    // a drawing holds the polygons as closed polylines, and the drawing reads back as the same layer
    let drawing = dir.join("out.dxf");
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .args([
            "convert",
            layer_s,
            drawing.to_str().unwrap(),
            "--thickness",
            "0.1",
        ])
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let text = fs::read_to_string(&drawing).unwrap();
    assert_eq!(text.matches("LWPOLYLINE").count(), 2, "{text}");
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .args(["check", drawing.to_str().unwrap(), "--thickness", "0.1"])
        .output()
        .unwrap();
    let said =
        String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{said}");
    assert!(said.starts_with("2 openings;"), "{said}");
    // check judges the ratios of the polygons: nothing is left unchecked, and a thick sheet makes them weak
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .args(["check", layer_s, "--thickness", "0.1"])
        .output()
        .unwrap();
    let said =
        String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{said}");
    assert!(said.contains("2 polygon"), "{said}");
    assert!(!said.contains("not checked"), "{said}");
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .args(["check", layer_s, "--thickness", "0.8", "--json"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(o.status.code(), Some(1), "{said}");
    assert!(
        said.contains("\"polygons\":2") && said.contains("\"weak_polygons\":[{\"polygon\":1"),
        "{said}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_ratios_of_a_polygon_are_worked_out_with_its_area_and_its_edge() {
    // a square of 2 mm on a sheet of 0.5 mm: the narrowest width is 2, the area 4 and the edge 8
    let square = region_ring(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let r = ratios(&square, 0.5).unwrap();
    assert!((r.aspect - 4.0).abs() < 1e-9, "{r:?}");
    assert!((r.area - 4.0 / (8.0 * 0.5)).abs() < 1e-9, "{r:?}");
    // the same square turned 45 degrees has the same ratios: the width is measured across the hull, not along the axes
    let s = 2.0_f64.sqrt();
    let diamond = region_ring(&[(s, 0.0), (2.0 * s, s), (s, 2.0 * s), (0.0, s)]).unwrap();
    let d = ratios(&diamond, 0.5).unwrap();
    assert!((d.aspect - r.aspect).abs() < 1e-6, "{d:?}");
    assert!((d.area - r.area).abs() < 1e-6, "{d:?}");
    assert!((narrowest_width(&diamond) - 2.0).abs() < 1e-6);
    // a long thin triangle is as narrow as its smallest height, not as its box
    let thin = region_ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 0.2)]).unwrap();
    let w = narrowest_width(&thin);
    assert!(w < 0.2 && w > 0.19, "{w}");
    // a thick sheet is a reason, named by the number after the openings
    let limits = Limits::default();
    assert!(weak_with(std::slice::from_ref(&square), 0.5, &limits, 3)
        .unwrap()
        .is_empty());
    let weak = weak_with(&[square, thin], 1.5, &limits, 3).unwrap();
    assert_eq!(weak.len(), 2, "{weak:?}");
    assert!(
        weak[0].1.starts_with("polygon opening 4 ") && weak[1].1.starts_with("polygon opening 5 "),
        "{weak:?}"
    );
    assert!(weak[1].1.contains("a sheet up to"), "{weak:?}");
    assert!(ratios(&[(0.0, 0.0), (1.0, 0.0)], 0.1).is_err());
    assert!(ratios(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], 0.0).is_err());
    // the paste a polygon holds is its area times the sheet
    let tri = region_ring(&[(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)]).unwrap();
    assert!((paste_ul(&[tri], 0.1) - 0.2).abs() < 1e-9);
}

#[test]
fn the_polygon_as_the_paste_sees_it_takes_the_shrink_and_the_reduction_but_not_the_kerf() {
    let square = region_ring(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let p = Profile::of(Material::Mylar);
    let (x0, y0, x1, y1) = bounds(&shown(&square, &p).unwrap());
    // 10 % smaller: 1.8 mm
    assert!((x1 - x0 - 1.8).abs() < 1e-9 && (y1 - y0 - 1.8).abs() < 1e-9);
    let reduced = Profile {
        reduction_mm: 0.1,
        ..p
    };
    let (x0, _, x1, _) = bounds(&shown(&square, &reduced).unwrap());
    assert!((x1 - x0 - 1.6).abs() < 0.01, "{}", x1 - x0);
    // the ring is not closed, the cut line is
    assert_eq!(shown(&square, &p).unwrap().len(), 4);
    assert_eq!(adjusted(&square, &p).unwrap().len(), 5);
}

#[test]
fn the_openings_and_the_polygons_are_mirrored_about_one_line() {
    let ring = region_ring(&[(1.0, 0.0), (3.0, 0.0), (2.0, 2.0)]).unwrap();
    let pad = Opening {
        x: 6.0,
        y: 1.0,
        w: 2.0,
        h: 1.0,
        form: Form::Rectangle,
    };
    // the box of everything goes from 1 to 7, so the line is at 4
    let (o, m) = mirrored_with(&[pad], std::slice::from_ref(&ring));
    assert!((o[0].x - 2.0).abs() < 1e-9, "{o:?}");
    assert_eq!(x_extent(&m), Some((5.0, 7.0)));
    // with no polygon it is the mirror of the openings alone
    let (alone, none) = mirrored_with(&[pad], &[]);
    assert!(none.is_empty() && alone == mirrored_openings(&[pad]));
}

#[test]
fn a_drawing_with_polygons_reads_back_and_a_drawing_that_holds_one_without_the_rule_is_a_note() {
    let ring = region_ring(&[(1.0, 0.0), (3.0, 0.0), (2.0, 2.0)]).unwrap();
    let pad = Opening {
        x: 6.0,
        y: 1.0,
        w: 2.0,
        h: 1.0,
        form: Form::Rectangle,
    };
    let (text, left_out) =
        to_dxf_with_polygons(&[pad], std::slice::from_ref(&ring), false).unwrap();
    assert_eq!(left_out, 0);
    // the same text for the same polygons
    assert_eq!(
        text,
        to_dxf_with_polygons(&[pad], std::slice::from_ref(&ring), false)
            .unwrap()
            .0
    );
    let (o, rings, notes) = from_dxf_rules(&text, true).unwrap();
    assert_eq!(o.len(), 1);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(rings.len(), 1);
    assert_eq!(rings[0].len(), 3);
    for corner in &ring {
        assert!(
            rings[0]
                .iter()
                .any(|q| (q.0 - corner.0).abs() < 1e-9 && (q.1 - corner.1).abs() < 1e-9),
            "{corner:?} in {:?}",
            rings[0]
        );
    }
    // without the rule the polyline is a note and the rectangle is still an opening
    let (o, rings, notes) = from_dxf_rules(&text, false).unwrap();
    assert!(
        rings.is_empty() && o.len() == 1 && notes.len() == 1,
        "{notes:?}"
    );
    assert_eq!(from_dxf(&text).unwrap().1.len(), 1);
    // a polygon alone is a drawing; nothing at all is an error
    assert!(to_dxf_with_polygons(&[], std::slice::from_ref(&ring), false).is_ok());
    assert!(to_dxf_with_polygons(&[], &[], false).is_err());
    assert!(to_dxf_with_polygons(&[pad], &[vec![(0.0, 0.0), (1.0, 0.0)]], false).is_err());
    // an open polyline and one with an arc are not polygons
    let open = text.replacen("70\n1\n", "70\n0\n", 2);
    assert!(from_dxf_rules(&open, true).unwrap().1.is_empty());
    let bulged = text.replacen("20\n0\n", "20\n0\n42\n0.5\n", 2);
    assert!(from_dxf_rules(&bulged, true).unwrap().1.is_empty());
}

#[test]
fn the_key_is_in_the_default_file_and_the_example_and_is_given_once() {
    assert!(eh3d_stencilcam::config::default_file().contains("\npolygon_openings = yes\n"));
    let example =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/stencil.cfg")).unwrap();
    assert!(example
        .replace("\r\n", "\n")
        .contains("\npolygon_openings = yes\n"));
    let parse = |t: &str| eh3d_stencilcam::config::parse(t);
    assert!(
        parse("polygon_openings = yes\n")
            .unwrap()
            .shape_rules()
            .polygon_openings
    );
    assert!(parse("polygon_openings = maybe\n").is_err());
    assert!(parse("polygon_openings = yes\npolygon_openings = no\n").is_err());
}

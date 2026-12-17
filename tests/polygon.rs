// =============================================================================
// EH3D-STENCILCAM - tests/polygon.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Openings that follow a polygon or a track at an angle (`STNC-062`): off by default, on with `polygon_openings`, shrunk and offset like the others, and written by `convert`.

use eh3d_stencilcam::config::Settings;
use eh3d_stencilcam::openings::{from_gerber_rules, ShapeRules};
use eh3d_stencilcam::polygon::{
    adjusted, bounds, mirrored, paths, region_ring, track_ring, x_extent,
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
fn polygons_are_off_by_default_and_what_they_would_open_is_a_note() {
    assert!(!ShapeRules::default().polygon_openings);
    assert!(!Settings::default().polygon_openings);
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
    let (code, why) = run(&[]);
    assert_eq!(code, Some(2), "{why}");
    assert!(why.contains("polygon_openings") && !out.exists(), "{why}");
    let (code, why) = run(&["--polygons"]);
    assert_eq!(code, Some(0), "{why}");
    let text = fs::read_to_string(&out).unwrap();
    // two contours: the triangle and the track
    assert_eq!(text.matches("M3 S").count(), 2, "{text}");
    // the same through the file of settings
    let cfg = dir.join("stencil.cfg");
    fs::write(&cfg, "polygon_openings = yes\n").unwrap();
    let _ = fs::remove_file(&out);
    let (code, why) = run(&["--config", cfg.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{why}");
    assert!(out.exists());
    // a drawing holds circles and rectangles only
    let drawing = dir.join("out.dxf");
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .args([
            "convert",
            layer_s,
            drawing.to_str().unwrap(),
            "--thickness",
            "0.1",
            "--polygons",
        ])
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(!drawing.exists());
    // check cannot look at their ratios and says so
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .args(["check", layer_s, "--thickness", "0.1", "--polygons"])
        .output()
        .unwrap();
    let said =
        String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "{said}");
    assert!(said.contains("polygon opening"), "{said}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_key_is_in_the_default_file_and_the_example_and_is_given_once() {
    assert!(eh3d_stencilcam::config::default_file().contains("\npolygon_openings = no\n"));
    let example =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/stencil.cfg")).unwrap();
    assert!(example
        .replace("\r\n", "\n")
        .contains("\npolygon_openings = no\n"));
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

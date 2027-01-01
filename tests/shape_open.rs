// =============================================================================
// EH3D-STENCILCAM - tests/shape_open.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The shapes of a paste layer that are not flashed pads: a macro pad that is a rectangle, a rectangle drawn as a region, and a track along an axis become openings; the rest are notes
//! with their reason, and a region that nearly fills its rectangle is opened as that rectangle only when it is asked for.

use eh3d_stencilcam::openings::{
    from_gerber_rules, from_gerber_with, Form, Opening, ShapeRules, MAX_REGION_FIT_PERCENT,
};
use std::fs;
use std::process::Command;

const HEAD: &str = "%FSLAX24Y24*%\n%MOMM*%\n";

fn parse(text: &str) -> eh3d_parser_gerber::GerberFile {
    eh3d_parser_gerber::parse(text)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// A macro that holds one outline of the given corners (the last one repeats the first).
fn outline_macro(points: &[(f64, f64)]) -> String {
    let list: Vec<String> = points.iter().map(|(x, y)| format!("{x},{y}")).collect();
    format!(
        "{HEAD}%AMSHAPE*\n4,1,{},{},0*%\n%ADD10SHAPE*%\nD10*\nX20000Y30000D03*\nM02*\n",
        points.len() - 1,
        list.join(",")
    )
}

const CLOSED_BOX: [(f64, f64); 5] = [
    (-0.5, -0.5),
    (0.5, -0.5),
    (0.5, 0.5),
    (-0.5, 0.5),
    (-0.5, -0.5),
];

/// A 2 x 1 pad with its four corners cut by 0.1 mm: it fills 99 % of its enclosing rectangle.
const CUT_CORNERS: [(f64, f64); 9] = [
    (-0.9, -0.5),
    (0.9, -0.5),
    (1.0, -0.4),
    (1.0, 0.4),
    (0.9, 0.5),
    (-0.9, 0.5),
    (-1.0, 0.4),
    (-1.0, -0.4),
    (-0.9, -0.5),
];

#[test]
fn a_macro_pad_becomes_an_opening() {
    let (o, notes) = from_gerber_with(&parse(&outline_macro(&CLOSED_BOX)), 0.005);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(o.len(), 1, "{o:?}");
    assert_eq!(o[0].form, Form::Rectangle);
    assert!(close(o[0].x, 2.0) && close(o[0].y, 3.0), "{:?}", o[0]);
    assert!(close(o[0].w, 1.0) && close(o[0].h, 1.0), "{:?}", o[0]);
}

#[test]
fn a_rectangle_drawn_as_a_region_becomes_an_opening() {
    let text = format!("{HEAD}G36*\nX0Y0D02*\nX30000Y0D01*\nX30000Y10000D01*\nX0Y10000D01*\nX0Y0D01*\nG37*\nM02*\n");
    let (o, notes) = from_gerber_with(&parse(&text), 0.005);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(o.len(), 1, "{o:?}");
    assert!(close(o[0].x, 1.5) && close(o[0].y, 0.5));
    assert!(close(o[0].w, 3.0) && close(o[0].h, 1.0));
}

#[test]
fn a_pad_with_cut_corners_needs_the_fit_and_is_then_reported_apart() {
    let file = parse(&outline_macro(&CUT_CORNERS));
    let none = from_gerber_rules(&file, 0.005, &ShapeRules::default());
    assert!(none.openings.is_empty(), "{none:?}");
    assert_eq!(none.notes.len(), 1, "{:?}", none.notes);
    assert!(
        none.notes[0].contains("is not a rectangle") && none.notes[0].contains("99.0 %"),
        "{:?}",
        none.notes
    );
    let tight = from_gerber_rules(
        &file,
        0.005,
        &ShapeRules {
            region_fit_percent: 0.5,
            ..ShapeRules::default()
        },
    );
    assert!(
        tight.openings.is_empty() && tight.notes.len() == 1,
        "{tight:?}"
    );
    let fit = from_gerber_rules(
        &file,
        0.005,
        &ShapeRules {
            region_fit_percent: 5.0,
            ..ShapeRules::default()
        },
    );
    assert!(fit.notes.is_empty(), "{:?}", fit.notes);
    assert_eq!(fit.openings.len(), 1);
    assert!(close(fit.openings[0].w, 2.0) && close(fit.openings[0].h, 1.0));
    assert_eq!(fit.approximated.len(), 1);
    assert!(
        fit.approximated[0].contains("region_fit_percent 5"),
        "{:?}",
        fit.approximated
    );
    // a pad that is exactly a rectangle is not an approximation
    let exact = from_gerber_rules(
        &parse(&outline_macro(&CLOSED_BOX)),
        0.005,
        &ShapeRules {
            region_fit_percent: 5.0,
            ..ShapeRules::default()
        },
    );
    assert!(exact.approximated.is_empty() && exact.openings.len() == 1);
}

#[test]
fn tracks_along_an_axis_become_obround_openings_and_a_point_a_round_one() {
    let text = format!("{HEAD}%ADD11C,0.2*%\nD11*\nX0Y0D02*\nX30000Y0D01*\nX50000Y10000D02*\nX50000Y40000D01*\nX70000Y70000D02*\nX70000Y70000D01*\nM02*\n");
    let (o, notes) = from_gerber_with(&parse(&text), 0.005);
    assert!(notes.is_empty(), "{notes:?}");
    let obrounds: Vec<&Opening> = o.iter().filter(|p| p.form == Form::Obround).collect();
    assert_eq!(obrounds.len(), 2, "{o:?}");
    let flat = obrounds
        .iter()
        .find(|p| p.w > p.h)
        .expect("the track along x");
    assert!(
        close(flat.x, 1.5) && close(flat.y, 0.0) && close(flat.w, 3.2) && close(flat.h, 0.2),
        "{flat:?}"
    );
    let tall = obrounds
        .iter()
        .find(|p| p.h > p.w)
        .expect("the track along y");
    assert!(
        close(tall.x, 5.0) && close(tall.y, 2.5) && close(tall.w, 0.2) && close(tall.h, 3.2),
        "{tall:?}"
    );
}

#[test]
fn a_track_at_an_angle_is_a_note_with_its_reason() {
    let text = format!("{HEAD}%ADD11C,0.2*%\nD11*\nX0Y0D02*\nX30000Y10000D01*\nM02*\n");
    let (o, notes) = from_gerber_with(&parse(&text), 0.005);
    assert!(o.is_empty(), "{o:?}");
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("track at an angle")
            && notes[0].contains("(0.000, 0.000) to (3.000, 1.000)"),
        "{notes:?}"
    );
}

#[test]
fn the_reasons_are_written_up_to_five_and_the_rest_are_counted() {
    let mut text = format!("{HEAD}%ADD11C,0.2*%\nD11*\n");
    for k in 0..8 {
        text.push_str(&format!(
            "X{}Y0D02*\nX{}Y10000D01*\n",
            k * 20000,
            k * 20000 + 10000
        ));
    }
    text.push_str("M02*\n");
    let (o, notes) = from_gerber_with(&parse(&text), 0.005);
    assert!(o.is_empty());
    assert_eq!(notes.len(), 6, "{notes:?}");
    assert!(
        notes[5].starts_with("3 more tracks or regions"),
        "{notes:?}"
    );
}

#[test]
fn a_region_that_is_not_a_rectangle_says_how_much_it_fills() {
    let text = format!("{HEAD}G36*\nX0Y0D02*\nX20000Y0D01*\nX0Y20000D01*\nX0Y0D01*\nG37*\nM02*\n");
    let (o, notes) = from_gerber_with(&parse(&text), 0.005);
    assert!(o.is_empty());
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("region of 3 corners") && notes[0].contains("50.0 %"),
        "{notes:?}"
    );
}

#[test]
fn the_fit_percent_is_checked_against_its_range() {
    assert!(ShapeRules::default().validate().is_ok());
    assert!(ShapeRules {
        region_fit_percent: MAX_REGION_FIT_PERCENT,
        ..ShapeRules::default()
    }
    .validate()
    .is_ok());
    for bad in [-0.1, MAX_REGION_FIT_PERCENT + 0.1, f64::NAN, f64::INFINITY] {
        assert!(
            ShapeRules {
                region_fit_percent: bad,
                ..ShapeRules::default()
            }
            .validate()
            .is_err(),
            "{bad}"
        );
    }
}

/// A small generator with a fixed seed: the same numbers on every run.
struct Seed(u64);

impl Seed {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn damaged_shape_layers_are_read_without_a_panic_and_give_sound_openings() {
    let mut seed = Seed(0x5EED_0030);
    let alphabet: Vec<&str> = vec![
        "G36*\n",
        "G37*\n",
        "D01*\n",
        "D02*\n",
        "D03*\n",
        "%ADD11C,0.2*%\n",
        "%ADD12R,1X0.5*%\n",
        "D11*\n",
        "D12*\n",
        "%AMX*4,1,3,0,0,1,0,1,1,0,0,0*%\n",
        "%ADD13X*%\n",
        "D13*\n",
        "X99999999Y0D01*\n",
        "X-1Y-1D02*\n",
        "G01*\n",
        "G02*\n",
        "X10000Y10000I5000J0D01*\n",
        "%AMB*4,1,2,1e308,0,-1e308,0,1e308,0,0*%\n",
        "garbage\n",
        "M02*\n",
    ];
    for round in 0..300 {
        let mut text = String::from(HEAD);
        for _ in 0..seed.below(40) {
            if seed.below(3) == 0 {
                text.push_str(&format!(
                    "X{}Y{}D0{}*\n",
                    seed.below(200_000),
                    seed.below(200_000),
                    1 + seed.below(3)
                ));
            } else {
                text.push_str(alphabet[seed.below(alphabet.len() as u64) as usize]);
            }
        }
        let rules = ShapeRules {
            region_fit_percent: seed.below(21) as f64,
            ..ShapeRules::default()
        };
        let shaped = from_gerber_rules(&parse(&text), 0.005, &rules);
        assert!(
            shaped.notes.len() <= 40,
            "round {round}: {} notes",
            shaped.notes.len()
        );
        for o in &shaped.openings {
            assert!(
                o.x.is_finite() && o.y.is_finite() && o.w.is_finite() && o.h.is_finite(),
                "round {round}: {o:?}"
            );
            assert!(o.w > 0.0 && o.h > 0.0, "round {round}: {o:?}");
        }
    }
}

#[test]
fn a_layer_with_a_pad_with_cut_corners_is_refused_with_code_one_unless_the_fit_allows_it() {
    let dir = std::env::temp_dir().join(format!("eh3d_stencil_shape_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let layer = dir.join("paste.gtp");
    let out = dir.join("out.nc");
    fs::write(&layer, outline_macro(&CUT_CORNERS)).unwrap();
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
    // the polygons are on by default and would follow the outline: with them off the pad is a note
    let (code, why) = run(&["--no-polygons"]);
    assert_eq!(code, Some(1), "{why}");
    assert!(why.contains("is not a rectangle") && !out.exists(), "{why}");
    let (code, why) = run(&["--region-fit", "5"]);
    assert_eq!(code, Some(0), "{why}");
    assert!(why.contains("enclosing rectangle") && out.exists(), "{why}");
    let (code, why) = run(&["--region-fit", "21"]);
    assert_eq!(code, Some(2), "{why}");
    let _ = fs::remove_dir_all(&dir);
}

// ---- the layer as its file composes it ----

/// The openings and the notes of a layer of these lines, composed as `rules` say.
fn composed(body: &str, rules: &ShapeRules) -> (Vec<Opening>, Vec<String>) {
    let shaped = from_gerber_rules(&parse(&format!("{HEAD}{body}M02*\n")), 0.005, rules);
    (shaped.openings, shaped.notes)
}

/// The centres and sizes of rectangular openings, in the order of x and then y.
fn rectangles(openings: &[Opening]) -> Vec<(f64, f64, f64, f64)> {
    let mut v: Vec<(f64, f64, f64, f64)> = openings
        .iter()
        .map(|o| {
            assert_eq!(o.form, Form::Rectangle, "{o:?}");
            (o.x, o.y, o.w, o.h)
        })
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    v
}

fn same_rectangles(found: &[(f64, f64, f64, f64)], expected: &[(f64, f64, f64, f64)]) {
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (f, e) in found.iter().zip(expected) {
        assert!(
            close(f.0, e.0) && close(f.1, e.1) && close(f.2, e.2) && close(f.3, e.3),
            "{found:?} instead of {expected:?}"
        );
    }
}

const REPEATED: &str = "%ADD10R,1.0X0.5*%\nD10*\n%SRX3Y2I4.0J3.0*%\nX20000Y20000D03*\n%SR*%\n";
const SPLIT: &str = "%ADD10R,4.0X1.0*%\n%ADD11R,1.0X2.0*%\nD10*\nX50000Y50000D03*\n%LPC*%\nD11*\nX50000Y50000D03*\n";
const PIERCED: &str =
    "%ADD10R,2.0X2.0*%\n%ADD11C,0.2*%\nD10*\nX50000Y50000D03*\n%LPC*%\nD11*\nX50000Y50000D03*\n";

#[test]
fn every_copy_of_a_step_and_repeat_is_an_opening() {
    let (o, notes) = composed(REPEATED, &ShapeRules::default());
    assert!(notes.is_empty(), "{notes:?}");
    let mut expected = Vec::new();
    for x in [2.0, 6.0, 10.0] {
        for y in [2.0, 5.0] {
            expected.push((x, y, 1.0, 0.5));
        }
    }
    same_rectangles(&rectangles(&o), &expected);
}

#[test]
fn a_clear_shape_takes_paste_away_before_the_openings_are_made() {
    let (o, notes) = composed(SPLIT, &ShapeRules::default());
    assert!(notes.is_empty(), "{notes:?}");
    same_rectangles(
        &rectangles(&o),
        &[(3.75, 5.0, 1.5, 1.0), (6.25, 5.0, 1.5, 1.0)],
    );
    // a pad that is cleared away altogether leaves no opening
    let gone = "%ADD10R,1.0X1.0*%\n%ADD11R,2.0X2.0*%\nD10*\nX20000Y20000D03*\nX80000Y20000D03*\n%LPC*%\nD11*\nX20000Y20000D03*\n";
    let (o, notes) = composed(gone, &ShapeRules::default());
    assert!(notes.is_empty(), "{notes:?}");
    same_rectangles(&rectangles(&o), &[(8.0, 2.0, 1.0, 1.0)]);
}

#[test]
fn a_block_aperture_makes_its_openings_at_each_flash() {
    let block = "%ADD10R,1.0X0.5*%\n%ABD20*%\nD10*\nX0Y0D03*\nX20000Y0D03*\n%AB*%\nD20*\nX50000Y50000D03*\n";
    let (o, notes) = composed(block, &ShapeRules::default());
    assert!(notes.is_empty(), "{notes:?}");
    same_rectangles(
        &rectangles(&o),
        &[(5.0, 5.0, 1.0, 0.5), (7.0, 5.0, 1.0, 0.5)],
    );
}

#[test]
fn a_pad_with_a_hole_is_never_the_rectangle_round_it() {
    // the hole is under one percent of the pad: the fit would take the rectangle if the hole were not looked at
    let fit = ShapeRules {
        region_fit_percent: 5.0,
        ..ShapeRules::default()
    };
    let with_hole = "%ADD10R,2.0X2.0X0.2*%\nD10*\nX50000Y50000D03*\n";
    for body in [with_hole, PIERCED] {
        let (o, notes) = composed(body, &fit);
        assert!(o.is_empty(), "{o:?}");
        assert!(
            notes.len() == 1 && notes[0].contains("has a hole"),
            "{notes:?}"
        );
    }
}

#[test]
fn what_cannot_be_composed_is_still_said() {
    let mut off = ShapeRules::default();
    off.compose.enabled = false;
    let (_, notes) = composed(SPLIT, &off);
    assert!(
        notes.iter().any(|n| n.contains("clear polarity")),
        "{notes:?}"
    );
    let mut no_cut = ShapeRules::default();
    no_cut.compose.max_cuts = 0;
    let (_, notes) = composed(SPLIT, &no_cut);
    assert!(
        notes.iter().any(|n| n.contains("clear polarity")),
        "{notes:?}"
    );
    let mut no_repeat = ShapeRules::default();
    no_repeat.compose.max_repeated = 0;
    let (o, notes) = composed(REPEATED, &no_repeat);
    assert_eq!(o.len(), 1, "{o:?}");
    assert!(
        notes.iter().any(|n| n.contains("step and repeat")),
        "{notes:?}"
    );
}

#[test]
fn an_outline_with_more_corners_than_can_be_cut_is_said_and_not_taken_as_cut() {
    let mut body = String::from("%ADD11C,2.0*%\nG01*\nG36*\n");
    let corners = 20_100;
    for k in 0..=corners {
        let a = std::f64::consts::TAU * f64::from(k % corners) / f64::from(corners);
        let code = if k == 0 { 2 } else { 1 };
        body.push_str(&format!(
            "X{}Y{}D0{code}*\n",
            (100_000.0 * a.cos()).round(),
            (100_000.0 * a.sin()).round()
        ));
    }
    body.push_str("G37*\n%LPC*%\nD11*\nX100000Y0D03*\n");
    let (_, notes) = composed(&body, &ShapeRules::default());
    assert!(
        notes.iter().any(|n| n.contains("clear polarity")),
        "{notes:?}"
    );
}

#[test]
fn the_command_cuts_a_composed_layer_and_the_settings_file_says_how() {
    let dir = std::env::temp_dir().join(format!("eh3d_stencil_composed_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let layer = dir.join("paste.gtp");
    fs::write(&layer, format!("{HEAD}{SPLIT}M02*\n")).unwrap();
    let cfg = dir.join("stencil.cfg");
    fs::write(&cfg, "compose_max_cuts = 0\n").unwrap();
    let run = |extra: &[&str]| {
        let out = dir.join("out.nc");
        let _ = fs::remove_file(&out);
        let done = Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
            .args([
                "convert",
                layer.to_str().unwrap(),
                out.to_str().unwrap(),
                "--thickness",
                "0.1",
            ])
            .args(extra)
            .output()
            .expect("the program runs");
        (
            done.status.success(),
            out.exists(),
            String::from_utf8_lossy(&done.stderr).into_owned(),
        )
    };
    let (ok, written, err) = run(&[]);
    assert!(ok && written, "{err}");
    let (ok, written, err) = run(&["--config", cfg.to_str().unwrap()]);
    assert!(
        !ok && !written && err.contains("could not be cut out"),
        "{err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_keys_of_the_composition_are_read_with_their_ranges() {
    use eh3d_stencilcam::config::{parse as settings_of, Settings};
    let s = settings_of(
        "compose_layers = no\nstep_repeat_max_commands = 0\ncompose_max_items = 5\ncompose_max_cuts = 7\n",
    )
    .unwrap();
    let c = s.shape_rules().compose;
    assert_eq!(
        (c.enabled, c.max_repeated, c.max_items, c.max_cuts),
        (false, 0, 5, 7)
    );
    assert_eq!(Settings::default().compose(), ShapeRules::default().compose);
    for bad in [
        "compose_layers = maybe\n",
        "step_repeat_max_commands = -1\n",
        "compose_max_items = 0\n",
        "compose_max_cuts = 10000001\n",
        "compose_max_cuts = 1\ncompose_max_cuts = 2\n",
    ] {
        assert!(settings_of(bad).is_err(), "{bad}");
    }
}

#[test]
fn an_offset_of_the_image_that_is_not_applied_is_said() {
    let file = parse(&format!(
        "{HEAD}%OFA5B0*%\n%ADD10R,1.0X0.5*%\nD10*\nX20000Y30000D03*\nM02*\n"
    ));
    let composed = from_gerber_rules(&file, 0.005, &ShapeRules::default());
    assert!(composed.notes.is_empty(), "{:?}", composed.notes);
    assert!(
        close(composed.openings[0].x, 7.0),
        "{:?}",
        composed.openings
    );
    let mut plain = ShapeRules::default();
    plain.compose.enabled = false;
    let shaped = from_gerber_rules(&file, 0.005, &plain);
    assert!(
        shaped
            .notes
            .iter()
            .any(|n| n.contains("(OF, SF, MI, IR, AS)")),
        "{:?}",
        shaped.notes
    );
}

// =============================================================================
// EH3D-STENCILCAM - tests/unite.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A pad drawn by several shapes in one flash of a macro is one opening: the shapes are joined before the pad is reduced and the kerf is taken. The macros of these tests are written
//! here; the rounded rectangle has the usual build of a polygon, four circles and four lines.

use eh3d_stencilcam::config::{default_file, parse as settings_of, Settings};
use eh3d_stencilcam::dxf_out::to_dxf;
use eh3d_stencilcam::openings::{
    adjusted, from_gerber_rules, ratios, shrunk, summary, Form, Opening, ShapeRules, Shaped,
};
use eh3d_stencilcam::output::{outline, paths};
use eh3d_stencilcam::profile::Profile;
use std::f64::consts::PI;
use std::fs;
use std::process::Command;

const HEAD: &str = "%FSLAX24Y24*%\n%MOMM*%\n";

/// `$1` is the radius of the corners and `$2,$3` to `$8,$9` are the centres of the four corner circles.
const ROUND_RECT: &str = "%AMRRECT*\n4,1,4,$2,$3,$4,$5,$6,$7,$8,$9,$2,$3,0*\n1,1,$1+$1,$2,$3*\n1,1,$1+$1,$4,$5*\n1,1,$1+$1,$6,$7*\n1,1,$1+$1,$8,$9*\n20,1,$1+$1,$2,$3,$4,$5,0*\n20,1,$1+$1,$4,$5,$6,$7,0*\n20,1,$1+$1,$6,$7,$8,$9,0*\n20,1,$1+$1,$8,$9,$2,$3,0*%\n";

/// The aperture D10: a rounded rectangle with corner circles of radius `r` centred at `(+-x, +-y)`, so `2(x + r)` wide and `2(y + r)` high.
fn aperture(r: f64, x: f64, y: f64) -> String {
    format!(
        "{ROUND_RECT}%ADD10RRECT,{r}X{a}X{b}X{a}X{y}X{x}X{y}X{x}X{b}*%\n",
        a = -x,
        b = -y
    )
}

/// A pad of 2 x 1 mm with corners of radius 0.25 mm.
fn pad() -> String {
    aperture(0.25, 0.75, 0.25)
}

const FLASH: &str = "D10*\nX20000Y30000D03*\n";

fn shaped(body: &str, rules: &ShapeRules) -> Shaped {
    let text = format!("{HEAD}{body}M02*\n");
    from_gerber_rules(&eh3d_parser_gerber::parse(&text), 0.005, rules)
}

fn joined(body: &str) -> Shaped {
    shaped(body, &ShapeRules::default())
}

fn apart() -> ShapeRules {
    ShapeRules {
        unite_flash_shapes: false,
        ..ShapeRules::default()
    }
}

/// A macro of these lines, flashed once at (2, 3).
fn of_macro(lines: &str) -> String {
    format!("%AMM*\n{lines}%\n%ADD10M*%\n{FLASH}")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5
}

fn box_is(o: &Opening, x: f64, y: f64, w: f64, h: f64) -> bool {
    close(o.x, x) && close(o.y, y) && close(o.w, w) && close(o.h, h)
}

/// The only opening of a layer that has nothing left to say.
fn only(s: &Shaped) -> Opening {
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    assert_eq!(s.openings.len(), 1, "{:?}", s.openings);
    s.openings[0]
}

fn profile() -> Profile {
    Profile {
        thickness_mm: 0.12,
        shrink_percent: 10.0,
        reduction_mm: 0.02,
        corner_radius_mm: 0.05,
        kerf_mm: 0.10,
    }
}

#[test]
fn without_the_join_a_rounded_pad_is_nine_openings_each_reduced_alone() {
    let s = shaped(&format!("{}{FLASH}", pad()), &apart());
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    assert_eq!(s.openings.len(), 9, "{:?}", s.openings);
    let count = |f: Form| s.openings.iter().filter(|o| o.form == f).count();
    assert_eq!((count(Form::Rectangle), count(Form::Round)), (5, 4));
    // the pieces overlap, and the polygon in the middle is reduced as if it were a pad of its own
    let middle = s
        .openings
        .iter()
        .find(|o| box_is(o, 2.0, 3.0, 1.5, 0.5))
        .expect("the polygon");
    let cut = adjusted(middle, &profile()).unwrap();
    assert!(close(cut.w, 1.21) && close(cut.h, 0.31), "{cut:?}");
}

#[test]
fn the_shapes_of_one_flash_are_one_rounded_opening() {
    let o = only(&joined(&format!("{}{FLASH}", pad())));
    assert!(box_is(&o, 2.0, 3.0, 2.0, 1.0), "{o:?}");
    assert_eq!(o.form, Form::rounded(0.25));
}

#[test]
fn the_cut_of_a_joined_pad_has_the_area_and_the_outline_of_the_theory() {
    let o = only(&joined(&format!("{}{FLASH}", pad())));
    let p = profile();
    // 90 % of each side, then 0.02 on each side; the corners follow
    let s = shrunk(&o, &p).unwrap();
    assert!(close(s.w, 1.76) && close(s.h, 0.86), "{s:?}");
    assert!(close(s.form.pad_radius_mm(), 0.205), "{s:?}");
    // then half a kerf inwards
    let a = adjusted(&o, &p).unwrap();
    let (w, h, r) = (1.66, 0.76, 0.155);
    assert!(close(a.w, w) && close(a.h, h), "{a:?}");
    assert!(close(a.form.pad_radius_mm(), r), "{a:?}");
    let path = outline(&a, p.corner_radius_mm);
    assert_eq!(paths(&[o], &p).unwrap(), vec![path.clone()]);
    for q in &path {
        let qx = (q.0 - 2.0).abs() - (w / 2.0 - r);
        let qy = (q.1 - 3.0).abs() - (h / 2.0 - r);
        let off = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
        assert!(off.abs() < 1e-5, "{q:?} is {off} from the outline");
    }
    let area = path
        .windows(2)
        .map(|s| s[0].0 * s[1].1 - s[1].0 * s[0].1)
        .sum::<f64>()
        / 2.0;
    let exact = w * h - (4.0 - PI) * r * r;
    assert!((area - exact).abs() < 0.001, "{area} against {exact}");
    // the ratios and the paste are those of the rounded outline
    let seen = ratios(&s, p.thickness_mm).unwrap();
    let opening = 1.76 * 0.86 - (4.0 - PI) * 0.205 * 0.205;
    let edge = 2.0 * (1.76 + 0.86) - (8.0 - 2.0 * PI) * 0.205;
    assert!(close(seen.area, opening / (edge * 0.12)), "{seen:?}");
    let sum = summary(&[s], p.thickness_mm);
    assert_eq!((sum.rectangle, sum.round, sum.obround), (1, 0, 0));
    assert!(close(sum.paste_ul, opening * 0.12), "{sum:?}");
}

#[test]
fn a_radius_of_half_a_side_gives_an_obround_and_of_both_sides_a_circle() {
    let o = only(&joined(&format!("{}{FLASH}", aperture(0.5, 0.5, 0.0))));
    assert_eq!(o.form, Form::Obround, "{o:?}");
    assert!(box_is(&o, 2.0, 3.0, 2.0, 1.0), "{o:?}");
    let o = only(&joined(&format!("{}{FLASH}", aperture(0.5, 0.0, 0.0))));
    assert_eq!(o.form, Form::Round, "{o:?}");
    assert!(box_is(&o, 2.0, 3.0, 1.0, 1.0), "{o:?}");
}

#[test]
fn two_flashes_are_never_joined_even_when_they_overlap() {
    let s = joined(&format!("{}{FLASH}X25000Y30000D03*\n", pad()));
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    assert_eq!(s.openings.len(), 2, "{:?}", s.openings);
    assert!(box_is(&s.openings[0], 2.0, 3.0, 2.0, 1.0));
    assert!(box_is(&s.openings[1], 2.5, 3.0, 2.0, 1.0));
}

#[test]
fn shapes_of_one_flash_that_do_not_touch_stay_apart() {
    let s = joined(&of_macro("21,1,1,1,-1,0,0*\n21,1,1,1,1,0,0*\n"));
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    assert_eq!(s.openings.len(), 2, "{:?}", s.openings);
    assert!(s.openings.iter().any(|o| box_is(o, 1.0, 3.0, 1.0, 1.0)));
    assert!(s.openings.iter().any(|o| box_is(o, 3.0, 3.0, 1.0, 1.0)));
}

#[test]
fn a_shape_that_clears_takes_away_only_what_came_before_it() {
    // two overlapping bars are one rectangle
    let o = only(&joined(&of_macro(
        "21,1,1,1,-0.25,0,0*\n21,1,1,1,0.25,0,0*\n",
    )));
    assert!(
        box_is(&o, 2.0, 3.0, 1.5, 1.0) && o.form == Form::Rectangle,
        "{o:?}"
    );
    // the right half is cleared away
    let o = only(&joined(&of_macro("21,1,2,1,0,0,0*\n21,0,1,2,0.5,0,0*\n")));
    assert!(box_is(&o, 1.5, 3.0, 1.0, 1.0), "{o:?}");
    // a shape that clears before anything is drawn takes nothing
    let o = only(&joined(&of_macro("21,0,1,2,0.5,0,0*\n21,1,2,1,0,0,0*\n")));
    assert!(box_is(&o, 2.0, 3.0, 2.0, 1.0), "{o:?}");
}

#[test]
fn a_join_that_cannot_be_an_opening_is_a_note_and_nothing_is_opened() {
    let cases = [
        // a hole made by a shape that clears
        ("21,1,2,2,0,0,0*\n1,0,0.5,0,0,0*\n", "leave a hole"),
        // a hole left between four bars
        (
            "21,1,3,1,0,1,0*\n21,1,3,1,0,-1,0*\n21,1,1,3,1,0,0*\n21,1,1,3,-1,0,0*\n",
            "leave a hole",
        ),
        // an outline that crosses itself
        (
            "4,1,4,0,0,1,1,1,0,0,1,0,0,0*\n1,1,0.2,0,0,0*\n",
            "cannot be joined safely",
        ),
        // a moire among the shapes
        (
            "6,0,0,1,0.1,0.1,2,0.05,1.2,0*\n1,1,0.2,0,0,0*\n",
            "moire or a thermal",
        ),
        // an L is a joined shape, but not one this program opens
        (
            "21,1,2,0.5,0,0,0*\n21,1,0.5,2,-0.75,0.75,0*\n",
            "is not a rectangle",
        ),
    ];
    for (lines, why) in cases {
        let s = joined(&of_macro(lines));
        assert!(s.openings.is_empty(), "{lines}: {:?}", s.openings);
        assert!(
            s.notes.iter().any(|n| n.contains(why)),
            "{lines}: {:?}",
            s.notes
        );
    }
}

#[test]
fn a_turned_or_repeated_pad_is_still_one_opening_each_time() {
    let o = only(&joined(&format!("{}%LR90.0*%\n{FLASH}", pad())));
    assert!(box_is(&o, 2.0, 3.0, 1.0, 2.0), "{o:?}");
    assert_eq!(o.form, Form::rounded(0.25));
    let s = joined(&format!(
        "{}D10*\n%SRX3Y1I4.0J0.0*%\nX20000Y30000D03*\n%SR*%\n",
        pad()
    ));
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    assert_eq!(s.openings.len(), 3, "{:?}", s.openings);
    for (o, x) in s.openings.iter().zip([2.0, 6.0, 10.0]) {
        assert!(
            box_is(o, x, 3.0, 2.0, 1.0) && o.form == Form::rounded(0.25),
            "{o:?}"
        );
    }
}

#[test]
fn a_pad_at_another_angle_or_cut_by_a_clear_shape_is_not_taken_for_the_rounded_one() {
    let turned = format!("{}%LR45.0*%\n{FLASH}", pad());
    let cut = format!(
        "{}%ADD11R,1.0X2.0*%\n{FLASH}%LPC*%\nD11*\nX30000Y30000D03*\n",
        pad()
    );
    for body in [turned, cut] {
        let s = joined(&body);
        assert!(s.openings.is_empty(), "{:?}", s.openings);
        assert!(
            s.notes.len() == 1 && s.notes[0].contains("is not a rectangle"),
            "{:?}",
            s.notes
        );
    }
}

#[test]
fn a_pad_of_a_file_in_inches_is_joined_in_millimetres() {
    let text = format!(
        "%FSLAX24Y24*%\n%MOIN*%\n{}D10*\nX10000Y10000D03*\nM02*\n",
        aperture(0.01, 0.03, 0.01)
    );
    let s = from_gerber_rules(
        &eh3d_parser_gerber::parse(&text),
        0.005,
        &ShapeRules::default(),
    );
    let o = only(&s);
    assert!(box_is(&o, 25.4, 25.4, 0.08 * 25.4, 0.04 * 25.4), "{o:?}");
    assert_eq!(o.form, Form::rounded(0.254));
}

#[test]
fn a_drawing_cannot_hold_a_round_cornered_opening() {
    let o = only(&joined(&format!("{}{FLASH}", pad())));
    let why = to_dxf(&[o], false).unwrap_err();
    assert!(
        why.contains("1 obround or round-cornered opening(s)"),
        "{why}"
    );
    let plain = Opening {
        form: Form::Rectangle,
        ..o
    };
    let (_, left_out) = to_dxf(&[o, plain], true).unwrap();
    assert_eq!(left_out, 1);
}

#[test]
fn the_setting_is_on_by_default_and_read_from_the_file() {
    assert!(Settings::default().unite_flash_shapes);
    assert!(ShapeRules::default().unite_flash_shapes);
    assert!(default_file().contains("\nunite_flash_shapes = yes\n"));
    let off = settings_of("unite_flash_shapes = no\n").unwrap();
    assert!(!off.shape_rules().unite_flash_shapes);
    for bad in [
        "unite_flash_shapes = maybe\n",
        "unite_flash_shapes = yes\nunite_flash_shapes = no\n",
    ] {
        assert!(settings_of(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_command_cuts_one_contour_for_a_joined_pad_and_nine_when_the_join_is_off() {
    let dir = std::env::temp_dir().join(format!("eh3d_stencil_unite_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let layer = dir.join("paste.gtp");
    fs::write(&layer, format!("{HEAD}{}{FLASH}M02*\n", pad())).unwrap();
    let cfg = dir.join("stencil.cfg");
    fs::write(&cfg, "unite_flash_shapes = no\n").unwrap();
    let contours = |extra: &[&str]| {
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
        let err = String::from_utf8_lossy(&done.stderr).into_owned();
        assert!(done.status.success(), "{err}");
        fs::read_to_string(&out).unwrap().matches("M3 ").count()
    };
    assert_eq!(contours(&[]), 1);
    assert_eq!(contours(&["--config", cfg.to_str().unwrap()]), 9);
    let _ = fs::remove_dir_all(&dir);
}

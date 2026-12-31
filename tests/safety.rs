// =============================================================================
// EH3D-STENCILCAM - tests/safety.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What must never give a wrong sheet or destroy a file: the leads stay inside the opening, a drawing that may be cut short or has no unit is not trusted, an opening inside
//! another one, a layer of the wrong side or that is not paste, a file that is not an output of the program, and values that stay from the layer or the sheet of before.

use eh3d_stencilcam::crib::SheetSpec;
use eh3d_stencilcam::lang::Lang;
use eh3d_stencilcam::openings::{Form, Opening};
use eh3d_stencilcam::output::{lead_points, outline};
use eh3d_stencilcam::window::Window;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TWO_PADS: &str =
    "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,1.0X0.5*%\nD10*\nX20000Y20000D03*\nX80000Y20000D03*\nM02*\n";
/// A small round pad in the middle of a large rectangular one.
const NESTED: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10R,4.0X4.0*%\n%ADD11C,1.0*%\nD10*\nX50000Y50000D03*\nD11*\nX50000Y50000D03*\nM02*\n";

fn scratch() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn file(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path
}

fn with_function(function: &str) -> String {
    TWO_PADS.replace(
        "%MOMM*%\n",
        &format!("%MOMM*%\n%TF.FileFunction,{function}*%\n"),
    )
}

fn run(command: &str, layer: &Path, rest: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_eh3d-stencilcam"))
        .arg(command)
        .arg(layer)
        .args(rest)
        .args(["--thickness", "0.1"])
        .output()
        .expect("the program runs")
}

fn convert(layer: &Path, out: &Path, rest: &[&str]) -> Output {
    let mut all = vec![out.to_str().unwrap()];
    all.extend_from_slice(rest);
    run("convert", layer, &all)
}

fn told(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn the_leads_start_and_end_inside_the_opening() {
    for (form, w, h) in [
        (Form::Rectangle, 2.0, 1.0),
        (Form::Round, 2.0, 2.0),
        (Form::Obround, 3.0, 1.0),
    ] {
        let path = outline(
            &Opening {
                x: 0.0,
                y: 0.0,
                w,
                h,
                form,
            },
            0.0,
        );
        for length in [0.1, 0.3, 5.0] {
            let (entry, exit) = lead_points(&path, length, length);
            for point in [entry, exit] {
                let p = point.expect("a closed path has its leads");
                assert!(
                    p.0.abs() < w / 2.0 - 1e-6 && p.1.abs() < h / 2.0 - 1e-6,
                    "{form:?} {length}: {p:?} is not inside"
                );
            }
        }
    }
}

#[test]
fn a_drawing_that_may_be_cut_short_or_has_no_unit_is_not_trusted() {
    let dir = scratch();
    let whole =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/paste.dxf"))
            .unwrap()
            .replace("\r\n", "\n");
    let cut = whole.trim_end().strip_suffix("0\nEOF").unwrap().to_string();
    let unitless = whole.replacen("9\n$INSUNITS\n70\n4\n", "", 1);
    assert_ne!(unitless, whole);
    for (name, text) in [("cut.dxf", cut), ("unitless.dxf", unitless)] {
        let drawing = file(dir.path(), name, &text);
        let checked = run("check", &drawing, &[]);
        assert!(!checked.status.success(), "{name}: check passed");
        let out = dir.path().join(format!("{name}.nc"));
        let made = convert(&drawing, &out, &[]);
        assert!(!made.status.success(), "{name}: {}", told(&made));
        assert!(!out.exists(), "{name}");
        assert!(convert(&drawing, &out, &["--force"]).status.success());
    }
}

#[test]
fn an_opening_inside_another_one_is_not_a_good_stencil() {
    let dir = scratch();
    let layer = file(dir.path(), "nested.gtp", NESTED);
    let out = dir.path().join("out.nc");
    assert!(!run("check", &layer, &[]).status.success());
    let made = convert(&layer, &out, &[]);
    assert!(!made.status.success(), "{}", told(&made));
    assert!(!out.exists());
    assert!(convert(&layer, &out, &["--force"]).status.success());
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(!w.export(&dir.path().join("window.nc")), "{:?}", w.status);
}

#[test]
fn a_layer_of_the_wrong_side_is_said() {
    let dir = scratch();
    for (name, function, options, warned) in [
        ("bottom", "Paste,Bot", vec![], true),
        ("bottom-mirrored", "Paste,Bot", vec!["--mirror"], false),
        ("top", "Paste,Top", vec![], false),
        ("top-mirrored", "Paste,Top", vec!["--mirror"], true),
    ] {
        let layer = file(dir.path(), &format!("{name}.gbr"), &with_function(function));
        let out = dir.path().join(format!("{name}.nc"));
        let made = convert(&layer, &out, &options);
        assert!(made.status.success(), "{name}: {}", told(&made));
        assert_eq!(
            told(&made).contains("--mirror"),
            warned,
            "{name}: {}",
            told(&made)
        );
        let mut w = Window::new(Lang::En);
        w.set_mirror(!options.is_empty());
        assert!(w.open(&layer), "{:?}", w.status);
        assert_eq!(!w.layer_warnings().is_empty(), warned, "{name}");
    }
}

#[test]
fn a_layer_that_is_not_paste_is_not_turned_into_a_stencil_unasked() {
    let dir = scratch();
    let layer = file(dir.path(), "copper.gbr", &with_function("Copper,L1,Top"));
    let out = dir.path().join("out.nc");
    assert!(!run("check", &layer, &[]).status.success());
    let made = convert(&layer, &out, &[]);
    assert!(!made.status.success(), "{}", told(&made));
    assert!(!out.exists());
    assert!(convert(&layer, &out, &["--force"]).status.success());
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(!w.export(&dir.path().join("window.nc")), "{:?}", w.status);
}

#[test]
fn a_file_that_is_not_an_output_of_the_program_is_not_written_over() {
    let dir = scratch();
    let layer = file(dir.path(), "paste.gtp", TWO_PADS);
    let notes = file(dir.path(), "notes.txt", "do not lose me\n");
    let made = convert(&layer, &notes, &[]);
    assert!(!made.status.success(), "{}", told(&made));
    assert_eq!(fs::read_to_string(&notes).unwrap(), "do not lose me\n");
    assert!(convert(&layer, &notes, &["--overwrite"]).status.success());
    // another layer of the board is never written over
    let copper = file(dir.path(), "board.gtl", TWO_PADS);
    for options in [vec![], vec!["--overwrite"]] {
        assert!(!convert(&layer, &copper, &options).status.success());
        assert_eq!(fs::read_to_string(&copper).unwrap(), TWO_PADS);
    }
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(!w.export(&copper), "{:?}", w.status);
    assert_eq!(fs::read_to_string(&copper).unwrap(), TWO_PADS);
    // a program of its own is replaced as before, and a file called like the temporary one stays
    for name in ["own.nc", "own.plt"] {
        let out = dir.path().join(name);
        let mine = file(dir.path(), &format!("{name}.tmp"), "mine\n");
        for _ in 0..2 {
            let made = convert(&layer, &out, &[]);
            assert!(made.status.success(), "{name}: {}", told(&made));
        }
        assert_eq!(fs::read_to_string(&mine).unwrap(), "mine\n", "{name}");
    }
}

#[test]
fn another_layer_does_not_inherit_write_anyway_or_the_mirror() {
    let dir = scratch();
    let first = file(dir.path(), "top.gtp", TWO_PADS);
    let second = file(dir.path(), "other.gtp", TWO_PADS);
    let mut w = Window::new(Lang::En);
    // what was ticked before the first layer stays for it
    w.set_force(true);
    w.set_mirror(true);
    assert!(w.open(&first), "{:?}", w.status);
    assert!(w.force && w.mirror);
    assert!(w.open(&second), "{:?}", w.status);
    assert!(!w.force && !w.mirror);
}

#[test]
fn a_sheet_without_a_kerf_does_not_keep_the_kerf_of_the_sheet_before() {
    let sheet = |kerf_mm: f64| SheetSpec {
        name: format!("kerf {kerf_mm}"),
        material: "Mylar".into(),
        thickness_mm: 0.1,
        reduction_mm: 0.0,
        kerf_mm,
        min_aspect_ratio: 0.0,
        min_area_ratio: 0.0,
    };
    let mut w = Window::new(Lang::En);
    let k = w.field_index("kerf_mm").unwrap();
    let of_material = w.fields[k].text.clone();
    assert!(w.set_sheet(Some(sheet(0.33))));
    assert_eq!(w.fields[k].text, "0.33");
    assert!(w.set_sheet(Some(sheet(0.0))));
    assert_eq!(w.fields[k].text, of_material);
}

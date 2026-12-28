// =============================================================================
// EH3D-STENCILCAM - tests/panel_turn.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The turned boards of a panel, the web between a polygon and another opening, and the values of the layout in the window, on made-up shapes.

use eh3d_stencilcam::config::parse;
use eh3d_stencilcam::lang::Lang;
use eh3d_stencilcam::layout::{Layout, TurnEvery};
use eh3d_stencilcam::openings::{Form, Opening};
use eh3d_stencilcam::polygon::{narrow_webs_with, Ring};
use eh3d_stencilcam::window::{Window, LAYOUT_KEYS};

fn rect(x: f64, y: f64, w: f64, h: f64) -> Opening {
    Opening {
        x,
        y,
        w,
        h,
        form: Form::Rectangle,
    }
}

fn square(x: f64, y: f64, side: f64) -> Ring {
    let a = side / 2.0;
    vec![
        (x - a, y - a),
        (x + a, y - a),
        (x + a, y + a),
        (x - a, y + a),
    ]
}

#[test]
fn a_quarter_turn_swaps_the_sides_and_moves_the_centres_about_the_middle() {
    let layout = Layout {
        turn_deg: 90,
        ..Layout::default()
    };
    // the box of the two openings is 0..10 x 0..4, its middle (5, 2)
    let board = [rect(1.0, 1.0, 2.0, 2.0), rect(9.0, 3.0, 2.0, 2.0)];
    let (out, _) = layout.panel(&board, &[]).unwrap();
    assert!((out[0].x - 6.0).abs() < 1e-9 && (out[0].y + 2.0).abs() < 1e-9);
    let (one, _) = layout.panel(&[rect(3.0, 4.0, 2.0, 1.0)], &[]).unwrap();
    assert_eq!((one[0].w, one[0].h), (1.0, 2.0));
    assert!((one[0].x - 3.0).abs() < 1e-9 && (one[0].y - 4.0).abs() < 1e-9);
}

#[test]
fn every_second_board_is_turned_about_the_point_given() {
    let layout = Layout {
        panel_columns: 3,
        panel_pitch_x_mm: 20.0,
        turn_deg: 180,
        turn_every: TurnEvery::Columns,
        turn_center_x_mm: Some(5.0),
        turn_center_y_mm: Some(5.0),
        ..Layout::default()
    };
    let (out, rings) = layout
        .panel(&[rect(1.0, 2.0, 1.0, 1.0)], &[square(2.0, 2.0, 1.0)])
        .unwrap();
    let at: Vec<(f64, f64)> = out.iter().map(|o| (o.x, o.y)).collect();
    assert_eq!(at, vec![(1.0, 2.0), (29.0, 8.0), (41.0, 2.0)]);
    assert!(rings[1].iter().all(|p| p.0 > 27.0 && p.1 > 7.0));
}

#[test]
fn a_turn_that_is_not_a_quarter_or_half_a_centre_is_refused() {
    for bad in [
        "panel_turn_deg = 45",
        "panel_turn_every = some",
        "panel_turn_center_x_mm = 1",
    ] {
        let found = parse(bad).and_then(|s| s.layout.validate());
        assert!(found.is_err(), "{bad}");
    }
    let s = parse("panel_turn_deg = 270\npanel_turn_every = checker").unwrap();
    assert_eq!(
        (s.layout.turn_deg, s.layout.turn_every),
        (270, TurnEvery::Checker)
    );
}

#[test]
fn the_web_of_a_polygon_is_measured_between_outlines() {
    let openings = [rect(0.0, 0.0, 1.0, 1.0)];
    // 0.05 mm of sheet between the rectangle and the first polygon, and the second polygon far from both
    let rings = [square(1.05, 0.0, 1.0), square(5.0, 5.0, 1.0)];
    let webs = narrow_webs_with(&openings, &rings, 0.1);
    assert_eq!(webs.len(), 1, "{webs:?}");
    assert_eq!((webs[0].first, webs[0].second), (1, 2));
    assert!((webs[0].web_mm - 0.05).abs() < 1e-9);
    assert!(narrow_webs_with(&openings, &rings, 0.04).is_empty());
    assert!(narrow_webs_with(&openings, &rings, 0.0).is_empty());
    // a round opening inside a polygon overlaps it
    let inside = [Opening {
        form: Form::Round,
        ..rect(5.0, 5.0, 0.2, 0.2)
    }];
    let webs = narrow_webs_with(&inside, &rings, 0.1);
    assert!(webs.len() == 1 && webs[0].web_mm <= 0.0, "{webs:?}");
}

#[test]
fn the_window_reads_the_layout_from_its_fields() {
    let mut w = Window::new(Lang::En);
    assert_eq!(w.layout(), Ok(Layout::default()));
    for key in LAYOUT_KEYS {
        assert!(w.field_index(key).is_some(), "{key}");
    }
    for (key, text) in [
        ("panel_columns", "2"),
        ("panel_pitch_x_mm", "30"),
        ("panel_turn_deg", "180"),
    ] {
        let k = w.field_index(key).unwrap();
        w.set_field(k, text.to_string());
    }
    let layout = w.layout().unwrap();
    assert_eq!((layout.panel_columns, layout.turn_deg), (2, 180));
    let k = w.field_index("panel_turn_deg").unwrap();
    w.set_field(k, "45".to_string());
    assert!(w.layout().is_err());
}

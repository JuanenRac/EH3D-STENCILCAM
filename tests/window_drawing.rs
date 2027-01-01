// =============================================================================
// EH3D-STENCILCAM - tests/window_drawing.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window opens a drawing (DXF) as `convert` does.

use eh3d_stencilcam::lang::Lang;
use eh3d_stencilcam::window::{Window, LAYER_EXTENSIONS};

#[test]
fn the_window_opens_a_drawing() {
    assert!(LAYER_EXTENSIONS.contains(&"dxf"));
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("window_drawing");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let drawing = dir.join("holes.dxf");
    std::fs::write(
        &drawing,
        "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nCIRCLE\n8\n0\n10\n6\n20\n2\n40\n0.3\n0\nENDSEC\n0\nEOF\n",
    )
    .unwrap();
    let mut window = Window::new(Lang::En);
    assert!(window.open(&drawing), "{:?}", window.status);
    let layer = window.layer.as_ref().expect("the drawing is open");
    assert_eq!(layer.openings.len(), 1);
    assert!(
        !layer.doubtful && layer.notes.is_empty(),
        "{:?}",
        layer.notes
    );
}

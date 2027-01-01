// =============================================================================
// EH3D-STENCILCAM - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-STENCILCAM - solder paste stencils from the paste layer of a board.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]
//! The pads of a paste layer become openings; each opening is shrunk, rounded and compensated for the kerf of the laser; the ratios that decide whether the paste
//! comes out of an opening are checked; and the closed paths are written as G-code for a laser or as HP-GL for a plotter.

// the zoom and pan of a drawing, the list of files and the command line of the window: one copy in EH3D-COMMON
pub use eh3d_gui_kit::{browse, shot, viewport};
pub mod compare;
pub mod config;
pub mod crib;
pub mod dxf_in;
pub mod dxf_out;
pub mod eh3dfile;
#[cfg(feature = "gui")]
pub mod gui;
pub mod lang;
pub mod layer;
pub mod layout;
pub mod openings;
pub mod output;
pub mod polygon;
pub mod profile;
mod reasons;
pub mod server;
pub mod sim;
mod unite;
pub mod window;

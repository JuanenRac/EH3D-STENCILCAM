<!-- =============================================================================
EH3D-STENCILCAM
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-STENCILCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-STENCILCAM
<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Solder paste stencils from the paste layer: openings, ratio checks and cutting paths

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line program (`eh3d-stencilcam`) with 403 tests that run on a computer: turns the pads of a paste layer into stencil openings (shrunk, rounded, compensated for the laser kerf and checked for paste release) and writes them as G-code or HP-GL. It has a window (built with `--features gui`) that opens a paste layer and draws the pads and the cutting paths, and the window has been seen on a screen; it has not been tried on a machine and it has not been checked against a collection of real files.

---

> **Safety and security status:** this program does not control any machine and is not a safety system. What it produces must be checked by a person before anything is run on a machine; nothing here has run on real hardware.


## 📋 At a glance

| | |
|---|---|
| Version | `0.2.8` |
| Maturity | Functional |
| Tests | 403 |
| Stack | Rust |
| On real hardware | Not tried: nothing here has run on a machine |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Structure](#-repository-structure) · [Related](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Core | 🟡 | turns the pads of a paste layer into stencil openings (shrunk, rounded, compensated for the laser kerf and checked for paste release) and writes them as G-code or HP-GL; tested on a computer with normal and damaged input, not with a collection of real files. |
| Command line | 🟡 | `eh3d-stencilcam` runs the same functions as the library and prints the result; every error comes back as a message and a non-zero exit code. |
| Tests | 🟡 | 403 tests pass (`cargo test`), with normal cases, edge cases and damaged input, and a simulated laser with a link that loses and damages lines by chance (with a seed), resends, safe stop and resume. |
| Security | 🟡 | Plain safe Rust (`forbid(unsafe_code)`): nothing panics on the files it is given and a bad value is an error with its reason; no independent review. |
| Window | 🟠 | Written (egui, `--features gui`): open or drop a paste layer, choose the material, edit the parameters, see the pads and the cutting paths (the openings that will not release the paste in red), zoom and pan, export; its logic is tested, but it has not been looked at on a screen yet. |
| Real hardware | 🔴 | Not tried: nothing here has been run on a machine. |
| Documentation | 🟡 | README in eight languages, the changelog and the two pictures drawn from `docs/`. |

## 🎯 Overview

* **The openings** (`src/openings.rs`): every pad flashed in the paste layer (rectangular, round or obround, in millimetres whatever the units of the file) is an opening; it is shrunk by the percentage of the material, and the cut line is made smaller by the kerf of the laser so that the hole comes out the size that was asked. A stencil for the bottom side can be mirrored.
* **The ratios** (`src/openings.rs`): the aspect ratio (the small side over the thickness of the sheet, at least 1.5) and the area ratio (the area of the opening over the area of its walls, at least 0.66) say whether the paste will leave the opening; an opening that fails is reported with its position, and `convert` refuses to write until it is looked at (or `--force`).
* **The paths** (`src/output.rs`, `src/profile.rs`): rounded rectangles, circles and obrounds as closed paths in the order of a nearest-first walk; G-code for a laser at constant power with the laser off while travelling, or HP-GL at 40 units to the millimetre; profiles for Mylar, Kapton and steel with their thickness, shrink, corner radius and kerf as starting points.
* **An incomplete stencil is not written:** `convert` refuses to write the file when the layer has pads, tracks or regions that cannot become openings (a region with a hole or an outline that is too long, and, with `polygon_openings = no`, a polygon, a region that is not a rectangle or a track at an angle) unless `--force` is given. With no opening at all `convert` writes no file and ends with 1, with `--force` either.
* **A layer that may be cut short is not written:** `convert` also refuses to write when the reader doubts that the shapes are the whole layer or have its size (no end command, units supposed or maybe inches) unless `--force` is given; the window refuses in the same way and writes only when the box to write anyway is ticked.
* **The layer is read from its bytes:** `--max-bytes N` refuses a file over the limit (256 MiB by default); text that is not UTF-8 is read as Latin-1 with a warning. The warnings and errors of the reader are printed with their stable code and `--hide CODE[,CODE]` leaves out the notices of those codes; an error of the reader counts as a part of the layer that was lost, so `convert` refuses it unless `--force` is given. The openings come from the layer as EH3D-GERBERVIEWER composes it: every copy of a step and repeat, clear polarity taken away, block apertures at each flash and apertures with their holes and corners. A pad that is left with a hole, or with a shape that is not a rectangle, a circle or an obround, is not an opening, and what could not be composed is a note, so `convert` refuses to write unless `--force` is given. `--arc-tolerance MM` sets how closely arcs are followed, and the refusal of a large file is written in the language of the `language` setting (that of the system by default). A layer with two different units, a second format that differs or a word written twice in a block (`units-conflict`, `format-redefined`, `word-repeated`) is refused in the same way, and the window shows these lines too.
* **The window warns about a layer it doubts:** when the reader says that the layer may be cut short or in other units (no end command, units supposed, maybe inches), or the file says with `.FileFunction` that it is not a paste layer, a warning stays in the status bar of the window; the stencil is still worked out. `check` already ends such a layer as inconclusive.
* **One pad, one opening:** a pad that one flash of a macro draws with several shapes (the rounded rectangle written as a polygon, four circles and four lines, for one) is joined into one opening before the shrink, the reduction and the kerf are taken, and the corners of the pad follow them. Shapes of one flash that do not touch stay separate openings and two flashes are never joined; a join that leaves a hole, that is not a rectangle, a rounded rectangle, an obround or a circle with its sides along the axes, or that cannot be made safely is a note and nothing is opened for it. `unite_flash_shapes = no` in `stencil.cfg` makes an opening of each shape, each reduced by itself. Tried on synthetic layers only.

## 🧩 Role in EH3D

EH3D-STENCILCAM is one program of the EH3D Fabrication Suite. It works as a library and a command line and, built with `--features gui`, as a window in the look the other programs of the suite share. It reads and writes plain files, so it can be used on its own or between the other programs.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-STENCILCAM architecture: who uses it, what it holds and what it depends on" width="100%">
</p>


How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/stencilcam-01-window.png" alt="The window with the example paste layer" width="100%">
</p>

<p align="center"><em>The window with the example paste layer: the pads, the cutting path of each opening and the opening that will not release the paste, with its notice at the bottom.</em></p>

## ✨ Features

* **A library and a command line:** every command of `eh3d-stencilcam` is a function of the library, so another program of the suite can call it without starting a process.
* **Strict command line:** an option that is written wrong (`--powr`) or a word too many is an error that names it, not something to ignore; the program would otherwise make its output with the default values.
* **Tests with damaged input:** the tests also feed empty files, garbage, huge numbers and cut files, and none of them may panic.
* **No guessing:** a value that does not make sense is an error that says which value and why, never a result that only looks right.
* **The program for the laser is never half written:** the G-code or HP-GL file is written to a temporary file beside the real one and renamed over it, in the command line and in the window, so that a cut or a full disk leaves the old file whole and not a program that stops in the middle of a cut. When it fails the temporary file is removed and the error starts with the code `file_unwritable` and the name of the file.
* **No unsafe code:** `#![forbid(unsafe_code)]` in the library and the program.
* **The G-code carries the standard header and a faster order:** the file starts with comment lines for the generator, the units and the layer with its SHA-256, a rectangle with sharp corners has no repeated points, and the order of the cuts is found with a grid, so a hundred thousand openings are ordered in moments.
* **A wait after the laser is switched on:** `--laser-wait SECONDS` writes a `G4` wait after each `M3` so that the laser is at its power before the head moves (0 by default: no wait); the tests read the G-code back with the reader of the suite and find no warning and no cut with the laser off. `--rapid MM_MIN` (or `rapid_mm_min` in `stencil.cfg`, from 100 to 100000, 0 by default: no estimate) is the speed of the moves with the laser off: `convert` then prints the estimated time of the G-code job (cutting, waiting for the laser and moving; the acceleration of the machine is not counted).
* **The material and its figures:** `--material mylar|kapton|steel` chooses the profile and `--thickness MM`, `--shrink PERCENT`, `--radius MM` and `--kerf MM` replace one of its figures; `--mirror` makes the stencil of the bottom side.
* **Placing the stencil on the sheet:** `--origin X,Y` moves the lower-left corner of the openings to X,Y and `--bed WIDTH,HEIGHT` refuses to write when the head would leave the bed, with a point of a contour or, in G-code, with the start of a lead-in or the end of a lead-out; without them the coordinates of the board are used as they are. The window writes the program `convert` writes with the same values: it has the lead-ins and lead-outs (also by shape), the wait of the laser, the passes, the origin and the bed among its parameters, and leaves out an opening repeated in the same place.
* **A straight lead-in and lead-out on every cut:** the G-code starts and ends each contour with a straight line that lies inside the opening, on the part that falls away, so that the burn of the start and the end is never on the edge nor on the sheet that is kept (0.3 mm each by default, `--lead-in MM`, `--lead-out MM` or `lead_in_mm` and `lead_out_mm` in `stencil.cfg`; 0 writes none and the program is the one written without leads). The line leaves the first point of the contour along the halving of its corner and never goes past the middle of the opening. The laser stays off while the head travels to the start of the lead-in, is switched on there (and waits, if asked), and is switched off at the end of the lead-out. A lead is not written in HP-GL.
* **Leads by form:** a round opening and a rectangular one can have their own lead-in and lead-out (`--lead-in-round MM`, `--lead-out-round MM`, `--lead-in-rect MM`, `--lead-out-rect MM` or `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` in `stencil.cfg`, from 0 to 5 mm); one that is not given is the general `--lead-in` or `--lead-out`, and an obround opening always uses the general ones. The estimate of the time counts the leads of each form. See `docs/leads-by-form.md`.
* **What is refused without being asked for:** a layer whose file says it is not paste, a drawing that may be cut short or does not say its unit and an opening that lies inside another one are not written without `--force` (the box "write anyway" of the window), and `check` does not pass them; a bottom paste layer without `--mirror`, or a top one with it, is warned about. A file that is not a program of this tool is replaced only with `--overwrite`, and a layer or drill file of a board never. "Write anyway" and the mirror of the window do not carry over to the next layer.
* **A drawing as input, and the speed, the laser scale and the passes in `stencil.cfg`:** a file ending in `.dxf` is read as a drawing (the circles become round openings and the closed rectangles with their sides along the axes rectangular ones; the unit of the drawing is read and any other entity is a note, so `convert` refuses to write unless `--force` is given); `--feed`, `--smax` and `--passes` (`feed_mm_min`, `smax` and `passes` in the file; 600 mm/min, 1000 and one pass by default) set the speed of the cut, the top of the laser power scale and how many times every contour is cut. Tested on a computer only: nothing has been cut on a laser.
* **Narrow webs, repeated openings and the paste in `check`:** `--min-web MM` (or `min_web_mm` in `stencil.cfg`, from 0 to 5 mm, 0.1 by default, 0 for no warning) warns, in `check` and in `convert`, of two openings whose web (the sheet that stays between them) is narrower, or that touch or overlap, and never stops `convert`; two openings of the same form, size and place are one hole, so the second is left out with a note instead of being cut twice; `check` prints how many openings there are of each form and the paste they hold (in microlitres) and `check --json` prints that and the rest of the result as one JSON object for other programs. Tested on a computer only.
* **The sheet from the tool crib:** `--sheet-file SHEETS.csv --sheet NAME` (or `sheet_file` and `sheet_name` in `stencil.cfg`) takes a sheet from the table of sheets that the tool crib exports (`export-sheets-csv`): its thickness, its reduction of every opening on each side, its kerf (a kerf of 0 takes the beam width of the laser of `--crib`) and its ratio limits replace those of the material. The columns are found by their names, the file is read with a size limit (1 MiB) and a row limit, every fault names its row, and the command line wins over the sheet and the sheet over the settings file. No figure is a default of this program: a limit of 0 gives none. The window shows the sheet that was chosen.
* **A drawing as output:** `convert LAYER OUT.dxf` writes the openings as the stencil has them, circles and rectangles in millimetres, so that the same program reads them back; an obround opening is refused unless `--force` leaves it out, and a file that exists is never replaced unless `--overwrite` is given (`--create`, the default, refuses it). A pad with round corners cannot be drawn either and is treated like an obround one. The polygons (`polygon_openings`) are written after them as closed polylines of their corners, and a drawing that holds such a polyline is read back as a polygon.
* **The window reads `stencil.cfg`, warns of narrow webs and draws:** it reads the settings file as `--config` does (the button *Settings file...*, a `.cfg` file dropped on it or `gui --config FILE`), with the same ranges and refusals, the sheet it names and the estimated time; it shows the pairs of openings whose web is narrower than `min_web_mm`; and a name that ends in `.dxf` gets the drawing that `convert` writes, never over a file that exists.
* **Reductions, panes, panel and comparison:** `extra_reduction_round_mm`, `extra_reduction_rect_mm`, `extra_reduction_obround_mm` (`--extra-reduction-round`, `-rect`, `-obround`) take more or less from each side of the openings of one form; `windowpane_min_mm`, `windowpane_pane_mm`, `windowpane_web_mm` (`--windowpane-min`, `--windowpane-pane`, `--windowpane-web`) split a large rectangle into panes so that a thermal pad is not one hole; `panel_columns`, `panel_rows`, `panel_pitch_x_mm`, `panel_pitch_y_mm` (`--panel CxR`, `--panel-pitch X,Y`) repeat the board. All are off by default, go in `stencil.cfg` and are followed by the window too. `compare LAYER.gtp STENCIL.dxf` says which pads have no opening, which openings are on no pad or past their pad (`compare_tolerance_mm`, `--tolerance`) and how much of the area of the pads is open. Tested on a computer only: no paste has been printed. The boards of a panel can be turned: `panel_turn_deg` (`--panel-turn`), `panel_turn_every` (`--panel-turn-every`: all, columns, rows, checker) and `panel_turn_center_x_mm`, `panel_turn_center_y_mm` (`--panel-turn-center X,Y`). The window has a field for each of these values, and the narrow web check covers polygons too. `compare` also ends with 1 when a pad is less open than `compare_min_open_percent` (40 by default, 0 for no minimum). The output of `convert` is chosen by its ending: `.nc`, `.ngc`, `.gcode`, `.gc`, `.tap`, `.cnc`, `.txt` or none for G-code, `.plt`, `.hpgl`, `.hp` or `.hgl` for a plot and `.dxf` for a drawing; any other ending is refused.

## 🔒 Security & Safety

| Threat | Defense |
|---|---|
| A damaged, truncated or empty file | no panic: the tests cut valid input at every position and feed garbage |
| A number that makes no sense (negative, not finite, absurdly large) | refused with an error that names the value; nothing is rounded into something plausible |
| Unsafe memory use | plain safe Rust with `forbid(unsafe_code)` |

**What is not defended:** a result that was produced cleanly is not a verified result. Nothing here knows the limits of a machine, and the program has had no independent review. Report a vulnerability privately (see [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

The library is `eh3d_stencilcam` (`use eh3d_stencilcam::...`); the command line is `eh3d-stencilcam`. The commands are these; each prints its result on the standard output and reports an error on the standard error with a non-zero exit code. Nothing goes over the network unless the server mode is asked for (see Configuration).

The one other connection is the notice of a new version of the window (**Tell me about new versions**, off until you turn it on): at most once a day it asks GitHub for the latest release and checks its signed record; it downloads and installs nothing and sends nothing about you or your files.

```text
eh3d-stencilcam convert LAYER.gtp|DRAWING.dxf OUT.nc|OUT.plt|OUT.dxf [--material mylar|kapton|steel] [--thickness MM] [--shrink PERCENT] [--radius MM]
                [--kerf MM | --crib FILE.csv --crib-laser NAME] [--sheet-file SHEETS.csv --sheet NAME] [--feed 600] [--smax 1000] [--passes 1] [--laser-wait SECONDS] [--lead-in MM] [--lead-out MM]
                [--lead-in-round MM] [--lead-out-round MM] [--lead-in-rect MM] [--lead-out-rect MM] [--rapid MM_MIN] [--origin X,Y] [--bed WIDTH,HEIGHT] [--config FILE] [--mirror] [--force] [--create | --overwrite] [--to-server]
eh3d-stencilcam check LAYER.gtp|DRAWING.dxf [--material ...] [--thickness MM] [--shrink PERCENT] [--min-web MM] [--sheet-file SHEETS.csv --sheet NAME] [--min-aspect N] [--min-area N] [--region-fit PERCENT] [--json [--to-server]]
eh3d-stencilcam project info FILE.eh3d
eh3d-stencilcam project convert FILE.eh3d [--layer NAME] [--plt] [options of convert]
eh3d-stencilcam config
eh3d-stencilcam server [status] [--config FILE]
eh3d-stencilcam [gui] [LAYER.gtp]
eh3d-stencilcam gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]
convert and check also take [--max-bytes N] [--hide CODE[,CODE]] [--arc-tolerance MM] [--polygons | --no-polygons]
eh3d-stencilcam compare LAYER.gtp STENCIL.dxf [--tolerance MM] [--panel CxR --panel-pitch X,Y] [--mirror] [--json]
convert and check also take [--extra-reduction-round|rect|obround MM] [--windowpane-min MM] [--windowpane-pane MM] [--windowpane-web MM] [--panel CxR] [--panel-pitch X,Y] [--panel-turn DEG] [--panel-turn-every WHICH] [--panel-turn-center X,Y]
```

**The project of the suite.** A `.eh3d` file holds one branch for each program. `project info FILE.eh3d` shows the layers of the job (the branch `manufacturing/`, a `.eh3dproj` package) and the stencils kept in the project; `project convert FILE.eh3d [--layer NAME] [--plt]` turns each paste layer of the job (or the one named) into a stencil with the same options and the same refusals as `convert`, and keeps it in the branch `stencilcam/` only, with a copy of the layer and the content of the branch it came from. When the job changes afterwards, `project info` says that the stencils are out of date and ends with 1. In the window, a dropped `.eh3d` file opens the paste layers of its job (the top and the bottom side are chosen from a list) and the stencil is saved back to the project, and a table of sheets (`.csv`, dropped or opened with its button) offers its sheets in a list. When saving would remove a signature of the project or of its branch, the window asks first and writes nothing unless it is agreed. The window does not write over a project that another program saved since it was opened or saved there, also when it was saved while a question waited: it says so and offers to read the project again (with the same layer when the job still has it), to save a copy of it under another name with the stencil in it, or to close. The command `project convert` looks at it too: when another program saves the project while the stencils are being made, nothing is written over it.

## ⚙️ Configuration

A small settings file, `stencil.cfg` (`key = value`, one per line, `#` starts a comment), holds what is worth tuning: `lead_in_mm` and `lead_out_mm`, the length of the straight lead-in before each contour and of the lead-out after it (0.3 mm by default, from 0 to 5; 0 writes none), and `laser_wait_s`, the wait after the laser is switched on (0 by default, up to 60). `eh3d-stencilcam config` prints the file with every default (`examples/stencil.cfg` is that file) and `--config FILE` reads one; `--lead-in MM`, `--lead-out MM` and `--laser-wait SECONDS` give the same settings on the command line and win over the file. A key that is not known, given twice or out of its range is an error that says its line. The rest is given as arguments of the command line (see Interfaces) and every default is written in the help of the command (`eh3d-stencilcam help`). The fixed limits live in the code as named constants and are covered by tests. `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` (with the options `--lead-in-round`, `--lead-out-round`, `--lead-in-rect` and `--lead-out-rect`) give the leads of the round and of the rectangular openings; they are written as comments in the file and, when they are not given, the general `lead_in_mm` and `lead_out_mm` are used. `min_web_mm` (with `--min-web`) is the narrowest web between two openings that is not warned about (0.1 mm by default, from 0 to 5; 0 gives no warning). `min_aspect` and `min_area` (with `--min-aspect` and `--min-area`) are the ratio limits under which an opening does not release the paste (1.5 and 0.66 by default), and `region_fit_percent` (with `--region-fit`, 0 by default, up to 20) opens a region that fills nearly all of its rectangle, such as a pad with cut corners, as that rectangle. `--crib FILE.csv --crib-laser NAME` takes the kerf from a laser tool of the CSV that the tool crib exports. A check that does not pass ends with the code 1, and a mistake in what was asked (an unknown command, option or setting, a value that does not make sense or something that is missing) with the code 2. `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) and `compose_max_cuts` (100000) say how a layer is composed before the openings are made; with `compose_layers = no`, or past a limit, what is not drawn is a note. `unite_flash_shapes` (yes) joins the shapes of one flash of a macro into one opening before it is reduced. `polygon_openings` (yes, with `--polygons` and `--no-polygons`) opens a region that is not a rectangle and a track at an angle along their outline, with sharp corners; `check` measures their ratios of the paste with their narrowest width, area and edge, the window shows and cuts them, and `convert` writes them as G-code, HP-GL or a drawing (a closed polyline of their corners). `polygon_openings = no` leaves them out and says so. `check` is also inconclusive, and ends with 1, when it finds nothing but could not look at part of the layer (a shape that cannot become an opening, errors of the reader, a file that may be cut short or in other units, no opening at all): that is not a pass. `inconclusive_exit_zero = yes` ends such a check with 0, and the output still says it.

**Server mode.** `convert --to-server` keeps the G-code (or the HP-GL plot) it has just written on the EH3D server as an artifact, with the values it was cut with, and `check --json --to-server` keeps the result of the check, so the other programs of the suite find them there. The link is the one client of the suite (`eh3d-serverclient` of EH3D-COMMON) and its keys go in the settings file: `server_address` (`host:port`; empty means off), `server_token` (write-only, never shown), `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default). The refusals of the server are told by their code in the language of the `language` setting (`auto` by default, the one of the system, or `en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`), which also gives the language of the translated refusals of the command and of the window when the file is read; choose it on Windows, where the system usually says none. `eh3d-stencilcam server status --config FILE` shows the settings (the token as `***`) and what the server answers. Nothing is sent without an address and the local work never depends on the server.

## 🚀 Quick start

You need a stable Rust toolchain (1.89 or newer).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/paste.gtp
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/paste.gtp   # a picture of the window
```

To take a picture of the window without opening it by hand, run it with `--shot FILE.png` (also `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): it opens at that size, saves the PNG, keeps no settings and closes by itself (exit code 0 when the file was written, 1 when it was not, 2 for wrong arguments).

## 🧪 Testing

The suite has 403 tests (`cargo test`, run on Windows and Linux in the CI). They check the normal cases, the edge cases and damaged input: empty files, garbage and cut files never panic. The CI also runs `cargo fmt --check`, `cargo clippy` with warnings as errors and `python -I tools/ci_validate.py`.

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`; each version has its entry in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` build the program, `test.bat` / `test.sh` run the tests and `run.bat` / `run.sh` run it with a sample. Releases are published on GitHub.

### Downloads

Each release has the program with its window for Windows (64 and 32 bits) and Linux (64 bits), as `<name>-<version>-<system>.zip` (Windows) or `.tar.gz` with the program, the licence, the readme, the icon and the examples. The files are built by GitHub Actions, listed with their SHA-256 in `eh3d-release.json` and signed with the EH3D key. To check a download, compare its hash with the `.sha256` file next to it (`sha256sum -c`) and check its signature with the `.sig` file next to it (`ssh-keygen -Y verify`). Each release also has a `SHA256SUMS` file with the SHA-256 of all its files (`sha256sum -c --ignore-missing SHA256SUMS`); releases published before this file was added do not have it.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-STENCILCAM" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-STENCILCAM/
├── src/
│   ├── cli_args.rs                              the arguments of the command line, the same file in every small utility
│   ├── compare.rs                               a drawing of openings against the paste layer
│   ├── config.rs                                the settings file: the lead-in and lead-out of the cuts and the laser wait
│   ├── crib.rs                                  the kerf of the laser and the sheets, from the CSV tables of the crib
│   ├── dxf_in.rs                                reads a drawing (DXF): circles and rectangles become openings, the rest is a note
│   ├── dxf_out.rs                               writes the openings as a drawing (DXF) of circles and rectangles
│   ├── eh3dfile.rs                              the .eh3d project: the paste layers of the job in, the stencils in their own branch
│   ├── gui.rs                                   the window (egui, with the gui feature): draws the state and passes on what the person does
│   ├── lang.rs                                  the words of the window in the eight languages
│   ├── layer.rs                                 reads a layer from bytes and shows what the reader says by its code
│   ├── layout.rs                                reduction by form, panes and panel
│   ├── lib.rs                                   the library: what every command uses
│   ├── main.rs                                  the command line
│   ├── openings.rs                              a part of the logic
│   ├── output.rs                                a part of the logic
│   ├── polygon.rs                               openings that follow a polygon or a track at an angle
│   ├── profile.rs                               a part of the logic
│   ├── reasons.rs                               the reasons of a refusal in the language of the window
│   ├── server.rs                                the server mode: the result of the program kept on the EH3D server as an artifact
│   ├── sim.rs                                   a simulated laser and link: lost lines, resends, safe stop and resume
│   ├── unite.rs                                 joins the shapes of one flash of a macro into one pad
│   └── window.rs                                the state of the window without a screen: layer, material, parameters, cuts, export and status
├── tests/
│   ├── fuzz.rs                                  fuzz tests with a fixed seed: damaged files, cuts and odd numbers
│   ├── dxf.rs                                   tests of the DXF drawing, the speed, the laser scale and the passes of the cut
│   ├── estimate.rs                              tests of the estimated time of a job and of the rapid speed of the settings
│   ├── lead_forms.rs                            tests of the leads by form of the opening, their keys and options
│   ├── layout.rs                                reduction by form, panes, panel, comparison and help
│   ├── panel_turn.rs                            turned boards of a panel, webs of polygons and the layout in the window
│   ├── leads.rs                                 tests of the straight lead-in and lead-out of the cuts and of the settings file
│   ├── reading.rs                               tests of reading files: the size limit, text that is not UTF-8, notices by code
│   ├── readme.rs                                tests that run what the README and the run scripts promise
│   ├── stencil.rs                               tests of the library and the command line
│   ├── strict.rs                                tests of the command line: options and words it does not know
│   ├── atomic_write.rs                          tests of the write through a temporary file that is renamed
│   ├── window_cli.rs                            tests that a build without the gui feature stays a command line
│   ├── window_config.rs                         tests that compare the window with the command: settings file, webs, drawing
│   ├── reqs.rs                                  tests of the register of requirements
│   ├── shape_open.rs                            tests of the openings from macro pads, regions and tracks along an axis
│   ├── ratio_limits.rs                          tests of the ratio limits, their reasons and the exit code 1
│   ├── crib_kerf.rs                             tests of the kerf from the crib CSV, its limits and damaged tables
│   ├── sheets.rs                                tests of the sheets from the crib: reader, options, settings, window
│   ├── dxf_out.rs                               tests of the drawing of the openings: read back, never over a file
│   ├── project.rs                               tests of the project: branches, out of date, command line, window and sheets
│   ├── unite.rs                                 tests of the pads of several shapes joined into one opening
│   ├── cli.rs                                   tests of the command line: what is refused, what is written and the exit codes
│   ├── generated_gcode.rs                       tests that read the written G-code back and walk it strictly
│   ├── more.rs                                  more tests: the materials, the reading of a layer and the cuts
│   ├── placement.rs                             tests of `--origin` and `--bed`: where the stencil goes on the sheet
│   ├── polygon.rs                               tests of the openings that follow a polygon or a track at an angle
│   ├── private_corpus.rs                        tests of the readers against a private collection of sample files named by EH3D_CORPUS
│   ├── open_items.rs                            tests of refused outputs and values, counted notes, obround paste and barely open pads
│   ├── webs.rs                                  tests of the webs between openings, repeated openings, the paste held and `check --json`
│   └── window_program.rs                        tests that the window writes the same program as `convert` with the same values
├── examples/
│   ├── paste.gtp                                a sample to try the program with
│   ├── paste.dxf                                the same pads as a drawing (DXF)
│   └── stencil.cfg                              the settings file with every default, as `eh3d-stencilcam config` prints it
├── docs/
│   ├── NOT_YET.md                               good ideas that are left out of this version, with why and when
│   ├── REQUIREMENTS.md                          the register of requirements: state, evidence and the test of each
│   ├── SCOPE.md                                 what the program is for, what it will not do and what it never decides
│   ├── STATUS.md                                what exists, what is missing and what is still open
│   ├── THREAT_MODEL.md                          the threat model: what is protected, what is not trusted
│   ├── leads-by-form.md                         leads by form of the opening, with worked values
│   ├── architecture.json                        data of the Architecture picture
│   ├── structure.json                           data of the Repository Structure picture
│   └── THIRD_PARTY_NOTICES                      the third-party notices: the crates the program is built with and their licences
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and release workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the workspace and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* The window has not been looked at on a screen yet, and it does not show the ratios of each opening: `check` does.
* It has not been tried on a machine nor with a collection of real files, and it has had no independent review.
* A pad with a hole is not turned into an opening (a note says why), a polygon is cut with sharp corners (its web to other openings is measured), the profiles of the materials are starting points, and there is no step-by-step multi-pass cutting for a steel sheet.

**Next**

* Try it with a real paste layer and a laser.
* Look at the window on a screen and finish it: a view of the paste ratios of each opening.
* Try it with real files and with the other programs of the suite.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): the readers of Gerber, Excellon and G-code
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): laser engraving and cutting
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): the viewer of Gerber layers
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): the tool crib shared by the CAM programs
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): the checking of G-code before it reaches a machine

## 📚 Documentation

* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Threat model](docs/THREAT_MODEL.md): what the program protects, what it does not trust and what stays open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.
* [Architecture and structure data](docs/architecture.json): the data the two pictures are drawn from.
* [Third-party notices](docs/THIRD_PARTY_NOTICES): the crates the program is built with, their licences and their copyright notices.

## 🤝 Contributing & Community

* Before a pull request run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `python -I tools/ci_validate.py`: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.

# Changelog

All notable changes to this project are documented here.

## [Unreleased]

### Fixed

- **Build:** the program builds again with the current layer composition of the gerber viewer library; the limit of edges of one cut, which has no setting here, keeps the value of the library.
- **Spanish:** one word, «abertura», for an opening in all the messages.
- **The window opens drawings:** a `.dxf` file is read as `convert` reads it (before, it was read as a Gerber layer and refused). A drawing that may be cut short or does not say its unit is not written unless the box to write anyway is ticked.

## [0.2.8] - Openings that stay on their pads and safer outputs

### Before updating

- **`compare` can now fail:** a pad with less than 40 % of its area open ends it with 1 (`compare_min_open_percent` in the settings file; 0 takes the minimum away).
- **An output with an ending that is not known is refused** instead of receiving G-code, and `.hpgl`, `.hp` and `.hgl` are written as a plot, like `.plt`.
- **`--smax` must be a whole number** and `--max-bytes` a whole number above 0.

### Added

- **A `language` setting** (`auto` or one of the eight codes) gives the language of what the server answers, of the translated refusals of the command and of the window when the settings file is read. Windows usually names no language to a program, so the refusals of the server came in English there.

### Fixed

- **The arms of an L-shaped or U-shaped opening stay on their pad** after the reduction.
- **The laser is switched off before the first move** of a program.
- **`build.bat` ends with an error** when the build fails.
- **The notes of a drawing say how many entities were left out**, and a bulge that cannot be read is no longer taken as a straight side.
- **The paste of an obround opening** is that of its shape, not that of the box that holds it.
- **A `#` inside a name of the settings file** is kept; a comment starts at the beginning of the line or after a space.
- **A copy made with "save under another name"** is removed when the question about the signature is answered with no.
- **A clear shape that could not be cut out** is no longer written by `--force` or "write anyway".
- **The window names the parts of the layer that were left out**, does not keep the drawing of the previous layer, says how many dropped files it did not open and gives its own reasons for a bad value in the eight languages.
- **What the server kept is compared** with what was sent.
- **The reasons of a refused settings file, table of sheets or parameter** are said in the language of the window; what comes from the system or the Gerber reader stays as it came.
- **A copy made with "save under another name"** is removed too when the program is closed with the question about the signature open.
- **A drawing with too many entities** is refused as soon as the limit is passed, without reading the rest of it.
- **A change of only the READMEs or `docs/`** is tested by the build.

## [0.2.7] - Leads inside the openings and safer outputs

### Before updating

- The lead-in and lead-out of the laser now lie inside each opening, and a drawing that looks incomplete or has no unit needs --force. Not tried on a machine.

### Fixed

- **The leads are inside the opening:** the lead-in and the lead-out were cut on the sheet that stays, outside the opening. They now leave the first point of the contour along the halving of its corner, into the part that falls away, and never go past its middle.
- **A drawing that may be cut short or has no unit is no longer taken as good:** `check` does not pass it and `convert` writes it only with `--force`.
- **An opening inside another one is found:** it is warned about, `check` fails and `convert` and the window write it only when asked to.
- **A layer that says it is not paste is not turned into a stencil unasked**, and a paste layer whose side does not agree with `--mirror` is warned about.
- **Files are no longer written over:** a file that is not a program of this tool is replaced only with `--overwrite`, a layer or drill file of a board never, and the temporary file of a write has a name of its own.
- **The window no longer carries "write anyway" and the mirror to the next layer**, nor the kerf of one sheet of the crib to another that has none.

### Changed

- **Pictures of the README:** taken again with the current window of the program.
- **The shared libraries are pinned again:** the workflows build against EH3D-COMMON v0.5.6 and EH3D-CORE-LIBS v0.2.4, and the check of the third-party notices uses the tool of EH3D-COMMON v0.5.6.

## [0.2.6] - StencilCAM: Gerber study options and new shared base

### Changed

- **The shared libraries are pinned again:** the workflows build against EH3D-CORE-LIBS v0.2.4 and against EH3D-COMMON at one commit of its main branch (`bff3e58`, past v0.5.5, because the notice of a new version is in no released tag yet), and the check of the third-party notices uses the tool of that same commit.
- **The build takes a sibling at a commit:** the workflows can check out a sibling repository by the 40 hexadecimal digits of a commit, not only by a tag or a branch.

### Added

- **A notice of a new version in the window, off until you turn it on:** once a day at most it asks GitHub for the latest release and checks its signed record, and shows the version and the address of the releases; it downloads and installs nothing and sends nothing about you or your files. Not looked at on a screen.
- **Boards turned within the panel:** `panel_turn_deg` (0, 90, 180 or 270, counterclockwise; `--panel-turn`) turns all the boards or every second column, row or board (`panel_turn_every`, `--panel-turn-every`), about the middle of the openings of the board or about `panel_turn_center_x_mm` and `panel_turn_center_y_mm` (`--panel-turn-center`). Off by default.
- **The web between a polygon and another opening** is measured between their outlines and warned about with `min_web_mm` like the web between two openings. It only warns: what is cut does not change.
- **The values of the layout in the window:** the extra reductions, the panes, the panel and the turn of its boards are fields under one heading, read and checked as the settings file reads them.

## [0.2.5] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Changed

- **The tests of the notices of the reader use a layer with no end command (`end-missing`)** instead of one with no unit: the shared Gerber reader now rejects a layer that declares no unit.

## [0.2.4] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the newest released versions of the sibling libraries of the suite.

### Fixed

- **`gui` with a surplus argument or an unknown option is a wrong use (fix, changes behaviour):** it ended with 1; it now says which one it is and ends with 2.
- **`--help` and `-h` after a command show the help and end with 0 (fix).** They were refused as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Italian says "livello" for a layer of a Gerber or drawing file. The term the suite already used most was taken; no native speaker reviewed it.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.

## [0.2.3] - Reductions by opening form, panes, panel and a comparison with the paste layer (no paste printed)

### Added

- **An extra reduction by the form of the opening:** `extra_reduction_round_mm`, `extra_reduction_rect_mm` and `extra_reduction_obround_mm` (or `--extra-reduction-round`, `-rect`, `-obround`; -0.5 to 0.5 mm, 0 by default) take that much more from each side, on top of the reduction of the material or of the sheet. Requirement `STNC-063`.
- **Large rectangles split into panes:** `windowpane_min_mm` (or `--windowpane-min`, 0 by default: none) splits a rectangular opening at least that large into panes of at most `windowpane_pane_mm` (1.5) with `windowpane_web_mm` (0.3) of sheet between them, so that a thermal pad is not one hole. The command and the window make the same openings. Checked on synthetic layers only; no paste has been printed.
- **Panel:** `panel_columns`, `panel_rows`, `panel_pitch_x_mm` and `panel_pitch_y_mm` (or `--panel CxR` with `--panel-pitch X,Y`) repeat the board, before the turn of `--mirror`. Requirement `STNC-064`.
- **`compare LAYER STENCIL.dxf`:** the openings of a drawing against the pads of the paste layer: pads with no opening, openings on no pad or more than `compare_tolerance_mm` (`--tolerance`, 0.05) past their pad, and the open part of the area of the pads, as text or `--json`; it ends with 1 when they do not agree or part of a file could not be looked at. Requirement `STNC-065`.
- The help and the default settings file name every key, and a test holds them to it. With 9 new tests in `tests/layout.rs`.

## [0.2.2] - Current reader limits and checksum list

- This release is built against EH3D-COMMON v0.5.0 and EH3D-CORE-LIBS v0.2.0.
- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS; the older pinned versions no longer had every crate the code needs.

### Fixed

- The documentation matches the releases: the window is built by the release workflow and has not been looked at on a screen, and the files of a release are listed in `eh3d-release.json`.

## [0.2.1] - Threat model and tidier CI

### Added

- **A threat model** (`docs/THREAT_MODEL.md`, linked from the README files in the eight languages and listed in the Repository Structure): what the program protects, what it does not trust, the entry points (the layer and the drawing with their limits, the tables, the checks of the paste, the program for the laser and the bed, the writing of the output, the project and the link to the server), the controls that stand and what stays open, among it that no stencil has been cut with the output, that the bed is optional and that the temporary file of the write has a fixed name.

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- **The help of the command line names `polygon_openings` and the keys of the server:** `--help` lists `--polygons` and `--no-polygons`, `polygon_openings`, `sheet_file`, `sheet_name` and the seven `server_*` keys among the settings that `--config` reads.

- **The openings that follow a polygon or a track at an angle are on by default, and complete (changes what is cut):** `polygon_openings` is now `yes` in `stencil.cfg`, in `config` and in the example, so a region that is not a rectangle and a track at an angle are cut along their outline instead of being a note that leaves the stencil incomplete; `polygon_openings = no` or the new `--no-polygons` leaves them out as before, and `--polygons` asks for them over a file that says no (the two options together are an error). The plain rules of the library (`ShapeRules::default()`, `from_gerber`) still leave them a note, so a caller that reads only the openings loses nothing without a word. What was missing is done: `check` measures the ratios of a polygon with its narrowest width (rotating calipers over its hull, never more than 4 x area / perimeter), its area and its edge, so a polygon that will not release the paste is a reason like any other opening (numbered after the openings, in `--json` as `polygons` and `weak_polygons`) and no longer makes the check inconclusive; the window shows the outline, cuts it, measures it, mirrors it with the pads and writes it; and a drawing (`.dxf`) holds it as a closed polyline of its corners, which the reader of drawings takes back as a polygon (a polyline that is open or has an arc is still a note). `polygon::shown`, `ratios`, `weak_with`, `paste_ul`, `mirrored_with`, `dxf_out::to_dxf_with_polygons`, `dxf_in::from_dxf_rules` and `openings::check_json_with_polygons` are new. The web between a polygon and another opening is not measured and its corners are sharp. With 4 new tests in `tests/polygon.rs` (and 2 changed) and 1 in the window (the ratios, the shrink, the mirror, the drawing that reads back, the command line with the options and the file of settings). Checked on synthetic layers only; no laser has cut one.

- The README now starts with the name and e-mail of the author.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The zoom and pan, the list of files and the command line of the window come from the shared kit:** `browse`, `shot` and `viewport` are `eh3d-gui-kit` of EH3D-COMMON and the languages of the window are `eh3d_i18n::Lang`; the copies are removed and their 25 tests run in the kit. Nothing changes for the person who uses the program.

- The third-party notices list every dependency of this version again.

- The count of tests in the README files (all eight languages) is the one of the code, 371.

- The Interfaces section of the README files lists the commands of the command line, as the help prints them; it held a second copy of the file tree.

- The README files describe the options that choose and adjust the material (`--material`, `--thickness`, `--shrink`, `--radius`, `--kerf`) and `--mirror`.

- The Repository Structure (text tree and picture) lists the server module, the sample settings file, the third-party notices and every test file, and the README files link the third-party notices.

- The README files say that `convert` ends with 1, not 2, when the layer has no opening at all, and that nothing goes over the network unless the server mode is asked for.

- The status page names the tags of the sibling repositories that the workflows take.

## [0.2.0] - Openings can follow a polygon or a track at an angle, off by default

- **The exit codes follow the one convention of the suite (changes exit codes):** a check that did not pass (an opening that will not release the paste, a layer that cannot all become openings, a part that could not be looked at, an out-of-date project) now ends with 1, it was 2; a mistake in what was asked (an unknown command, option or setting, a value that does not make sense or something a command needs that is missing) now ends with 2, it was 1; a file that cannot be read or written stays 1. A script that tests for 1 or 2 must be changed. The help, the settings example, the README files in the eight languages, the requirements and the tests say and check the new codes. Checked with the tests of the command line only; no laser was driven.

- **Openings that follow a polygon or a track at an angle, off by default:** `polygon_openings = yes` (or `--polygons`) turns a region that is not a rectangle and a track at an angle into an outline that the laser follows as it is (`src/polygon.rs`, requirement `STNC-062`) instead of a note that leaves the stencil incomplete. The outline is shrunk by `shrink_percent` about the centre of its box, moved inwards by `reduction_mm` and half of the kerf with the offset of the geometry crate, closed, and kept with sharp corners; a polygon that is gone after that is an error and nothing is cut half way. `convert` writes the outlines after the other openings in G-code and HP-GL (they turn with `--mirror` and move with `--origin`); a drawing refuses them, because it holds circles and rectangles only, `check` says that it could not look at their ratios of paste (so it ends with 2 unless `inconclusive_exit_zero` is on) and the window says that it leaves them out. The key is in `stencil.cfg`, in `config` and in the example. With 10 tests in `tests/polygon.rs` (the rule off and on, the outline of a track and of a triangle, a pad that stays an opening, bad outlines, the shrink and offset, a polygon that is gone, the mirror, the command line and the file of settings). Checked on synthetic layers only; no laser has cut one.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **The readers are tried against the private collection of samples:** `tests/private_corpus.rs` reads every sample of its kind under `EH3D_CORPUS` with the reader of the program, prints its `CORPUS-COUNT` line and fails when there is no sample, when one cannot be read or when the reader panics on one (a sample is named by its number and a short hash, never by its name or content). Without the variable the test says `SKIPPED`; the private run of the suite offers this repository now.

## [0.1.9] - Unread or doubtful input no longer reaches the machine: layers, outlines, height maps and travel are checked

- **EH3D-GERBERVIEWER v0.1.4** is the version the workflows build with.
- **`convert` writes nothing when there is no opening (safety, changes exit codes):** a layer with no pad gave a G-code or HP-GL program that cuts nothing and ended with 0. It now ends with 2 and the reason, in the eight languages, and no file is written, with `--force` either.
- **1 more test** of the Rust code, for the above.
- **EH3D-COMMON 0.4.4** is the version the workflows build with.
- **The window warns about a layer it doubts (safety):** `check` already ended a layer that may be cut short or be in other units as inconclusive, but the window said nothing. It now keeps a warning in its status bar, in the eight languages, when the reader doubts the layer, and another one when the file says with `.FileFunction` that it is not a paste layer. The stencil is still worked out.
- **`convert` and the window refuse a layer that may be cut short or be in other units (safety, changes what is written):** the reader doubted such a layer and `convert` still wrote the stencil. It now stops, in the eight languages, unless `--force` is given (exit code 2); the window refuses the same way and writes only when the box to write anyway is ticked.
- **9 more tests** of the Rust code, for the above, on synthetic layers.

## [0.1.8] - The shapes of one pad are one opening and a check that cannot verify says so (not tried on a machine)

- **A part that could not be checked is not a pass (fix, changes exit codes):** `check` wrote notes about shapes that cannot become openings and still ended with 0. It now says that the result is inconclusive and ends with 2: parts of the layer or of the drawing that become no opening, errors of the reader, a layer that may be cut short or be in other units, and a layer with no opening at all. `check --json` carries `not_checked` with the number of such things. New setting `inconclusive_exit_zero` (no) of `stencil.cfg` gives the exit code 0 back.
- **1 more test** of the Rust code, for the above, on synthetic layers.

- **A pad drawn with several shapes in one flash is one opening (fix, changes what is cut):** the usual rounded rectangle of a paste layer (a polygon, four circles and four lines in one macro) was cut as nine openings that overlap, each reduced by itself. The shapes of one flash of a macro are now joined, in the order of the macro and with its shapes that clear, before the shrink, the reduction and the kerf; a joined pad with round corners keeps them and they follow the reduction. Shapes that do not touch stay separate and two flashes are never joined. A join that leaves a hole, that has a moire or a thermal, that cannot be made safely, or that is not a rectangle, a rounded rectangle, an obround or a circle along the axes (a rounded pad at another angle, for one) is a note, so `convert` refuses the layer unless it is forced.
- New setting of `stencil.cfg`: `unite_flash_shapes` (yes by default; `no` makes an opening of each shape as before). A drawing (`.dxf`) cannot hold a round-cornered opening: it is refused, or left out with `--force`. In the library, `ShapeRules` and `Settings` have the field `unite_flash_shapes` and `Form` has the variant `Rounded`.
- **14 more tests** of the Rust code, for the above, on synthetic layers.

## [0.1.7] - Composed layers are cut as drawn and what cannot be drawn is refused (not tried on a machine)

- **With `compose_layers = no` an offset, scale, mirror or rotation of the whole image is said as not applied (fix):** it was passed over without a word, so the openings could be written in another place or size; `convert` and the window refuse such a layer unless it is forced. 1 more test.
- **The openings are made from the layer as it is composed (fix, changes what is cut):** EH3D-GERBERVIEWER is taken at v0.1.3. Every copy of a step and repeat is now cut (only the first board of a panel was drawn), clear polarity takes paste away, block apertures are flashed where they are used and apertures keep their holes and corners, so a layer that was refused for these is written when what is left are rectangles, circles and obrounds.
- **A polygon pad is no longer cut as a circle:** it has its corners, so it is an opening only when it is a rectangle (or fits one within `region_fit_percent`); anything else is a note and is left out with `--force`. `compose_layers = no` draws as before.
- **A shape with a hole is never opened as the rectangle round it (safety):** a region joined to a hole, or that touches itself, was accepted by `region_fit_percent` when the hole was small; it is now a note.
- New settings of `stencil.cfg`: `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) and `compose_max_cuts` (100000). Past a limit, or with an outline of more than 20000 corners to cut, what is left is said as not drawn exactly and `convert` refuses the layer as before. In the library, `ShapeRules` has the field `compose`.
- **8 more tests** of the Rust code, for the above, on synthetic layers.

## [0.1.6] - The translated documents match the English ones

- **The roadmap of the seven translated READMEs matches the English one:** they no longer list as still to do a control that exists. No code changes.
- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

## [0.1.5] - The stricter Gerber reader, safer saves and the layer lines shown with their code

- **Built against the tag v0.1.4 of EH3D-CORE-LIBS** (it was v0.1.2): its Gerber reader tells what it passed over, so a layer with two different units (`units-conflict`), a second `FS` that differs (`format-redefined`), characters before the first letter of a block or a word written twice in a block (`word-repeated`) is refused by `convert` and by the window, unless it is forced; commands after `M02` are a warning. 1 new test.
- **The window shows what the reader said, with its code:** the lines `convert` prints (the first 20) are in the side panel; before, only the number of parts lost was shown. 1 new test.
- **A file name cannot send a command to the controller from a comment:** a test writes a stencil from a layer whose name holds `!`, `~` and a character outside ASCII, which GRBL obeys wherever they stand, and finds none in the program. 1 new test. Host-tested only.
- **A stencil made at the command line or in the window is not kept over what another program saved:** the write is made with the mark of the moment the project was read, taken before its layers, so a save by another program while the stencils were being made, or between the last look and the write, is refused (`EH3D-PKG-025`) and nothing is written. 1 new test.
- **Built against the tag v0.3.8 of EH3D-COMMON** (it was v0.3.7).
- **A project saved by another program is not written over:** the window keeps the mark of the project from the moment it opens or saves it, looks at it again after a question and just before the write, and refuses to keep the stencil when another program wrote the file meanwhile. It says so in the eight languages and offers to read the project again, to save a copy under another name or to close. 2 new tests.
- **Built against the tag v0.3.7 of EH3D-COMMON** (it was v0.3.3): every write of a project is checked once more just before the file is replaced.

## [0.1.4] - The window makes the same program as the command, and asks before a signature is removed

- **The window reads `stencil.cfg` as the command does:** with the button *Settings file...*, a `.cfg` file dropped on it or `gui --config FILE`; the same keys, ranges and refusals, the sheet the file names, the narrowest web, the ratio limits, `region_fit_percent` and the estimated time of `rapid_mm_min`. A file that is refused changes nothing, and neither it nor a table that was read can be written over.
- **The window shows the warning of the narrow webs:** the pairs of openings whose web is narrower than `min_web_mm` (0.1 mm by default), or that touch or overlap, by their numbers, in the eight languages.
- **A name that ends in `.dxf` writes a drawing from the window:** before, it wrote G-code under that name. It is the drawing `convert` writes, with the same refusals: no origin and no bed, obround openings only left out when forced, and never over a file that exists.
- 9 new tests that compare the window with the command.
- **The window writes the same program as the command:** it now has the lead-in and lead-out (0.3 mm by default, also by shape of the opening), the wait of the laser, the passes, the origin and the bed among its parameters, with the limits of the command line, and leaves out an opening repeated in the same place. Before, the window wrote no leads, no wait, one pass and had no bed limit.
- **The bed limit counts the lead-ins and the lead-outs:** `--bed` (and the bed of the window) refuses G-code whose lead-in starts or lead-out ends outside the bed, not only a point of a contour. A stencil moved to `--origin 0,0` needs room for its leads. A HP-GL plot has no leads and is checked as before.
- **The window asks before it removes a signature:** saving into a project that is signed, or whose branch `stencilcam/` is, shows what would be removed and writes nothing until it is agreed.
- 6 new tests.
- **The stencil of one side no longer takes the place of the other:** the paste layers `board.gtp` and `board.gbp` were both kept as `stencil-board.nc`, so the bottom side silently replaced the top one. When two layers would share a name, each is now kept with its whole name (`stencil+board.gtp.nc`). A file name that two layers share is no longer chosen by guess with `--layer`: the path says which.
- **Nothing is written over a project or over a file the run reads:** `convert` and the window refuse an output that ends in `.eh3d`, and `convert` one that is the settings file, the table of tools or the table of sheets.
- **The window says when keeping a stencil removed a signature** of the project.
- 4 new tests with invented projects.

## [0.1.3] - Makes stencils straight from the shared project of the suite

- **The reading and writing of the job of an `.eh3d` project are shared:** they are the module `eh3d_project::manufacturing` of EH3D-COMMON, the same for every manufacturing program; the commands, the window and the files of a project do not change.
- **The project of the suite (`.eh3d`):** `project info FILE` shows the layers of the job (the branch `manufacturing/`, a `.eh3dproj` package) and the stencils kept in the project, and `project convert FILE` turns each paste layer of the job (or the one named with `--layer`) into a stencil kept in the branch `stencilcam/` only, with a copy of the layer and a reference to the content of the job. A job that changes afterwards makes the stencils out of date (exit 2). 7 new tests with invented projects.
- **A list of sheets and the layer of the job in the window:** a table of sheets (`.csv`, dropped or opened with its button) offers its sheets in a list, a dropped `.eh3d` file opens the paste layers of its job (top and bottom are chosen from a list) and the stencil can be saved back to the project. The words are in the eight languages; no person has looked at the window yet.
- The crate `eh3d-project` of EH3D-COMMON is now used; Rust 1.89 or newer is needed.
- **A path with no point no longer stops the order of the cuts, and an artifact cannot be named `.` or `..`:** `ordered_indices` read the first point of every path and panicked on an empty one, so the program, the plot and the time of a list with an empty path all stopped (an empty path is now left out); the name of a file kept on the server could be `..` or hold a character that reverses or hides text. 33 new tests cover the order of many paths, the leads, the times, the plot, the atomic write and the server names and bytes.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.
- **Built against the released shared library:** the workflows take the tag v0.3.3 of EH3D-COMMON instead of its main branch; EH3D-GERBERVIEWER is taken at the tag v0.1.0.

## [0.1.2] - Sheets from the tool crib and DXF output

- **A sheet of the tool crib sets the stencil:** `--sheet-file SHEETS.csv --sheet NAME` takes a sheet from the table of sheets that the tool crib exports (`export-sheets-csv`): its thickness, its reduction of every opening on each side, its kerf and its two ratio limits replace those of the material. A kerf of 0 in the sheet takes the beam width of the laser given with `--crib` and `--crib-laser` (or `--kerf`), and a ratio limit of 0 gives none. The thickness and the reduction are not given twice (`--thickness` and `--shrink` are refused with a sheet), nor is the kerf when the sheet has one; `--min-aspect` and `--min-area` win over the sheet, and the sheet over the settings file. No figure of a sheet is a default of this program.
- **The table of sheets is read with the same care as the kerf:** the columns are found by their names, in any order; a file over 1 MiB or a table of more than 10,000 rows is refused; a missing column, a repeated name (in any case), a kind that is not `sheet`, a figure that is not a number or is out of its range is an error that names its row; the protection against formulas that the crib adds is taken off; and a fuzz with a fixed seed shows that a damaged table never panics.
- **The settings file can choose the sheet:** `sheet_file` and `sheet_name` in `stencil.cfg` do the same as the two options, which win over the file; `eh3d-stencilcam config` lists them as comments.
- **A reduction of every opening, in millimetres on each side:** besides the percent of the material, the profile has a reduction in millimetres that the sheet gives; an opening that it would leave with no size is an error.
- **The window shows the sheet that was chosen:** the side panel says its name, thickness, reduction and kerf in the eight languages, and the window takes the ratio limits of the sheet to say which openings will not release the paste.
- **The openings can be written as a drawing:** `convert LAYER OUT.dxf` writes the openings as the stencil has them (after the reduction, before the kerf), circles and rectangles in millimetres, in a text that is the same each time and that the reader of drawings of this program reads back as the same openings. An obround opening is refused unless `--force` leaves it out, and a file that exists is never replaced unless `--overwrite` is given (`--create`, the default, refuses it).

## [0.1.1] - Openings from straight tracks, rectangle regions and macro pads, the limits of the ratios as settings, the kerf read from the tool crib and the code 2 for a check that does not pass

- **The pictures of the README are new:** they were written again by the picture mode (`--shot`) of the published program.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`STNC-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- **Tracks along an axis, rectangles drawn as regions and macro pads that are rectangles become openings:** a track with a round pen along X or Y is an obround opening (a round one when it is a point), a region that is a rectangle and a macro pad made of one are rectangular openings; a track at an angle and a region of another shape are notes that say which one and why, the first five written one by one and the rest counted. `convert` still refuses a layer with such notes unless `--force` is given.
- **A pad with cut corners can be opened as its rectangle:** `region_fit_percent` in `stencil.cfg` and `--region-fit PERCENT` (0 to 20, 0 by default) open a region that fills at least 100 minus that percent of its enclosing rectangle, such as a pad with rounded or cut corners, as that rectangle, and say how many were changed; with 0 only an exact rectangle is an opening.
- **The ratio limits are settings:** `min_aspect` (0.5 to 10, 1.5 by default) and `min_area` (0.1 to 2, 0.66 by default) in `stencil.cfg` and `--min-aspect` and `--min-area` on the command line replace the fixed limits; a value out of its range is an error that says its line, and `eh3d-stencilcam config` prints them.
- **Each opening that will not release the paste says what would fix it:** the reason names the ratio, its limit and the thickest sheet for which that opening would meet both limits; the number is the same one the tests check on seeded random openings.
- **A check that did not pass ends with the code 2:** `check`, `check --json` and `convert` return 2 when an opening will not release the paste or the layer cannot all become openings, and 1 for a mistake in what was asked or a file that cannot be read or written, so that a script can tell them apart; the help lists the codes.
- **The kerf can come from the tool crib:** `--crib FILE.csv --crib-laser NAME` takes the kerf from the beam width of a laser tool in the CSV that the tool crib of the suite exports; the table is read with a size limit (1 MiB) and a row limit, every fault names its row, a name is found in any case, and giving `--kerf` as well is an error. The tests feed it damaged tables with a fixed seed.
- **The window shows the ratios:** the side panel lists the smallest aspect and area ratios and those of the five weakest openings, in the eight languages.

## [0.1.0] - Send stencils to the EH3D server and a server status command

- **A server mode over the client of the suite:** `stencil.cfg` takes the keys `server_address`, `server_token`, `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default), read with their ranges by `eh3d-serverclient` of EH3D-COMMON; a value out of its range, a key given twice or a space in the address is an error that says its line; the mode is off until `server_address` is set and the local work never depends on it.
- **`eh3d-stencilcam server status`:** shows the link (the token as `***`) and what the server answers at `/health`, with the refusals and the failures of the network told by their code in the language of the system (taken from `LC_ALL`, `LC_MESSAGES` or `LANG`).
- **`convert --to-server` keeps the stencil on the server:** the G-code or the HP-GL plot that `convert` writes is kept on the EH3D server as an artifact once it is written locally (one request, never repeated by the client); the option is refused before any work when `--config` has no `server_address` or `server_token`, and a refusal of the server is told after the local file was written.
- **`check --json --to-server` keeps the result of the check:** the JSON object that `check --json` prints is kept as the artifact `LAYER.check.json`; `--to-server` is refused on any other command.
- **The artifact says what it is and how it was made:** its media type follows the file (G-code, HP-GL plot, DXF drawing, JSON, text) and its parameters carry the command, the thickness of the sheet, the shrink, the speed of the cut, the top of the laser scale, the passes and the number of openings.
- **The CI and the release build take `EH3D-COMMON` at `v0.2.5`:** the sibling that is checked out is the release that has the client of the server, and the manifest lists `EH3D-COMMON` in `depends_on`.

## [0.0.9] - Narrow web warning, repeated apertures and a JSON check

- **A warning for openings whose web is too narrow:** `--min-web MM` (or `min_web_mm` in `stencil.cfg`, from 0 to 5 mm, 0.1 by default, 0 for no warning) warns, in `check` and in `convert`, of two openings whose web (the sheet that stays between them, measured between their circles when both are round and between their enclosing rectangles otherwise) is narrower, and of openings that touch or overlap; the warning never stops `convert`. The pairs are found with a sweep along X and the tests compare it with the comparison of every pair on a pseudo-random board.
- **An opening that repeats another one is cut once:** two openings of the same form, size and place (to within a thousandth of a millimetre) are one hole, so the second is left out with a note on the standard error instead of burning the edge of the first by cutting it twice; the first of the layer keeps its place and the number of passes is not affected.
- **`check` tells the paste the openings hold:** it prints how many openings there are of each form and the paste they hold, in microlitres (the area of each opening as it is cut times the thickness of the sheet), to choose how much paste to load.
- **`check --json` prints the result as one JSON object:** the number of openings by form, the paste, the smallest ratios (`null` with no openings), the openings that will not release the paste, the narrow webs and how many repeated openings were left out, for other programs to read; the exit code is the same as without it and `--json` on `convert` is refused.
- **The CI and the release build take the shared libraries at their newest releases:** the pins of the sibling repositories in the workflows are raised to the releases the program now needs, so that the build and the binaries of a release use them.

## [0.0.8] - Origin and bed options, drawings in any DXF unit and a simulated laser

- **The README says the maturity of the manifest:** the badge and the Maturity row of the eight READMEs read functional, as the manifest does, and the check of the status lights now fails when they differ.
- **`--origin X,Y` and `--bed WIDTH,HEIGHT` place the stencil on the sheet:** `--origin` moves the lower-left corner of the openings to X,Y (a board drawn far from zero or in negative coordinates no longer travels outside the machine) and `--bed` refuses to write when a point of a contour falls outside the bed; the leads are not counted.
- **A circle whose centre cannot be read is left out, and the speed range is one:** a DXF circle with a centre written with a decimal comma, overflowing or cut short used to be placed at X=0 or Y=0 without a word; it is now left out with a note, like a polyline with an unreadable corner. The speed of the cut accepted by the settings and the command line is now the same range the generator accepts (1 to 30000 mm/min); before, a value above 30000 passed the settings and failed later with another message. Tested with unreadable centres and with 30000 and 30001.
- **A drawing in mils, microns or any other unit of the DXF table is read in its true size:** the unit of the drawing was taken as millimetres for every code except inches, feet, centimetres and metres, so a pad of 60 mil became an opening of 60 mm. The whole table (from micro-inches to hectometres) is now known, and a code that is not in it is a note, which stops `convert` unless `--force` is given. Tested with mils, microns, decimetres, the two millimetre codes and an unknown code.

- **A simulated laser (`sim`):** a twin of the controller that reads the G-code this program writes (position, laser on or off, feed, cuts with the laser off, rapid moves with the laser on), a link that loses and damages lines by chance from a seed, a sender that resends a line, makes the safe stop when it gives up and resumes the job from the start of the cut that was under way. Eight new tests (185 in all) run the job over a perfect link, over 30 seeded lossy links, and over a link that dies at every line of the job followed by the resume. It has only run on a computer: no controller or laser has read this G-code.

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The pins follow the new releases:** the CI and the release build take `EH3D-COMMON` at `v0.2.1` and `EH3D-CORE-LIBS` at `v0.0.9`, and the manifest asks for `min_common` 0.2.1. The picture of the window in the README is taken again with the program of today.

## [0.0.7] - DXF input, lead-in by form and speed, passes and laser scale settings

- **Fuzz tests with a fixed seed:** every cut of the example drawing and 500 damaged copies of it, damaged layers and numbers that are huge or not numbers are read without a panic; an entity whose size or place overflows is left out with a note.

- **A drawing (DXF) as input:** a file ending in `.dxf` is read by `eh3d_stencilcam::dxf_in` (circles become round openings, closed rectangles with their sides along the axes rectangular ones, the unit of the drawing is read, any other entity is a note and `convert` refuses to write unless `--force` is given).
- **The speed, the laser scale and the passes are settings:** `feed_mm_min` (600), `smax` (1000) and `passes` (1, up to 10; all the contours are cut once before the next pass) in `stencil.cfg`, and `--feed`, `--smax` and `--passes` on the command line, which win over the file; a value out of its range is refused with the name of the option.

- A screenshot of the window in the README, taken with the published program: the example paste layer with the cutting path and the opening that will not release the paste.
- **The G-code and the HP-GL file are written through a temporary file:** the command line (`convert`) and the window write the program to a file beside the real one and rename it over the real one (`output::write_atomic`), so that a cut or a full disk leaves the old file whole and never a program that stops in the middle of a cut. A failure removes the temporary file and is reported with the code `file_unwritable` and the name of the file. Tests in `tests/atomic_write.rs` and `window.rs`.
- **Lead-in and lead-out by form of the opening:** a round opening and a rectangular one can have their own leads, with `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm` and `lead_out_rect_mm` in `stencil.cfg` or `--lead-in-round`, `--lead-out-round`, `--lead-in-rect` and `--lead-out-rect` (0 to 5 mm; the option wins over the file). A length that is not given is the general `lead_in_mm` / `lead_out_mm` (or `--lead-in` / `--lead-out`), so a configuration without the new keys writes the same program as before, and an obround opening always uses the general ones. The estimate of the time (`--rapid`) counts the lead of each form. A bad value is an error that names its key and line or its option; `examples/stencil.cfg` shows the four keys as comments and is the same file as `eh3d-stencilcam config`. In the library, `gcode_with_form_leads` and `estimate_time_with_forms` take a `FormLeads` and the form of each path (`forms`, `ordered_indices`); `gcode_with_leads` and `estimate_time` are unchanged. The rules and worked values are in `docs/leads-by-form.md`.

## [0.0.6] - Estimated time of the job, lead-in and lead-out of the cut and the picture mode

- **An estimate of the time of the job:** with `--rapid MM_MIN` (or `rapid_mm_min` in `stencil.cfg`, from 100 to 100000 mm/min, 0 by default: no estimate and the output is the one it always was) `convert` prints the estimated time of the G-code job after the file is written: the cutting at the feed (leads included), the wait after each `M3` and the moves with the laser off from the origin along the order of the cuts. The acceleration of the machine is not counted. The library has `estimate_time` and `duration_text`; the tests use rectangles worked out by hand, the range of the setting and the command line (a plotter file has no estimate). `examples/stencil.cfg` carries the new key and is the same file as `eh3d-stencilcam config`.
- **A straight lead-in and lead-out on every cut:** each contour of the G-code can be entered along a straight line tangent to its first segment and left along the prolongation of its last one (`gcode_with_leads`; 0.3 mm each by default, from 0 to 5). The laser is off while the head travels to the start of the lead-in, is switched on there (after the `--laser-wait` wait, if any) and is switched off at the end of the lead-out. The outlines are convex and counter-clockwise, so both leads lie outside the opening, on the sheet that is kept. With 0 the program is exactly the one written before, and HP-GL has no leads.
- **A settings file, `stencil.cfg`:** the strict keys `lead_in_mm`, `lead_out_mm` and `laser_wait_s` (comments with `#`; an unknown key, a key given twice or a value out of its range is an error with the number of the line), read with `--config FILE` and printed with their defaults by `eh3d-stencilcam config` (`examples/stencil.cfg`); the new options `--lead-in MM` and `--lead-out MM` and the existing `--laser-wait` win over the file.
- **A picture mode for the window:** `--shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1180x760 by default), with `--theme forge|dark|light`, `--lang CODE` and the files of `--open FILE`, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window keeps no settings in this mode, the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments, and a build without the window says so. The arguments are read by plain code with its tests.

## [0.0.5] - The window of the stencil program, a laser wait before the cut and the Windows icon

- **Binaries for every system:** `release-binaries.yml` builds the program with its window for Windows (64 and 32 bits), Linux and macOS (Apple silicon and Intel), packs each one with the licence, the readme, the icon and the examples, writes `SHA256SUMS` and a build manifest, attests their provenance, verifies the artifact as a stranger would, prepares a draft release only after the owner approves it (a dry run is the default) and opens an issue `build-failed` when anything does not finish.
- **The dependencies on the shared readers name the version that has what is used:** the G-code crate (and for ISOCAM the Excellon one) is required from 0.0.7, the version that brought the way of writing a number, the header of a program and the units given by the caller.
- **A wait after the laser is switched on:** `--laser-wait SECONDS` writes a `G4` wait after each `M3` (0 by default: none; at most 60), so that the laser is at its power before the head moves.
- **The G-code is read back in the tests:** the cuts, with and without the wait, and the file of the command line are read with the reader of the suite and walked the way the strict mode of the G-code debugger walks them; there is no warning and no cut with the laser off. The header of the command line is compared with the expected text.
- **The Windows executable carries the icon of the program:** the file shows it in the explorer and the taskbar, together with the name, the description and the version, embedded by `build.rs`; other systems are not affected.
- **A window:** built with `--features gui`, `eh3d-stencilcam` with no arguments (or with a single layer file, or `gui [LAYER]`) opens a window in the look of the other programs of the suite (amber on charcoal, the icon of the program). A paste layer is opened from the list of files of the window or dropped on it; the pads and the cutting paths are drawn with zoom (wheel) and pan (drag), and the openings that will not release the paste are in red; the material, thickness, shrink, corner radius, kerf, feed and laser power can be edited; the stencil of the bottom side can be mirrored; a box allows writing although there are problems; and the stencil is exported as laser G-code or HP-GL by the name of the file. The command line works as before, and a build without the feature is only a command line.
- **The window speaks the eight languages:** English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal, chosen from the system and changeable in the window.
- **The logic of the window needs no screen:** `window` (layer, material, parameters, cuts, export, status), `viewport` (zoom and pan), `browse` (the list of files) and `lang` (the words) are plain code with their own tests; `gui` only draws them.
- **The G-code starts with the standard header:** the generator and its version, the units, the layer with its SHA-256 and the tools, and a number that is not finite is refused instead of written.
- **A rectangle with sharp corners has no repeated points:** the laser no longer stops at a corner for nothing.
- **The order of the cuts is found with a grid:** a hundred thousand openings are ordered in moments and the order is the same as before.
- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **The layer is not overwritten:** `convert` refuses an output file that is the layer itself.
- **Limited reading and arc tolerance:** the layer is refused by its size before it is read into memory (the message comes in the eight languages) and `--arc-tolerance` sets how closely arcs are followed.
- **A hidden error still blocks:** `--hide` keeps a notice off the screen but an error of the reader that is hidden still counts, so the stencil of a damaged layer needs `--force`.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.
- **More tests:** the materials and the limits of their profiles, the reading of a layer with its size limit and its hidden notices, and the G-code and the HP-GL of the cuts.

## [0.0.4] - CI hardening and shared validator

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **More tests:** the ratios of an opening at their exact limits, the outlines of rectangles, circles and obrounds (size, direction and area), the walk of the paths, the laser being off while it travels, the numbers of the G-code and HP-GL, and every error of the command line, with nothing written after an error.

## [0.0.3] - Openings from the Gerber viewer conversion
- **The CI builds against the tag of each sibling:** the sibling repositories are read from `depends_on` of the manifest (the ones they need in turn included) and checked out at the tag the repository is built from, so a build does not move when a sibling changes; a separate job, `Siblings at main`, builds against the main branch of every sibling to show a break before the sibling is tagged and does not hold a merge.

- **The layer is read from its bytes:** `--max-bytes N` refuses a file over the limit before it is looked at (256 MiB by default), and text that is not UTF-8 is read as Latin-1 with a warning, as the readers of the suite do.
- **The notices of the reader are shown by their stable code:** each warning and error is printed with its code, `--hide CODE[,CODE]` leaves out the notices of those codes (a misspelt code is an error), and an error of the reader counts as a part of the layer that was lost, so `convert` refuses it unless `--force` is given.
- **The openings come from the conversion of apertures of EH3D-GERBERVIEWER** instead of a copy of it (a dependency by path on the sibling repository): the duplicated code is gone. A polygon pad is now cut as a circle, with a note, and is refused without `--force`; before it was left out.
- **One shared helper for the command-line arguments** (`src/cli_args.rs`: flag, switch, num and a strict finish), the same file in every small utility of the suite; the copies this program had behaved the same, so nothing changes for a person.
- **Tests that run what the README and the scripts promise:** the sample of `run.sh`, `run.bat` and the README is the same command, and it is run on the files of `examples/`.
- **The banner of the README** shows the role and the technologies of this program (it showed the text of the shared library).

## [0.0.2] - A strict command line and a refusal of an incomplete stencil

- **Each dependency on a sibling repository by path says the version it needs** (`version = ">=0.0.1", path = "../EH3D-..."`), so Cargo stops at once when the sibling next to this one is older than the program expects.
- **Strict command line:** an option that is written wrong (`--powr`) or a word too many is an error that names it; before, it was ignored and the output was made with the default values.
- **`convert` refuses an incomplete stencil:** when the layer has pads, tracks or regions that cannot become openings (polygons, macros, regions) the file is not written unless `--force` is given.

## [0.0.1] - Solder paste stencils from the paste layer: openings, ratio checks and cutting paths

- **The openings:** the pads of the paste layer in millimetres, shrunk by the percentage of the material, with the cut line reduced by the kerf of the laser; a stencil for the bottom side can be mirrored.
- **The ratios:** the aspect ratio and the area ratio decide whether the paste leaves each opening; an opening that fails is reported and `convert` does not write unless `--force` is given.
- **The paths:** rounded rectangles, circles and obrounds in a nearest-first order, as G-code for a laser or HP-GL for a plotter, with profiles for Mylar, Kapton and steel.
- **The command line** `eh3d-stencilcam` with `convert` and `check`, and a sample paste layer.
- **13 tests** run on a computer, with damaged input.

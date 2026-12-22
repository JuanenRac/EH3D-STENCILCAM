# Threat model - EH3D-STENCILCAM

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Nothing here has been tried on a real laser: no stencil has been cut with the output, and the checks run on text, on the files of the repository, on the simulator in `src/sim.rs` and on bytes in memory.

## What is protected

* The person at the machine and the machine: a laser program that fires while travelling, leaves the bed, or cuts a stencil whose openings are not the ones of the layer.
* The stencil: an incomplete or wrong stencil is not written silently. A layer that was read only in part, an opening that will not release the paste, an opening that the kerf would eat, and a layer with parts that cannot become openings are refused.
* The files of the person: a result is never written over the layer it was made from, nor over a project, and a failed write leaves the old program whole.
* The memory and the time of the computer: a hostile file must not make the program allocate without end.

## What is not trusted

* Every paste layer (Gerber), DXF drawing, CSV crib and table of sheets, whoever made it. They are data, size-limited and parsed with errors, never executed.
* The settings file (`stencil.cfg`): every key is checked against its range.
* The answers of the EH3D server: a missing or odd answer is a failure.

## Entry points

1. **The layer.** Read through the reader of EH3D-CORE-LIBS with a size limit (`--max-bytes`, the limit of the reader by default, 256 MiB). When the reader doubts that the layer is whole or in these units, `convert` refuses to write unless `--force` is given (`src/main.rs`). A layer with pads, tracks or regions that cannot become openings is written only with `--force`, and the reason of each is told (`src/openings.rs`, at most five reasons are listed).
2. **The DXF drawing.** At most 200 000 entities are read; a drawing past it is refused (`src/dxf_in.rs`). Circles and rectangles along the axes become openings; any other entity is a note, and `convert` refuses to write unless `--force` is given. The unit of the drawing is read from `$INSUNITS`; a code that is not in the table is a note, and the drawing is then taken to be in millimetres.
3. **The tables.** The crib and the table of sheets are refused above 1 MiB before they are read and above 10 000 rows, and every fault names its row (`src/crib.rs`); a sheet has bounded thickness, reduction, kerf and ratio (`MAX_SHEET_*`).
4. **The openings.** A polygon has at most 20 000 corners (`src/polygon.rs`); the union of openings is bounded in parts and corners (`src/unite.rs`). A region with a hole and an outline that is too long are told and not cut.
5. **The checks of the paste.** The aspect ratio and the area ratio of every opening are measured against limits with fixed ranges (`src/openings.rs`); `convert` refuses to write while an opening will not release the paste unless `--force` is given, and an opening the kerf would eat is refused with `--force` too. A program with no opening is never written.
6. **The program for the laser.** The laser is off while travelling, a wait follows the switching on, the leads and the number of passes are bounded (`MAX_LEAD_MM`, `MAX_PASSES`, `MAX_LASER_WAIT_S`), and `SMAX` has a range (`src/config.rs`, `src/output.rs`). When a bed is given (`--bed`, or in the window), the head, leads included, may not leave it, and the command refuses with the point that does (`outside_bed_with_leads`, called from `src/main.rs` and `src/window.rs`). This check is not made when no bed is given.
7. **The output file.** `write_atomic` (`src/output.rs`) writes the program to a temporary file beside the target and renames it over, and removes the temporary file when anything fails; the drawing of the openings goes to a file that does not exist (`create_new`, `--overwrite` to replace it) in `src/dxf_out.rs`. The command line refuses an output that is the layer or another input of the run, and refuses to write over a `.eh3d` project (`src/main.rs`).
8. **The project (`.eh3d`).** A stencil made for a layer is kept in the project only when no other program saved it since it was read (`save_stencil_since` in `src/eh3dfile.rs`); stencils made from an older job are reported as out of date.
9. **The link to the EH3D server.** Off until `server_address` is set; it uses the client of EH3D-COMMON (ranges for the timeout, the retries and the size of an answer). The token is never printed. One artifact is at most 8 MiB (`src/server.rs`).

## Controls that stand

* Fail closed: what cannot be read whole or cut well is a refusal; `--force` is the only way past a refusal that can be passed, and it is said on the screen.
* The ranges of the settings and the limits of the files are constants or checked keys.
* Damaged drawings and layers with a fixed seed are read without a panic and every opening that comes out is finite (`tests/fuzz.rs`); the write of a program is tested to leave no half file and no temporary file (`tests/atomic_write.rs`); a collection of private sample files can be run against the readers without printing their names or content (`tests/private_corpus.rs`).

## What is left open

* **The bed is optional.** Without `--bed` nothing keeps the head inside a bed; the person has to give it. A program that passes the checks is not a safe one: laser power, ventilation and eye protection are the person's to settle, and the program does not know the limits of a machine.
* **The temporary file of `write_atomic` has a fixed name** (the target with `.tmp`) and is written with `std::fs::write`. A file or a link of that name that someone else placed beside the target would be written through. The same-file check compares canonical names only when both paths exist. This matters only where another person can write in the folder of the output.
* **No stencil has been cut** with this output, so no profile (Mylar, Kapton, steel), kerf, ratio limit or lead has been confirmed on a laser; the files have only been read back by the readers of the suite.
* **The unit of a drawing** is what the drawing says. A drawing that declares the wrong unit, or none, is cut at that scale; the openings are shown before they are written, but nothing compares them with the real board.
* **Polygon openings** have sharp corners and the web between them and another opening is not measured.
* **Time.** The limits bound memory and the number of items, but no clock stops a job that takes long.
* **The readers live in other repositories** (EH3D-CORE-LIBS, EH3D-GERBERVIEWER, EH3D-COMMON); a flaw there is not changed from here.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the window as drawn on a screen and the server routes beyond the calls the program makes.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the settings file or the machine: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number and a wrong click.

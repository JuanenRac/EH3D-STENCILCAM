# EH3D-STENCILCAM: requirements

This register is the single source of the state of each capability: `STATUS.md` and the README files cite it and never state a state that it does not. A state is one of `planned`, `prototype`, `implemented` and `validated`. `validated` means that a person has run the capability on a real machine and the evidence of the manifest says `bench` or `field`; nothing here is validated, because no stencil has been cut with these files and nothing of this program has run on a real laser.

The register has 68 requirements: 61 implemented, 5 prototype, 2 planned and 0 validated. By progress: 61 done, 5 partial, 0 pending and 2 blocked. High coverage is not proof of correctness, so each row says how it is checked: the test that names it, and what it shows.

## How to read the register

* **ID:** `STNC-NNN`, never reused and never renumbered; a new capability takes the next number.
* **State:** `implemented` is code that is complete and tested on a computer, `prototype` is part of the capability, `planned` is not written.
* **Progress:** `done`, `partial`, `pending` (can be written without hardware) or `blocked` (waits for hardware or for another program of the suite).
* **Evidence:** `simulator` when the test runs against a simulated laser machine and link or a server in memory, `host-test` when it checks a calculation, a reader or a screen-less piece, `none` when nothing is written yet.
* **Test:** the acceptance criterion: `file::name` is the test `name` of `tests/file.rs` (`src/file::name` is a test inside `src/file.rs`), which must exist. For a capability that is not written the cell says `planned:` and the name of the test that will show it; the day that test exists, the row must change.
* **Limits:** what is not done or not proven; a row that is `partial` or `blocked` always says it.

The check is `tests/reqs.rs`: it reads this table, finds each test and fails when a state, a test or a count does not agree.

## Openings

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-001 | The pads of the paste layer become openings in millimetres whatever the units of the file. | implemented | done | host-test | `stencil::the_pads_of_the_paste_layer_become_openings_in_millimetres` | - |
| STNC-002 | The opening is shrunk by the percentage of the material and then the kerf is taken off the cut line. | implemented | done | host-test | `stencil::the_opening_is_shrunk_and_then_the_kerf_is_taken_off_the_cut_line` | - |
| STNC-003 | An opening that disappears is an error and a bad profile too. | implemented | done | host-test | `stencil::an_opening_that_disappears_is_an_error_and_a_bad_profile_too` | - |
| STNC-004 | The aspect and area ratios decide whether the paste comes out. | implemented | done | host-test | `stencil::the_ratios_decide_if_the_paste_comes_out` | - |
| STNC-005 | Mirroring flips the layer about its middle for the bottom side. | implemented | done | host-test | `stencil::mirroring_flips_the_layer_about_its_middle` | - |
| STNC-006 | A layer with pads that cannot be opened is not written unless forced. | implemented | done | host-test | `cli::a_layer_with_pads_that_cannot_be_opened_is_not_written_unless_forced` | A track at an angle and a region that is not a rectangle are openings along their outline; with `polygon_openings = no` they are notes with their reason. |
| STNC-007 | `convert` writes nothing when an opening will not release the paste unless forced, and never when the kerf eats an opening. | implemented | done | host-test | `cli::convert_writes_nothing_when_the_kerf_eats_an_opening_even_with_force` | - |
| STNC-008 | A circle and a closed rectangle of a DXF drawing become a round and a rectangular opening. | implemented | done | host-test | `dxf::a_circle_is_a_round_opening_and_a_closed_rectangle_a_rectangular_one` | - |
| STNC-009 | The second of two equal openings is left out and the first keeps its place. | implemented | done | host-test | `webs::the_second_of_two_equal_openings_is_left_out_and_the_first_keeps_its_place` | - |
| STNC-010 | The gap of two openings is measured between their circles or their nearest sides. | implemented | done | host-test | `webs::the_gap_of_two_round_openings_is_measured_between_their_circles` | - |
| STNC-011 | The profile of every material is valid and they differ. | implemented | done | host-test | `more::the_starting_profile_of_every_material_is_valid_and_they_differ` | The profiles are starting points that were not measured. |

## The file for the laser

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-012 | The extension of the output chooses HP-GL or G-code whatever its case. | implemented | done | host-test | `cli::the_extension_of_the_output_chooses_hpgl_or_gcode_whatever_its_case` | - |
| STNC-013 | Two runs write the same bytes. | implemented | done | host-test | `cli::two_runs_write_the_same_bytes_and_mirroring_flips_the_x_of_the_cuts` | - |
| STNC-014 | A file is replaced whole and no temporary file is left, also when the place cannot be written. | implemented | done | host-test | `atomic_write::a_file_is_replaced_whole_and_no_temporary_file_is_left` | - |
| STNC-015 | The G-code starts with the standard header and has no cut with the laser off. | implemented | done | host-test | `generated_gcode::the_command_line_writes_the_header_first_and_the_program_has_no_alert` | Read back with the checker of the suite, not run on a laser. |
| STNC-016 | The laser is switched on at the start of the lead-in and waits there. | implemented | done | host-test | `leads::the_laser_is_switched_on_at_the_start_of_the_lead_in_and_waits_there` | - |
| STNC-017 | A rectangle and a circle have their leads inside the opening. | implemented | done | host-test | `leads::a_circle_has_its_leads_inside_it` | - |
| STNC-018 | Each form gets its own leads and the same leads for every form write the program of before. | implemented | done | host-test | `lead_forms::each_path_gets_the_leads_of_its_form` | - |
| STNC-019 | The lower-left corner goes to the origin and a point outside the bed is found. | implemented | done | host-test | `placement::a_point_outside_the_bed_is_found` | - |
| STNC-020 | The time of the cut is estimated only when a rapid speed is given and the file is G-code. | implemented | done | host-test | `estimate::convert_prints_the_estimate_only_when_a_rapid_speed_is_given_and_the_file_is_gcode` | An estimate from the speeds, not measured. |
| STNC-021 | A twin of the laser link runs the job with the laser off at the end, also on a lossy line, and gives up when it is never answered. | prototype | partial | simulator | `src/sim::a_lossy_link_with_resends_still_finishes_the_job_and_the_same_seed_repeats_exactly` | A model made for the tests, not a real laser. |

## Reading and robustness

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-022 | A Latin-1 file is read and the notice carries its code; a file over the limit is refused before it is read. | implemented | done | host-test | `reading::a_file_over_the_limit_is_refused_before_it_is_read` | - |
| STNC-023 | A notice is hidden by its code, and a misspelt code is an error. | implemented | done | host-test | `reading::a_misspelt_code_is_an_error_because_it_would_hide_nothing` | - |
| STNC-024 | An option written wrong or a word too many is an error that names it. | implemented | done | host-test | `strict::an_option_written_wrong_is_an_error_that_names_it` | - |
| STNC-025 | Damaged layers and huge numbers never make an opening or panic. | implemented | done | host-test | `fuzz::damaged_layers_are_read_without_a_panic` | Seeded generation, not a continuous fuzzer. |
| STNC-026 | The numbers of the command line are checked before anything is written. | implemented | done | host-test | `cli::the_numbers_of_the_command_line_are_checked_before_anything_is_written` | - |

## Server and window

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-027 | Nothing is sent to the server without an address and a token. | implemented | done | host-test | `src/server::nothing_is_sent_without_a_server_or_a_token` | - |
| STNC-028 | The window makes the openings and the paths when a layer is opened and refuses a value outside the limits. | prototype | partial | host-test | `src/window::opening_a_layer_makes_the_openings_and_the_paths` | The logic is tested without a screen; no person has looked at the drawing. |
| STNC-029 | Every sentence of the window has a text in each of the eight languages. | implemented | done | host-test | `src/lang::every_sentence_has_a_text_in_each_of_the_eight_languages` | - |

## Shapes, limits, the crib and what is not written yet

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-030 | A macro pad that is a rectangle, a rectangle drawn as a region and a track along an axis of the paste layer become openings. | implemented | done | host-test | `shape_open::a_macro_pad_becomes_an_opening` | A polygon pad is still cut as a circle with a note; a track at an angle or a region of another shape is cut along its outline (`polygon_openings`). |
| STNC-031 | The sheet of the stencil material is read from the table of sheets that the tool crib exports, and its thickness, its reduction of the openings, its kerf and its ratio limits replace those of the material. | implemented | done | host-test | `sheets::the_options_take_the_thickness_the_reduction_and_the_kerf_of_the_sheet` | The two programs were never run together; the table is the one the crib program writes. The corner radius still comes from the material, and no figure of a sheet is a default of this program. |
| STNC-032 | The window shows the smallest ratios and the ratios of the weakest openings. | prototype | partial | host-test | `src/window::the_window_shows_the_ratios_of_each_opening` | The sentences are tested without a screen; no person has looked at how they are drawn. |
| STNC-033 | A stencil is cut with the output and paste is printed with it. | planned | blocked | none | `planned:real_laser::a_stencil_cut_with_the_output_prints_paste` | Needs a laser, a sheet and a person. |
| STNC-034 | The window is looked at on a screen and matches the picture the program takes of itself. | planned | blocked | none | `planned:window_screen::the_window_matches_the_reference_picture` | Needs a person at a screen. |
| STNC-035 | The limits of the aspect ratio and of the area ratio are the settings `min_aspect` and `min_area`, and options, with their ranges. | implemented | done | host-test | `ratio_limits::the_limits_are_read_from_the_file_with_their_ranges_and_written_back_by_the_default_file` | - |
| STNC-036 | An opening that will not release the paste is told with its ratio, its limit and the thickest sheet for which it would do. | implemented | done | host-test | `ratio_limits::the_thickest_sheet_that_does_for_an_opening_meets_both_limits_and_a_thicker_one_does_not` | - |
| STNC-037 | A check that did not pass ends with the code 1 and a mistake in what was asked with the code 2. | implemented | done | host-test | `ratio_limits::a_check_that_did_not_pass_ends_with_code_one_and_the_limits_can_be_moved` | A `check` with a part of the layer that could not be looked at is inconclusive and ends with 1 (`cli::a_check_with_a_part_that_could_not_be_looked_at_is_inconclusive`). |
| STNC-038 | The kerf is taken from a laser tool of the CSV that the tool crib exports, read with limits, and never from two places. | implemented | done | host-test | `crib_kerf::the_kerf_is_the_beam_width_of_the_laser_that_is_named` | The two programs were never run together; the table is the one the crib program writes. |
| STNC-039 | A region that nearly fills its rectangle is opened as that rectangle only when `region_fit_percent` allows it, and the change is told. | implemented | done | host-test | `shape_open::a_pad_with_cut_corners_needs_the_fit_and_is_then_reported_apart` | The corners are not given back: the opening is the enclosing rectangle. |
| STNC-040 | The sheets are read from the table by the names of their columns, in any order, with the protection against formulas taken off, and a sheet is found in any case. | implemented | done | host-test | `sheets::the_sheets_are_read_by_the_names_of_their_columns_in_any_order` | - |
| STNC-041 | A table of sheets with a missing column, a repeated name, a figure out of its range or too many rows is refused with its row, and a file over the size limit is refused before it is read. | implemented | done | host-test | `sheets::every_fault_of_a_table_of_sheets_is_an_error_that_says_its_row` | - |
| STNC-042 | A damaged table of sheets, read with a fixed seed, never panics and every sheet that comes out is in range. | implemented | done | host-test | `sheets::a_damaged_table_of_sheets_is_read_without_a_panic_and_every_sheet_that_comes_out_is_in_range` | Seeded generation, not a continuous fuzzer. |
| STNC-043 | A limit of 0 in a sheet gives none, the command line wins over the sheet and the sheet over the settings file, and a figure this program does not take is an error that names the sheet. | implemented | done | host-test | `sheets::the_command_line_wins_over_the_sheet_and_the_sheet_over_the_settings_file` | - |
| STNC-044 | The settings file chooses the sheet with `sheet_file` and `sheet_name`, the options win over it, and a bad line says its number. | implemented | done | host-test | `sheets::the_settings_file_chooses_the_sheet_with_two_keys_and_a_bad_line_says_its_number` | - |
| STNC-045 | The window shows the sheet that was chosen, in the eight languages, and takes its figures and its ratio limits. | prototype | partial | host-test | `sheets::the_window_shows_the_sheet_that_was_chosen_in_the_language_of_the_person` | The logic is tested without a screen; no person has looked at it. |
| STNC-046 | The openings are written as a drawing of circles and rectangles in millimetres that reads back as the same openings, with the same text each time. | implemented | done | host-test | `dxf_out::the_drawing_of_circles_and_rectangles_reads_back_as_the_same_openings` | An obround opening is refused (or left out with `--force`); the drawing was read back by this program only and no CAD program has opened it. |
| STNC-047 | A drawing is never written over a file that exists unless `--overwrite` is given. | implemented | done | host-test | `dxf_out::convert_to_a_dxf_draws_the_reduced_openings_and_never_replaces_a_file_unless_asked` | - |

## The project of the suite

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-048 | The paste layers are read from the job of a `.eh3d` project, chosen by path or file name, and a job without one is refused. | implemented | done | host-test | `project::the_paste_layers_are_chosen_by_path_or_name_and_name_their_stencils` | Invented projects; no project of a real board. |
| STNC-049 | Each stencil is kept in the branch `stencilcam/` only, and a refused conversion leaves the project as it was. | implemented | done | host-test | `project::convert_keeps_a_stencil_for_each_paste_layer_in_its_own_branch_only` | - |
| STNC-050 | A job that changes makes the stencils out of date, and one layer made again keeps the others only while the job is the same. | implemented | done | host-test | `project::one_layer_converted_again_keeps_the_stencils_of_the_others_while_the_job_is_the_same` | - |
| STNC-051 | The window opens the paste layers of a project, saves their stencils and offers the sheets of a table in a list. | prototype | partial | host-test | `project::the_window_opens_the_paste_layers_of_a_project_and_saves_their_stencils` | The logic is tested without a screen; no person has looked at the window. |
| STNC-052 | The window writes the program the command writes with the same leads, wait of the laser, passes, origin and bed, and both count the leads in the limit of the bed. | implemented | done | host-test | `window_program::the_window_writes_the_program_of_the_command_with_every_value_of_the_cut` | - |
| STNC-053 | The window asks before a write that would remove a signature of the project and writes nothing unless it is agreed. | implemented | done | host-test | `project::the_window_says_when_keeping_a_stencil_removed_the_signature_of_the_project` | - |
| STNC-054 | The window reads the settings file as the command does, with the sheet it names, and writes the same program with it; a refused file changes nothing. | implemented | done | host-test | `window_config::the_window_writes_what_the_command_writes_with_the_same_settings_file` | The window itself is not driven by a test. |
| STNC-055 | The window warns of the same narrow webs as the command. | implemented | done | host-test | `window_config::the_window_warns_of_the_narrow_webs_the_command_warns_of` | The window itself is not driven by a test. |
| STNC-056 | A name that ends in `.dxf` gets from the window the drawing of the command, never over a file that exists. | implemented | done | host-test | `window_config::a_name_that_ends_in_dxf_gets_the_drawing_of_the_command` | The window itself is not driven by a test. |

## Reader notices

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-057 | A layer the reader cannot vouch for (two units, a word written twice) is not written, and the command and the window show the code. | implemented | done | host-test | `reading::a_layer_the_reader_cannot_vouch_for_is_not_written_and_says_the_code` | The window shows the first 20 lines and is not looked at on a screen. |
| STNC-058 | The openings are made from the layer as its file composes it (step and repeat, clear polarity, block apertures, holes), and what cannot be composed or opened is said and not written. | implemented | done | host-test | `shape_open::a_clear_shape_takes_paste_away_before_the_openings_are_made` | Tried on synthetic layers only; no stencil has been cut. |
| STNC-059 | The shapes of one flash of a macro are joined into one opening before it is reduced and the kerf is taken; shapes apart and separate flashes are not joined, and a join that cannot be opened safely is said and not written. | implemented | done | host-test | `unite::the_cut_of_a_joined_pad_has_the_area_and_the_outline_of_the_theory` | Tried on synthetic layers only; a general outline and a rounded pad at an angle are notes. |
| STNC-060 | The window shows a warning when the layer may be cut short or in other units, and when its file says it is not a paste layer. | implemented | done | host-test | `src/window::a_layer_that_may_be_cut_short_shows_a_warning_in_every_language` | Tried on synthetic files only; the window has not been looked at on a screen. |
| STNC-061 | `convert` and the window refuse a layer that the reader doubts (it may be cut short or be in other units) unless `--force` is given or the box to write anyway is ticked, and say so in the eight languages. | implemented | done | host-test | `cli::convert_writes_nothing_for_a_layer_that_may_be_cut_short_unless_forced` | Tried on synthetic layers only; the window has not been looked at on a screen. |
| STNC-062 | A region that is not a rectangle and a track at an angle are cut along their outline when `polygon_openings` is on (on by default; `--no-polygons` or `polygon_openings = no` turns it off), shrunk, offset and closed like every other opening, with their ratios of the paste measured by their area and edge, shown and cut in the window and written to G-code, HP-GL and a drawing. | implemented | done | host-test | `polygon::the_cut_line_is_shrunk_offset_and_closed` | Sharp corners. Tried on synthetic layers only, and no laser has cut one. |

## Apertures, panel and comparison

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| STNC-063 | An extra reduction by form and the split of a large rectangle into panes with a web between them change what is cut, are off by default and are read by the command and by the window from the same settings. | implemented | done | host-test | `layout::a_large_rectangle_is_split_into_panes_with_the_web_between_them` | The panes have sharp corners; no paste has been printed with them; the window has not been looked at on a screen. |
| STNC-064 | A board is repeated as a panel of columns and rows with a pitch, before the turn for the bottom side; a panel without its pitch or past the limits is refused. | implemented | done | host-test | `layout::a_panel_repeats_the_board_row_by_row_and_needs_its_pitch` | Turned boards are STNC-066; the panel is not read from a panel drawing. |
| STNC-065 | `compare` says which pads of the paste layer have no opening in a drawing, which openings are on no pad or past their pad, and the open part of the area, and does not pass when the places do not agree. | implemented | done | host-test | `layout::a_panel_with_panes_is_drawn_and_compares_with_its_paste_layer` | A pad and a polygon are compared by the box that holds them; drawings of this program only have been read. |
| STNC-066 | The boards of a panel, all or every second column, row or board, are turned by 90, 180 or 270 degrees about the middle of their openings or a point given; off by default. | implemented | done | host-test | `panel_turn::every_second_board_is_turned_about_the_point_given` | Quarter and half turns only. No panel made this way has been cut or printed. |
| STNC-067 | The web between a polygon and an opening or another polygon is measured between their outlines and warned about when narrower than `min_web_mm`. | implemented | done | host-test | `panel_turn::the_web_of_a_polygon_is_measured_between_outlines` | A rectangle with rounded corners is measured with sharp ones, so its web reads a little narrow. It only warns. |
| STNC-068 | The window has a field for each value of the layout and reads it as the settings file does. | implemented | done | host-test | `panel_turn::the_window_reads_the_layout_from_its_fields` | The fields have not been looked at on a screen. |

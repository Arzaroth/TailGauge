# DEC-20261218-9bb095 The TUI is a subcommand, gathering in-process

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author, and the register does not name who chose it. Its layout follows tsui.

**When** 2026-09-16

**What** `tailgauge tui` is a subcommand of the one binary and calls `gather` and `panel_spec` in-process on a worker thread.

**Why** One place decides the panel; a second binary would be a second place to keep in step.

**Where** `crates/tailgauge/src/tui.rs#run` `crates/tailgauge/src/tui/render.rs#draw`

**Tests** `crates/tailgauge/src/tui.rs#loading_hides_the_panel_until_the_first_snapshot` and `crates/tailgauge/src/tui.rs#narrow_headers_keep_the_warning_and_drop_the_versions` render synthetic states in memory; `crates/tailgauge/src/tui/render.rs#only_a_screenful_of_rows_is_built_with_the_selection_in_it` checks the drawing.

**Evidence** Unnumbered bullet under "The binary" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 33a400b on 2026-09-16, "the panel, in a terminal, in tsui's shape", released in 0.6.0. The [TUI page](../features/tui.md) describes it.

**Revisit** If the TUI needs a dependency the desktop binary should not carry.

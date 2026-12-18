# DEC-20261218-28c41f GNOME draws native PopupMenu rows

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author, and neither it nor the retired register names who chose it.

**When** 2026-08-29

**What** The GNOME extension draws the panel as native `PopupMenu` rows and ignores `panel.navigation`. Its stylesheet only adjusts those rows.

**Why** Arrows, Enter and type-ahead then behave as in every other extension, instead of in a custom keyboard panel.

**Where** `gnome/tailgauge@arzaroth.github.io/extension.ts#RowItem` `gnome/tailgauge@arzaroth.github.io/stylesheet.css`

**Tests** `crates/tailgauge-core/tests/parity.rs#the_gnome_extension_has_a_slot_for_every_section_the_panel_emits` checks the menu covers every section. `tests/gnome/shell/run.sh` opens the real menu in a headless GNOME Shell.

**Evidence** Unnumbered bullet under "The panel" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). f9bc2eb on 2026-08-29: "GNOME uses native menu rows rather than a custom keyboard panel, so arrows and Enter behave as they do everywhere else". The [keyboard page](../features/keyboard.md) describes the keys.

**Revisit** If GNOME's PopupMenu can no longer hold a section the panel emits.

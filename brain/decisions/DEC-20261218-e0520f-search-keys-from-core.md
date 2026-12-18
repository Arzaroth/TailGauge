# DEC-20261218-e0520f Search keys come lowercased from the core

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-15

**What** Each searchable row carries its lowercased `searchKey` and scope from the core, so the panel call takes no queries and a frontend only tests the substring.

**Why** Since 0.5.0 a keystroke no longer rebuilds the panel: the frontend filters what it already holds, and the haystack is decided once in the core.

**Where** `crates/tailgauge-core/src/exit_nodes.rs#machine_search_key` `crates/tailgauge-core/src/exit_nodes.rs#mullvad_region_search_key` `crates/tailgauge-core/src/panel.rs#PanelRow` `plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml#searchKey` `gnome/tailgauge@arzaroth.github.io/panel.ts#searchKey` `gnome/tailgauge@arzaroth.github.io/extension.ts#searchKey` `omarchy/arzaroth.tailgauge/Panel.qml#searchKey`

**Tests** `crates/tailgauge-core/tests/specification.rs#every_filtered_row_carries_a_lowercased_key_and_the_scope_that_filters_it` `crates/tailgauge-core/tests/parity.rs#no_frontend_assembles_its_own_search_haystack`

**Evidence** Unnumbered bullet under "The panel" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 7b7eb72 "carry the search key and scope on every filtered row" on 2026-09-15, released in 0.5.0. The [machines page](../features/machines.md) describes search.

**Revisit** If search needs more than a substring test.

# DEC-0012 A frontend opts into what it can draw

**Kind** ADR

**Status** active

**Who** The incompatibility was found in review; the register does not name the reviewer or who chose the opt-in. The implementing commits are the maintainer's with Claude as co-author.

**When** 2026-12-09

**What** `--ui` carries `features`, the list of things a frontend can draw beyond what 0.11.0's panel held (`panel::FEATURES`, today `rename`). `panel_spec` emits a feature's rows or actions only when the list names it, so absent means an older frontend. The TUI, built with the core, sends every one.

**Why** Desktop frontends install from stores and update apart from the binary, and the panel must stay readable one release either side. A 0.11.0 GNOME sent any row with an action to a submenu, so a connection with a `rename` action became an empty submenu that no longer switched profile; 0.11.0 Plasma and Omarchy opened a copy menu for an action id they did not know.

**Where** `crates/tailgauge-core/src/panel.rs#FEATURES` `crates/tailgauge-core/src/panel.rs#FEATURE_RENAME` `crates/tailgauge/src/gather.rs#Ui` `crates/tailgauge/src/tui.rs#FEATURES` `plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml#_ui` `gnome/tailgauge@arzaroth.github.io/provider.ts#_ui` `omarchy/arzaroth.tailgauge/Service.qml#_ui`

**Tests** `crates/tailgauge-core/tests/specification.rs#a_frontend_that_does_not_ask_for_a_rename_gets_the_rows_0_11_0_drew` `crates/tailgauge/tests/e2e.rs#a_frontend_that_does_not_ask_for_a_rename_is_not_offered_one` `crates/tailgauge-core/tests/parity.rs#every_frontend_asks_for_every_feature_the_panel_offers`

**Evidence** Retired register entry 0012, added in 1a208b0 on 2026-12-09; 65d28ed "offer a rename only to a frontend that asks for one" the same day, released in 0.12.0. The [panel specification](../architecture/panel-spec.md#the---ui-state-a-frontend-hands-back) describes `--ui`.

**Revisit** When no supported frontend predates the oldest feature in the list.

**Alternatives** Compare the `version` the frontend sends: a development build carries the last release's version until the bump, and the footer already reads it for something else. Infer it from a field only new frontends send (`renamingAccountId`): an accident of the wire, not a promise, and the next feature would need another. Make old frontends ignore unknown actions: they are already installed.

**Consequences** Every new drawable feature adds a name to `FEATURES`, and each frontend lists it only once it can draw it.

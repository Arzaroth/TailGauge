# DEC-0001 The panel is resolved in the binary

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and neither they nor the retired register name who chose the design.

**When** 2026-09-16

**What** One call, `tailgauge panel --json --ui '{...}'`, probes the VPN CLIs, polls every installed one and returns the whole panel: sections, rows, labels, visibility and cursor order. The frontends draw it. Strings are English and written once in the core, which parses every CLI's output.

**Why** A panel was four CLI calls parsed three different ways, one per frontend, feeding `shared/model.ts`. Resolving it in the binary (0.5.0) made it one process spawn, removed 2,830 lines of service code, and measured faster on a live 52-machine tailnet than the calls alone, with nothing changed on screen. The panel is decided in one place, which is what made the TUI (0.6.0) one more thing that draws it. The strings are English because no translations ever existed: `_()` and `i18n()` resolved to their own arguments while Omarchy drew the raw strings.

**Where** `crates/tailgauge-core/src/lib.rs` `crates/tailgauge-core/Cargo.toml` `crates/tailgauge-core/src/panel.rs#panel_spec` `crates/tailgauge-core/src/status.rs#parse_status` `crates/tailgauge-core/src/netbird.rs#parse_netbird_status` `crates/tailgauge-core/src/zerotier.rs#parse_zerotier_status` `crates/tailgauge-core/src/accounts.rs#parse_accounts` `crates/tailgauge-core/src/exit_nodes.rs#parse_exit_node_list` `crates/tailgauge-core/src/peer.rs#Peer` `crates/tailgauge-core/src/network.rs#Network` `crates/tailgauge-core/src/fmt.rs#format_since` `crates/tailgauge/src/main.rs#run_panel` `crates/tailgauge/src/gather.rs#panel_state` `plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml#refresh` `gnome/tailgauge@arzaroth.github.io/provider.ts#refresh` `omarchy/arzaroth.tailgauge/Service.qml#refresh` `gnome/tailgauge@arzaroth.github.io/panel.ts#Panel` `plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml` `plasma/org.tailgauge.plasmoid/contents/ui/PanelRowView.qml` `plasma/org.tailgauge.plasmoid/contents/ui/RowSurface.qml` `plasma/org.tailgauge.plasmoid/contents/ui/SectionHeader.qml` `omarchy/arzaroth.tailgauge/Panel.qml`

**Tests** `crates/tailgauge-core/tests/parity.rs#every_frontend_is_flipped_and_none_has_a_model_left_to_call` fails when a frontend keeps a model of its own or stops asking the binary. `crates/tailgauge-core/tests/specification.rs` resolves whole panels from the recorded CLI captures in `crates/tailgauge-core/tests/fixtures/**`. `crates/tailgauge/tests/e2e.rs#every_command_the_frontends_invoke_exists` checks every subcommand a frontend spells.

**Evidence** Retired register entry 0001 (`brain/decisions.md`, written in 0207023 on 2026-10-12). Implemented on the `feature/frontend-search` branch (a8c4f74 `panel_spec`, 0eb6cce and ee1b578 flipping the Omarchy and Plasma frontends, e2cf874 removing `shared/model.ts`) and released in 0.5.0 on 2026-09-16 per `CHANGELOG.md`. The [panel specification](../architecture/panel-spec.md) describes the contract.

**Revisit** When a frontend needs information the panel cannot represent, or a keystroke-speed interaction cannot wait on a process.

**Alternatives** The design it replaced: four CLI calls parsed in each frontend through `shared/model.ts`. The register records no other alternative.

**Consequences** A frontend filters search lists itself, because a keystroke cannot wait on a process, and hands back only what it alone knows (`--ui`). `parity.rs` enforces the split.

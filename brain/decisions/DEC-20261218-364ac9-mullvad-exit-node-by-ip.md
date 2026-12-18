# DEC-20261218-364ac9 A Mullvad exit node is set by IP, a tailnet node by DNS name

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-08-29

**What** `panel::exit_node_target` chooses the address an exit node is set by: a Mullvad node's IP, a tailnet node's DNS name. `ctl::target_of` applies it to the row payload the frontend hands back, so no frontend computes an address.

**Why** The Tailscale CLI will not resolve a Mullvad name.

**Where** `crates/tailgauge-core/src/panel.rs#exit_node_target` `crates/tailgauge/src/ctl.rs#target_of`

**Tests** `crates/tailgauge/tests/e2e.rs#a_row_hands_its_own_payload_back_to_set_an_exit_node`

**Evidence** Unnumbered bullet under "Exit nodes" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). The rule was `exitNodeTarget` in the shared model from f9bc2eb on 2026-08-29 and moved to the core in 86be963 on 2026-09-15. The [exit nodes page](../features/exit-nodes.md) describes the picker.

**Revisit** If the Tailscale CLI starts resolving Mullvad names.

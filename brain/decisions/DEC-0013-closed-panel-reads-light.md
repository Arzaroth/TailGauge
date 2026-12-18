# DEC-0013 A closed panel is read light, and the core says so

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it. The measurement it cites from upstream Omarchy is that project's.

**When** 2026-12-09

**What** A frontend whose panel is not on screen sends `closed: true` in `--ui`. The binary then reads every installed provider light (Tailscale's `status --json --peers=false`, ZeroTier without `peers`, NetBird in full: its CLI has no cheaper form), skips the exit-node list, the accounts and the networks, and resolves a panel with `light: true` whose machines section is empty and reads "Loading machines...". An open panel never draws a light answer; opening asks for the whole one, queued behind the poll in flight. Absent `closed` is the whole panel.

**Why** The bar and the header need only `Self` and `BackendState`, and a closed panel is what a frontend shows nearly all day. Measured on a synthesized 4,000-peer tailnet: a panel call went from 180 ms and 13 MB of JSON to 12 ms and 3 KB; upstream Omarchy measured 4.6 s to 0.17 s of shell CPU per poll at 3,900 peers (c872d57c, 2f5ef897). Absent meaning open keeps an older frontend, which never sends the flag, correct rather than empty.

**Where** `crates/tailgauge/src/gather.rs#statuses` `crates/tailgauge/src/gather.rs#remember_exit_node` `crates/tailgauge-core/src/panel.rs#light` `plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml#attentive` `gnome/tailgauge@arzaroth.github.io/provider.ts#attentive` `omarchy/arzaroth.tailgauge/Service.qml#attentive`

**Tests** `crates/tailgauge/tests/e2e.rs#a_closed_panel_reads_only_what_the_bar_draws` `crates/tailgauge/tests/e2e.rs#a_closed_panel_reads_in_full_an_exit_node_it_has_no_name_for` `crates/tailgauge/src/gather.rs#a_frontend_that_never_says_its_panel_is_closed_gets_the_whole_panel` `crates/tailgauge-core/tests/specification.rs#a_light_panel_says_its_machines_are_loading_rather_than_absent` against `crates/tailgauge-core/tests/fixtures/status-light.json`, and `crates/tailgauge-core/tests/parity.rs#every_frontend_asks_for_a_light_panel_while_it_is_closed`.

**Evidence** Retired register entry 0013, added in 5f7d504 on 2026-12-09; 2b9c12e "a closed panel reads light, an open one never draws it" the same day, released in 0.12.0. The commit hashes c872d57c and 2f5ef897 are upstream Omarchy's.

**Revisit** If NetBird gains a light status, or a frontend needs machines while closed.

**Alternatives** Keep the last full machine list in each frontend, as upstream Omarchy does: three copies of a rule about which answer replaces which list, and a panel that shows a stale list as current. `closed: true` as the default: a frontend that never sends it, or sends it late, would draw an empty machine list on an open panel. Read the exit node's name with `tailscale whois`: another parser and CLI call per poll for one label.

**Consequences** The name the last full panel gave the exit node is kept in the cache instead (`exit-node.json`), and a node no full panel has named is read in full once.

# DEC-0009 Each provider is a backend behind one trait, and its capabilities narrow at runtime

**Kind** ADR

**Status** active

**Who** A review asked for a small backend interface in front of the model; the register does not name the reviewer. The implementing commits are the maintainer's with Claude as co-author.

**When** 2026-11-10

**What** `ProviderDescriptor` says what a provider is; its `backend` (`Backend`, one implementation per provider) says what it does, with every optional command `None` by default. `provider_supports` answers from the row's capabilities narrowed by what the daemon reports: Taildrop needs the file-sharing cap, Mullvad needs a region list.

**Why** The optional commands each checked `self.id`, and a third provider (ZeroTier) would have made every one of them a match. Headscale runs the Tailscale CLI, so its gap (no Mullvad) cannot be a fixed row: it is what the daemon says. Recording a Headscale tailnet showed it grants file sharing, so Mullvad is its only gap, and the panel already hid an empty region list; the narrowing makes that the capability's job rather than the section's.

**Where** `crates/tailgauge-core/src/providers/mod.rs#Backend` `crates/tailgauge-core/src/providers/mod.rs#ProviderDescriptor` `crates/tailgauge-core/src/providers/mod.rs#provider_supports` `crates/tailgauge-core/src/providers/mod.rs#Capabilities` `crates/tailgauge-core/src/providers/tailscale.rs#Tailscale` `crates/tailgauge-core/src/providers/netbird.rs#NetBird` `crates/tailgauge-core/src/providers/zerotier.rs#ZeroTier`

**Tests** `crates/tailgauge-core/tests/specification.rs#capabilities_are_read_from_the_active_provider_not_its_name` `crates/tailgauge-core/tests/specification.rs#a_provider_without_a_feature_never_shows_the_section_that_needs_it` `crates/tailgauge-core/tests/specification.rs#a_headscale_tailnet_offers_its_exit_nodes_and_taildrop_but_no_mullvad`, the last against `crates/tailgauge-core/tests/fixtures/headscale-status.json`.

**Evidence** Retired register entry 0009, added in 177b184 on 2026-11-10; c5e5b37 "put each provider's commands behind a Backend trait" the same day, released in 0.11.0.

**Revisit** When a provider's capability cannot be read from its daemon, or the trait grows commands only one provider has.

**Alternatives** A `match` on the id in each method: every new provider edits every method, and a forgotten arm is a silent `None` only by luck. A Headscale provider row: the same CLI probed twice, and a switcher offering two faces of one daemon. Detecting Headscale from the status: nothing in `tailscale status --json` names the control server; what it allows is the only reliable signal.

**Consequences** Watch's event stream became the `live_watch` capability and the backend's `events()`, and the operator prompt became any backend's `authorization()`.

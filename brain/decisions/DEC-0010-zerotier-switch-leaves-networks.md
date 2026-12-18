# DEC-0010 ZeroTier's switch leaves and rejoins its networks

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-11-10

**What** ZeroTier's backend is `Switch::Networks`: no `up` or `down`. On is joined to any network; turning it off leaves every joined network, and on joins back the ones it took. The binary remembers each network joined under `$XDG_STATE_HOME/tailgauge/networks-zerotier.json`, with a `wanted` flag that only the user's own join or leave and the switch set, never a poll. Machines are listed by ZeroTier address.

**Why** The ZeroTier service always runs and knows no global down. Leaving a private network keeps its member authorized on the controller, so a rejoin needs no approval and gets the same addresses (checked against a real controller). ZeroTier forgets a network the moment it is left, hence the memory, kept as state since losing it strands the user. Peer names live only on the controller.

**Where** `crates/tailgauge-core/src/providers/mod.rs#Switch` `crates/tailgauge-core/src/providers/zerotier.rs#ZeroTier` `crates/tailgauge-core/src/zerotier.rs#parse_zerotier_networks` `crates/tailgauge/src/networks.rs#Known` `crates/tailgauge/src/networks.rs#to_rejoin`

**Tests** `crates/tailgauge/tests/e2e.rs#the_zerotier_switch_leaves_every_network_and_joins_them_again` `crates/tailgauge/src/networks.rs#the_switch_brings_back_what_it_took_and_not_what_was_left_by_hand` `crates/tailgauge/src/networks.rs#a_poll_adds_what_it_sees_and_never_wants_what_was_left`. `tests/zerotier/record.sh` records the `crates/tailgauge-core/tests/fixtures/zerotier-*.json` captures from two real nodes on a built-in controller.

**Evidence** Retired register entry 0010, added in 177b184 on 2026-11-10; 43b5edc "say how a provider is switched with a Switch" and 969f449 "pin ZeroTier against captures of real nodes" the same day, released in 0.11.0. The [ZeroTier page](../features/zerotier.md) describes the behaviour.

**Revisit** If ZeroTier gains a global down, or a controller API becomes reachable without a token.

**Alternatives** Stop the service: needs root or a polkit rule, and a stopped service can report nothing to the panel. No switch for ZeroTier: a header that behaves differently per provider. Ask the controller for member names: an API token in every frontend's settings and network calls from the binary, for a nicer label.

**Consequences** The state file must survive cache clears, and a network the user left by hand stays listed but out of the switch.

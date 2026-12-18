# DEC-0003 A provider's commands live in the registry

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-14

**What** Every argv a provider is driven with is a method on its backend (`providers/<id>.rs`, see DEC-0009). Frontends call `tailgauge ctl --provider ID ...` and never name a provider binary.

**Why** Each service used to spell `tailscale` into its commands, which is how a panel could show one provider and drive another (0.4.0).

**Where** `crates/tailgauge-core/src/providers/mod.rs#Backend` `crates/tailgauge-core/src/providers/tailscale.rs#Tailscale` `crates/tailgauge-core/src/providers/netbird.rs#NetBird` `crates/tailgauge/src/ctl.rs#up` `crates/tailgauge/src/main.rs#resolve_provider` `plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml#_ctlArgv` `gnome/tailgauge@arzaroth.github.io/provider.ts#_ctlArgv` `omarchy/arzaroth.tailgauge/Service.qml#_ctlArgv`

**Tests** `crates/tailgauge-core/tests/parity.rs#no_frontend_names_a_provider_binary_in_an_argv` greps the frontends for provider binaries. `crates/tailgauge/tests/e2e.rs` runs ctl per provider against fake CLIs.

**Evidence** Retired register entry 0003 (`brain/decisions.md`, written in 0207023 on 2026-10-12). `CHANGELOG.md` 0.4.0 (tagged 2026-09-14) introduced the provider registry and records the incident of a poll fed to the wrong provider. The [providers page](../architecture/providers.md) describes the registry.

**Revisit** When a provider needs a command that cannot be expressed as a backend method.

**Alternatives** Each frontend spelling its own argv: the incident above, three times over.

**Consequences** Which provider has which command is decided by which backend implements it; capabilities decide which sections the panel shows.

# DEC-0002 The bar icon describes the machine

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-14

**What** The bar icon and tooltip describe every installed provider at once, and a click on it never toggles a connection. Right click on Omarchy and middle click on Plasma and GNOME cycle which provider the panel is about.

**Why** When the icon toggled, a click turned off a provider you could not see and left the icon lit while the other stayed up (0.4.0).

**Where** `crates/tailgauge-core/src/bar.rs#bar_state` `crates/tailgauge-core/src/bar.rs#bar_tooltip` `crates/tailgauge/src/gather.rs#statuses` `plasma/org.tailgauge.plasmoid/contents/ui/CompactRep.qml#cycleProvider` `plasma/org.tailgauge.plasmoid/contents/ui/main.qml#cycleProvider` `gnome/tailgauge@arzaroth.github.io/extension.ts#_cycleProvider` `omarchy/arzaroth.tailgauge/Panel.qml#cycleProvider`

**Tests** `crates/tailgauge-core/tests/parity.rs#no_click_on_the_bar_icon_toggles_a_connection` reads each desktop's click handler and fails if it toggles or stops cycling. `crates/tailgauge-core/tests/specification.rs#the_tooltip_says_what_each_installed_provider_is_doing_active_first` pins the tooltip.

**Evidence** Retired register entry 0002 (`brain/decisions.md`, written in 0207023 on 2026-10-12). `CHANGELOG.md` 0.4.0 (tagged 2026-09-14): "The bar icon describes the machine, not the panel's current view". The parity test was added in f561fe6 on 2026-10-12; GNOME's middle click toggled until then.

**Revisit** If a desktop's convention for a status icon click changes, or a provider can no longer be polled cheaply.

**Alternatives** Toggle the active provider: acts on something the icon does not show.

**Consequences** `gather` polls every installed provider, not just the active one. The parity test holds the click handlers on all three desktops to the rule.

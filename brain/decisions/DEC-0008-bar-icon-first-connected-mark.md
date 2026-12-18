# DEC-0008 The bar icon wears the mark of the provider that connected first

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-11-07

**What** The bar icon is drawn as one provider's mark: the one that is up, or with several up, the one that came up first, with the number up raised beside it. With nothing up it is the provider asking for a login, else the preferred installed one. The order is kept in `connected.json` in the cache directory, rewritten only when it changes, under a lock and stamped on the clock since boot, so a slow poll cannot write an older order over a newer one and a wall clock that goes back cannot either.

**Why** One fixed mark (Tailscale's dots) said nothing about which VPN was connected once NetBird was supported. Which one came first is only known by having watched it, and nothing runs between two polls, so the order has to outlive the call that saw it.

**Where** `crates/tailgauge-core/src/bar.rs#connection_order` `crates/tailgauge/src/gather.rs#remember_connection_order` `crates/tailgauge/src/gather.rs#snapshot_stamp` and each desktop's marks: `plasma/org.tailgauge.plasmoid/contents/ui/TailGaugeIcon.qml` `plasma/org.tailgauge.plasmoid/contents/ui/NetBirdIcon.qml` `plasma/org.tailgauge.plasmoid/contents/ui/ZeroTierIcon.qml` `omarchy/arzaroth.tailgauge/TailGaugeIcon.qml` `omarchy/arzaroth.tailgauge/NetBirdIcon.qml` `omarchy/arzaroth.tailgauge/ZeroTierIcon.qml`

**Tests** `crates/tailgauge-core/tests/specification.rs#two_connections_show_the_first_one_up_and_count_both` and `crates/tailgauge-core/tests/specification.rs#every_provider_brings_its_own_mark` pin the choice. `crates/tailgauge/src/gather.rs#a_snapshot_older_than_the_last_change_does_not_write_its_order` covers the stamp. `crates/tailgauge-core/tests/parity.rs#every_desktop_draws_the_bar_as_the_provider_the_core_names` holds the desktops to it.

**Evidence** Retired register entry 0008, added in 7612bbd on 2026-11-07; implemented in 9719788 the same day and released in 0.10.0.

**Revisit** If a frontend gains a long-lived process that could watch connection order itself.

**Alternatives** The active provider's mark: the panel view would change the icon, against DEC-0002. Registry order alone: Tailscale would take the icon from a NetBird that had been up for hours the moment it joined. An order the frontend remembers and hands back in `--ui`: three copies of the same state, and the TUI and a fresh desktop session would disagree.

**Consequences** Only `panel_state` writes the file, so plain `tailgauge` and `watch` never touch it. A count drawn over the mark was illegible at 16 px; it sits beside it instead. NetBird's mark runs along the usual slash, so its disconnected slash goes the other way.

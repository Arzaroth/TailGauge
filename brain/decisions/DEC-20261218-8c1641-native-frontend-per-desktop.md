# DEC-20261218-8c1641 Ship one native frontend per desktop

**Kind** ADR

**Status** active

**Who** Unknown. The porting commits are the maintainer's with Claude as co-author, and they do not say who chose the desktops.

**When** 2026-08-29

**What** TailGauge ships a Plasma 6 applet (QML kpackage), a GNOME Shell 45 to 51 extension (TypeScript compiled to GJS) and an Omarchy bar widget (Quickshell QML plugin, `kinds: ["bar-widget"]`), each in its desktop's own package format and each drawing the same panel. The Omarchy widget came back on 2026-09-02 as a third-party plugin, a third renderer rather than a fork.

**Why** The project began as a port of Omarchy 4's first-party `omarchy.tailscale` plugin off Hyprland and Quickshell onto KDE Plasma 6 and GNOME Shell. Once the port moved past upstream (the local machine as a row, offline machines, owners, search, an update banner), none of it reached an Omarchy bar through upstream's copy, so the panel returned to the shell it came from.

**Where** `plasma/org.tailgauge.plasmoid/metadata.json` `plasma/org.tailgauge.plasmoid/contents/ui/main.qml` `gnome/tailgauge@arzaroth.github.io/metadata.json` `gnome/tailgauge@arzaroth.github.io/extension.ts` `omarchy/arzaroth.tailgauge/manifest.json` `omarchy/arzaroth.tailgauge/qmldir`

**Tests** `crates/tailgauge/src/project.rs#the_plasmoid_ships_as_a_plasmoid_zip` `crates/tailgauge/src/project.rs#the_omarchy_plugin_ships_under_the_id_its_manifest_declares` `crates/tailgauge/src/project.rs#the_extension_carries_the_integer_version_ego_expects` check each payload's packaging. `.repo/check-assets` validates the manifests and schemas in CI.

**Evidence** f9bc2eb on 2026-08-29 "port the Omarchy Tailscale panel to Plasma 6 and GNOME Shell". 93f53d3 on 2026-09-02 "render the panel in an Omarchy bar widget": "It is a third renderer, not a fork". `NOTICE` records the lineage. The [frontends page](../architecture/frontends.md) describes the three surfaces.

**Revisit** When a desktop drops the API a frontend relies on, or a new desktop is requested.

**Alternatives** Leave Omarchy users on upstream's plugin: they would not get anything TailGauge added. Fork upstream's plugin: a second panel to keep in step rather than a renderer of the shared one. No other alternative is recorded.

**Consequences** A user-facing feature lands on all three desktops or it is not done, and `crates/tailgauge-core/tests/parity.rs` fails when a desktop starts deciding something the panel already decided. Store installs update apart from the binary (DEC-0012).

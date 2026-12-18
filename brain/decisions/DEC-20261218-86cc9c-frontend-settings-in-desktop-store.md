# DEC-20261218-86cc9c Each frontend keeps its settings in its desktop's store

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and they do not say who chose the defaults.

**When** 2026-08-29

**What** Each desktop persists the shown provider, the recent Mullvad regions, the refresh interval (default 30 s, clamped to 5 to 3600) and its display options in its own settings: KConfig XT on Plasma, a GSettings schema on GNOME, the widget's entry in Omarchy's `shell.json`.

**Why** unknown. History records where each setting lives but not why it was chosen over a shared file, nor the reason for the 30 s default and 5 s floor. The watcher, not the poll, is what makes changes appear at once.

**Where** `plasma/org.tailgauge.plasmoid/contents/config/main.xml` `plasma/org.tailgauge.plasmoid/contents/config/config.qml` `plasma/org.tailgauge.plasmoid/contents/ui/ConfigGeneral.qml` `gnome/tailgauge@arzaroth.github.io/schemas/org.gnome.shell.extensions.tailgauge.gschema.xml` `gnome/tailgauge@arzaroth.github.io/prefs.ts` `omarchy/arzaroth.tailgauge/Service.qml#intSetting`

**Tests** `tests/gnome/provider.test.js` reads the settings through the mocked `tests/gnome/mocks/Gio.js`. `tests/qml/lint.sh` lints the built Plasma settings file, and `.repo/check-assets` compiles the GNOME schema strictly.

**Evidence** f9bc2eb on 2026-08-29 introduced the Plasma configuration and GNOME schema with `recent-mullvad-regions`; 7c2d9ed on 2026-09-14 added `active-provider`. The [frontends page](../architecture/frontends.md) lists each desktop's keys.

**Revisit** If settings need to be shared between desktops or with the TUI.

# DEC-20261218-43af33 The GNOME toggle shortcut is bound in the extension, with no default

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-01

**What** The GNOME extension binds its own toggle shortcut from the `toggle-shortcut` setting, empty by default. The key calls `toggleTailscale`, which spawns `tailgauge ctl` and does nothing until the binary has answered a panel.

**Why** An empty default collides with nothing. Plasma and Omarchy have no in-widget shortcut; their users bind `tailgauge-ctl toggle` themselves.

**Where** `gnome/tailgauge@arzaroth.github.io/extension.ts#addKeybinding` `gnome/tailgauge@arzaroth.github.io/schemas/org.gnome.shell.extensions.tailgauge.gschema.xml` `gnome/tailgauge@arzaroth.github.io/prefs.ts`

**Tests** No automated test presses the key. `.github/workflows/ci.yml` typechecks the extension and runs `.repo/check-assets` over its schema.

**Evidence** Unnumbered bullet under "Taildrop" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12), though it concerns the keyboard. 87cb8e5 on 2026-09-01, "bind a global key to the toggle". The schema's description reads "Empty by default, so it cannot collide with a binding you already use." The [keyboard page](../features/keyboard.md) describes the keys.

**Revisit** If GNOME offers a way to suggest a shortcut without claiming it.

# DEC-20261218-2a864a The optimistic toggle is absent, not false

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-14

**What** A frontend sends `active` in `--ui` only while it shows a position the daemon has not confirmed. Absent `active` means no optimistic toggle is pending.

**Why** Reading absent as `false` gives a panel that never shows itself connected.

**Where** `crates/tailgauge/src/gather.rs#Ui` `plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml#_desired` `gnome/tailgauge@arzaroth.github.io/provider.ts#_desired` `omarchy/arzaroth.tailgauge/Service.qml#_desired`

**Tests** `crates/tailgauge/src/gather.rs#the_optimistic_toggle_is_absent_rather_than_false` reads an absent field as no override. `tests/gnome/provider.test.js` and `tests/qml/plasma.qml` check what the services send back.

**Evidence** Unnumbered bullet under "The panel" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). The wording first appears in 7895c12 on 2026-09-14 in the TypeScript model; the binary's test arrived in ccb3951 on 2026-09-15. The [connection page](../features/connection.md) describes the toggle.

**Revisit** If `--ui` gains a typed schema that distinguishes unset from false.

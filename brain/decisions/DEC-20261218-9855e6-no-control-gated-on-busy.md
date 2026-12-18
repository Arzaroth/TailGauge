# DEC-20261218-9855e6 No control is gated on busy

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-08-29

**What** No frontend disables a control while its service is `busy`. `busy` counts only work the user asked for.

**Why** A background poll is always running; a switch disabled for it is a switch that cannot be clicked.

**Where** `plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml#busy` `gnome/tailgauge@arzaroth.github.io/provider.ts#busy` `omarchy/arzaroth.tailgauge/Service.qml#busy`

**Tests** `crates/tailgauge-core/tests/parity.rs#no_frontend_gates_a_control_on_background_work` greps the frontends for a control bound to busy.

**Evidence** Unnumbered bullet under "The panel" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 14a7408 on 2026-08-29, "stop background polling from disabling the toggle", is the fix that set the rule.

**Revisit** If a frontend gains a control that must not be used while a user command is running.

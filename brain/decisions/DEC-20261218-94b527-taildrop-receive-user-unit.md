# DEC-20261218-94b527 Receive Taildrop files in an optional user unit

**Kind** Rule

**Status** active

**Who** Upstream Omarchy's receive helper was the model; who chose a systemd user unit for the port is not recorded beyond the maintainer's commit with Claude as co-author.

**When** 2026-08-29

**What** `tailgauge receive` runs under the user unit `systemd/tailgauge-receive.service`, part of `graphical-session.target` with `Restart=always`. The installer enables it unless given `--no-taildrop`, and packages point it at `/usr/bin`.

**Why** unknown. History shows the unit shipped with the port and that TailGauge otherwise runs no service of its own, but not why receiving is a session unit rather than a frontend's job, or why it is optional.

**Where** `systemd/tailgauge-receive.service` `scripts/install.sh`

**Tests** `crates/tailgauge/src/project.rs#every_package_points_the_taildrop_unit_at_usr_bin`, and `scripts/check-package.sh` checks the unit's ExecStart on each distribution during release.

**Evidence** f9bc2eb on 2026-08-29 added the unit; eff693a on 2026-09-15 pointed it at the binary. The [Taildrop page](../features/taildrop.md) describes receive.

**Revisit** If Tailscale can deliver files without a running client.

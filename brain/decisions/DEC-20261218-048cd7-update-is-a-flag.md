# DEC-20261218-048cd7 Updating is a flag, not a subcommand

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author; it follows TokenGauge's update surface, and the register does not name who chose it.

**When** 2026-09-15

**What** The binary updates itself with `--update` and `--check-update`, not a subcommand, and refuses to run as `tailgauge-update`.

**Why** A subcommand would want a `tailgauge-update` alias, which is the name of the old shell updater; the binary refuses that name instead so a key binding on it stops finding it.

**Where** `crates/tailgauge/src/main.rs#handle_update` `crates/tailgauge/src/main.rs#handle_check_update` `crates/tailgauge/src/project.rs#TAILGAUGE`

**Tests** `crates/tailgauge/src/main.rs#the_update_flags_do_one_thing_each` `crates/tailgauge/src/project.rs#a_legacy_name_is_not_also_an_alias`

**Evidence** Unnumbered bullet under "The binary" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 5f80759 on 2026-09-15, "take TokenGauge's update surface, not an approximation of it", released in 0.5.0.

**Revisit** If the legacy `tailgauge-update` name no longer needs refusing.

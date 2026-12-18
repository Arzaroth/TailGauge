# DEC-0011 Profile changes queue on a lock in ctl

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-12-09

**What** Renaming a Tailscale profile other than the selected one is `switch <id>`, `set --nickname`, `switch <selected>`, run in sequence by `ctl rename-account` with the switch back always run. `switch-account`, `exit-node`, `rename-account`, `up`, `down` and `toggle` hold one blocking lock per provider (`profile-<id>.lock` in the cache directory), so whichever comes second waits for the first to finish. `toggle` holds it across its status read and the change, since a second flock on the same file from the same process would wait on itself.

**Why** `tailscale set --nickname` reaches only the selected profile. A switch, an exit node or the header switch landing between a rename's two switches acts on the profile the rename borrowed, or is undone by its switch back. Every surface runs these through `ctl`, so a lock there covers four frontends, two panels on two monitors and a key binding at once; queuing keeps the user's later request instead of dropping it.

**Where** `crates/tailgauge/src/ctl.rs#rename_account` `crates/tailgauge/src/ctl.rs#profile_lock` `crates/tailgauge/src/ctl.rs#switch_account` `crates/tailgauge/src/ctl.rs#toggle`

**Tests** `crates/tailgauge/tests/e2e.rs#a_switch_asked_while_a_rename_is_away_waits_for_it_to_come_back` `crates/tailgauge/tests/e2e.rs#the_switch_flipped_while_a_rename_is_away_waits_for_it_to_come_back` `crates/tailgauge/tests/e2e.rs#a_rename_without_the_profile_lock_runs_nothing`

**Evidence** Retired register entry 0011, added in 722a1eb on 2026-12-09; ff8f86c "rename a profile, one profile change at a time" the same day, released in 0.12.0. The [accounts page](../features/accounts.md) describes the flow.

**Revisit** If Tailscale lets `set --nickname` name a profile that is not selected.

**Alternatives** Refuse in each frontend while a rename runs (upstream Omarchy's guard): four copies of one rule, blind to a rename started from another panel or a key binding, and a click that does nothing. Refuse in `ctl` when the lock is held: the user's switch is lost, and a frontend has to say why. One `sh -c` line for the three steps: the name would have to be quoted into a shell line; as argv it never is.

**Consequences** A profile change waits while a rename is away, so a slow rename delays a later switch instead of losing it.

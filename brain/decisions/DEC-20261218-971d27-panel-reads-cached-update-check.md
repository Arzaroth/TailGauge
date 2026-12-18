# DEC-20261218-971d27 The panel reads only the cached update check

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-08-29

**What** A panel's update banner reads the selvedge cache only. The frontends refresh that cache with `tailgauge --check-update` every six hours.

**Why** A render never waits on GitHub, so the panels can poll the answer for free.

**Where** `crates/tailgauge/src/gather.rs#update_info` `crates/tailgauge/src/main.rs#handle_check_update`

**Tests** `crates/tailgauge/tests/e2e.rs#the_panel_never_waits_on_github`

**Evidence** Unnumbered bullet under "Distribution and updates" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 04247c3 on 2026-08-29 "caches the answer for six hours so the panels can poll it for free"; the e2e test arrived in ab1d319 on 2026-09-16. The [updates page](../features/updates.md) describes the banner.

**Revisit** If update checks need to be fresher than six hours.

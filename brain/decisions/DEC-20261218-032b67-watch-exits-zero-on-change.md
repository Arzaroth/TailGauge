# DEC-20261218-032b67 Watch exits 0 only on a change

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-15

**What** `tailgauge watch` exits 0 on the first change, 2 when the deadline passes and 1 only when no supported VPN CLI is installed. It wakes on IPN state keys only, not on netmap churn.

**Why** The shell watcher it replaced always reported expiry, so changes never reached the panels.

**Where** `crates/tailgauge/src/watch.rs#Outcome` `crates/tailgauge/src/watch.rs#code` `crates/tailgauge/src/watch.rs#fingerprint_of_status`

**Tests** `crates/tailgauge/src/watch.rs#a_change_exits_zero_and_an_expiry_does_not` `crates/tailgauge/src/watch.rs#netmap_churn_is_not_a_change` `crates/tailgauge/tests/e2e.rs#watch_wakes_on_a_netbird_change`

**Evidence** Unnumbered bullet under "The binary" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 36209af on 2026-09-15, "ctl and watch, and a watcher that reports the change", released in 0.5.0.

**Revisit** If a provider offers an event stream that distinguishes changes the panel draws.

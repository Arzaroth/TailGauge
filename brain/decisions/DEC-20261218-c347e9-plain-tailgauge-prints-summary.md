# DEC-20261218-c347e9 Plain tailgauge prints a summary

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author and does not say who asked for it.

**When** 2026-11-02

**What** `tailgauge` with no subcommand prints the active provider and how the others are, whether it is connected, the exit node, and every machine seen in the last 30 days with its address and idle time; older ones are counted on one line. A terminal gets colour unless `NO_COLOR` is set.

**Why** unknown beyond the commit's note that a bare `tailgauge` used to print the help and exit 2. The 30-day cutoff is not explained.

**Where** `crates/tailgauge/src/summary.rs#render`

**Tests** `crates/tailgauge/src/summary.rs#the_cutoff_is_thirty_days_and_a_clock_ahead_is_now`

**Evidence** 667c2c9 on 2026-11-02 "plain tailgauge shows the connection and the machines", released in 0.8.0.

**Revisit** If the summary and the TUI start to show different things.

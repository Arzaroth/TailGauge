# DEC-20261218-5590cd helpers.tar.gz stays published

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-16

**What** Every release still publishes a `helpers` asset. It now carries `scripts/compat/tailgauge-update`, a bootstrap that moves a 0.4.0 install onto the binary.

**Why** A 0.4.0 install only knows that asset; 0.5.0 dropped it and stranded every such install until 0.5.1 put it back with a bootstrap.

**Where** `scripts/compat/tailgauge-update` `.github/workflows/release.yml`

**Tests** `crates/tailgauge/src/project.rs#the_release_still_publishes_the_helpers_asset_older_installs_ask_for` `crates/tailgauge/src/project.rs#the_bootstrap_downloads_an_archive_the_release_publishes`

**Evidence** Unnumbered bullet under "Distribution and updates" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 4cacf7a "the upgrade path from the shell helpers" on 2026-09-16, released in 0.5.1. The [operations page](../operations.md) describes the upgrade path.

**Revisit** When no supported install can still be on 0.4.0.

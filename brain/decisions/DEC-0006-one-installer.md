# DEC-0006 One installer, which builds in a clone and fetches when piped

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-10-21

**What** `scripts/install.sh` is both the `curl | bash` installer and the developer's install-from-checkout. Where its sources come from is the only thing that differs; every install step after that is shared.

**Why** The desktop steps (kpackagetool6, the GNOME stage-and-swap, Omarchy's validate, enable and placement, the Taildrop unit) are most of the script, and two copies would drift the way the alias lists did. The release archive already carries every payload in selvedge's layout, so the piped path needs a download and nothing else.

**Where** `scripts/install.sh`

**Tests** `crates/tailgauge/tests/install.rs#a_piped_install_puts_the_release_binary_and_its_aliases_on_the_machine` pipes the script into bash against a local release. `crates/tailgauge/tests/install.rs#an_archive_that_does_not_match_its_checksum_installs_nothing` covers the checksum. `crates/tailgauge/src/project.rs#the_installer_reads_the_archive_the_release_packs` ties the script to the release layout.

**Evidence** Retired register entry 0006, added in ed4b713 on 2026-10-21 ("install with one curl, and what the release checks it against"), released in 0.7.0 the same day.

**Revisit** If the piped and checkout paths need different desktop steps.

**Alternatives** A second, release-only script (TokenGauge's shape): two copies of the desktop steps. Install the binary, then `tailgauge --install-frontend`: downloads the archive twice, and selvedge copies a payload without enabling the Omarchy plugin or the unit.

**Consequences** A change to any desktop step affects both the piped and the checkout install, and the piped install depends on the archive layout the release packs.

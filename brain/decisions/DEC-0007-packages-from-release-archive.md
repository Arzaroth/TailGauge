# DEC-0007 Packages are made from the release archive

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-10-21

**What** `.deb`, `.rpm` and `tailgauge-bin` repackage the per-arch archive: its static musl binary and its built payloads, installed under `/usr`. The Omarchy widget is left out, and a packaged binary is never replaced by `--update`.

**Why** The archive is what `--update` installs, so a package cannot carry different bytes. A static binary is the only one a single package can promise to Debian 12 and Arch alike; the glibc build needed 2.38. Omarchy reads third-party plugins from the user's config and nowhere else, and a package must not write into a home.

**Where** `packaging/nfpm.yaml` `packaging/arch/tailgauge-bin/PKGBUILD` `scripts/package.sh` `scripts/arch.sh` `scripts/check-package.sh`, and the exception `packaging/arch/tailgauge/PKGBUILD`, a PKGBUILD shipped for users to build from the tag's source tarball rather than a package the release builds.

**Tests** `crates/tailgauge/src/project.rs#the_packages_are_built_from_the_release_archive` `crates/tailgauge/src/project.rs#every_package_puts_the_desktop_payloads_where_the_desktop_looks` `crates/tailgauge/src/project.rs#every_package_points_the_taildrop_unit_at_usr_bin` check the packaging files. The verify job in `.github/workflows/release.yml` installs each package on a clean distribution and runs `scripts/check-package.sh`.

**Evidence** Retired register entry 0007, added in 834fbf4 on 2026-10-21. 05f85a2 (deb and rpm), 110bd6b (Arch, from the archive and from source) and e7550c5 (static musl link, after the C under rustls asked for glibc 2.38) on the same day, released in 0.7.0.

**Revisit** If a distribution needs a native build, or the musl binary loses a feature the glibc one has.

**Alternatives** Build each package from source in its distribution: a toolchain per distribution in CI, and packages whose bytes differ from the archive's. Build the glibc binary on an older runner: still a floor, where musl has none. Ship the Omarchy payload under `/usr/share/tailgauge` for the user to copy: a second, unversioned copy that a package upgrade would leave behind.

**Consequences** A packaged binary is updated by the package manager only, and an Omarchy user puts the widget in place with `tailgauge --install-frontend omarchy` from the binary's own release.

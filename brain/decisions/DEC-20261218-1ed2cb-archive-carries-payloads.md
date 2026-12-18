# DEC-20261218-1ed2cb The binary archive carries the frontend payloads

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-15

**What** The release archive holds the binary and every frontend payload. `--update` reinstalls whichever frontends are present from the same archive, and `--install-frontend` installs from the binary's own release, not the latest.

**Why** The binary and the QML it feeds cannot end up a release apart.

**Where** `crates/tailgauge/src/project.rs#FRONTENDS` `crates/tailgauge/src/main.rs#handle_install_frontend`

**Tests** `crates/tailgauge/src/project.rs#the_binary_archive_carries_the_binary_and_the_payload_layout` checks the release packs what the updater expects.

**Evidence** Unnumbered bullet under "Distribution and updates" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). 4db3960 on 2026-09-15, "the updater, and the frontend payloads it replaces", released in 0.5.0.

**Revisit** If a frontend has to update on a store's schedule only.

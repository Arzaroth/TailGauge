# DEC-20261218-f1bc01 License under MIT OR WTFPL and keep Omarchy's notice

**Kind** Rule

**Status** active

**Who** Unknown who chose the dual licence. The change came in pull request 16, authored by the maintainer with Claude as co-author, following the layout of TokenGauge and selvedge.

**When** 2026-09-16

**What** TailGauge is dual-licensed MIT OR WTFPL, and every manifest says so. `NOTICE` and the Omarchy widget's own `NOTICE` record the lineage from Omarchy's MIT-licensed Tailscale plugin rather than a file-by-file map.

**Why** `LICENSE` was the MIT text while `Cargo.toml` said `GPL-3.0-or-later`, so anything reading the metadata was told the project is copyleft, which it never was. The Omarchy-derived portions keep their MIT notice. A file map went stale once the Rust rewrite removed every mapped file.

**Where** `LICENSE` `LICENSE-MIT` `LICENSE-WTFPL` `NOTICE` `omarchy/arzaroth.tailgauge/NOTICE` `Cargo.toml` `package.json`

**Tests** `crates/tailgauge/src/project.rs#the_node_manifest_states_the_licence_the_crates_do` keeps the node and crate manifests equal. `.github/workflows/release.yml` packs the notices with what is installed.

**Evidence** bb52e7f on 2026-09-16, "The licence the metadata was not reporting, and a NOTICE that outlived its files (#16)".

**Revisit** If upstream code is copied in again, or a dependency's licence constrains the choice.

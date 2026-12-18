# DEC-20261218-7da13c Versions travel together

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and they do not say who asked for the check.

**When** 2026-08-29

**What** The workspace version, the plasmoid `metadata.json`, the extension `version-name` and the Omarchy `manifest.json` declare the same version. `package.json` declares none.

**Why** The updater reads the installed manifests for the current version, and the footer reports skew between widget and binary after a half-applied update, so each declared copy must name the release it shipped in. A fifth copy in `package.json` could only drift.

**Where** `Cargo.toml` `plasma/org.tailgauge.plasmoid/metadata.json` `gnome/tailgauge@arzaroth.github.io/metadata.json` `omarchy/arzaroth.tailgauge/manifest.json` `package.json`

**Tests** `crates/tailgauge/src/project.rs#every_payload_declares_the_same_version_as_the_binary` `crates/tailgauge/src/project.rs#the_release_refuses_a_tag_the_manifests_disagree_with`. `.repo/check-assets` runs in `.github/workflows/ci.yml` as "Check extension syntax, manifests, schemas and versions".

**Evidence** 04247c3 on 2026-08-29: a distribution test "pins the cross-file contract: ... the three declared versions against each other". 10aa96a on 2026-09-02: "package.json carries no version: the plasmoid, the extension, the Omarchy manifest and bin/tailgauge-update already declare one and CI checks the four agree, so a fifth copy could only drift." The [overview](../architecture/overview.md) lists the rule.

**Revisit** If a payload starts releasing on its own schedule.

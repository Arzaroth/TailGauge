# DEC-20261219-c0191f Release bump files

**Kind** Rule

**Status** active

**Who** The maintainer, while rolling out decision coverage.

**When** 2026-12-19

**What** A release bump edits the version in exactly these files: the workspace manifest and lockfile, the plasmoid and GNOME metadata (version-name, plus the integer version), the Omarchy manifest, the dispatch example in the release workflow and both committed PKGBUILDs. The README's sample output and the changelog are narrative and need no record. Which copies must agree is the versions-travel-together rule, DEC-20261218-7da13c. The release commit ends with a Decision line naming this record. A file that starts carrying the version joins this record and the release skill in the same branch.

**Why** A version bump changes no rule in the files it edits, yet the decision check asks every changed file for a record or a reason. Listing the bumped files once lets the release commit explain all of them with a single Decision line naming this record, and keeps the release skill and the check reading the same list.

**Where** `Cargo.toml` `Cargo.lock` `plasma/org.tailgauge.plasmoid/metadata.json` `gnome/tailgauge@arzaroth.github.io/metadata.json` `omarchy/arzaroth.tailgauge/manifest.json` `.github/workflows/release.yml` `packaging/arch/tailgauge/PKGBUILD` `packaging/arch/tailgauge-bin/PKGBUILD` `.claude/skills/release/SKILL.md`

**Tests** `crates/tailgauge/src/project.rs#every_payload_declares_the_same_version_as_the_binary` `crates/tailgauge/src/project.rs#the_release_refuses_a_tag_the_manifests_disagree_with`. `.repo/decisions.py` refuses a release commit that edits a file missing here.

**Evidence** The release skill's bump table lists these files. A simulated bump on 2026-12-19 failed the decision check on each of them without a Decision line.

**Revisit** If the version comes to live in a single file the others derive from at build time.

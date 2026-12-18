# DEC-0005 The updater is a shared crate, selvedge

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-16

**What** Fetching a release, replacing the binary, reinstalling frontend payloads and finding external programs live in [selvedge](https://github.com/Arzaroth/selvedge), pinned by tag. TailGauge keeps only `project.rs`: its name, repository, aliases and frontends.

**Why** It was 1,656 lines here and much the same in TokenGauge. Moving it found three bugs one project had been living with (a stale lock file, a check undoing an update, the old updater left installed).

**Where** `Cargo.toml` pins selvedge by tag and sets the MSRV its File::try_lock needs. `Cargo.lock` records the tag. `.cargo/config.toml.example` patches in a local checkout without changing the lock. `crates/tailgauge/Cargo.toml` `crates/tailgauge/src/project.rs#TAILGAUGE` `crates/tailgauge/src/project.rs#FRONTENDS`

**Tests** `crates/tailgauge/src/project.rs#the_updater_points_at_the_repository_the_manifests_name` and `crates/tailgauge/src/project.rs#the_release_publishes_the_archive_this_binary_downloads` check the project description against the release. selvedge's own behaviour is tested in its repository.

**Evidence** Retired register entry 0005 (`brain/decisions.md`, written in 0207023 on 2026-10-12). 9318848 "the updater is a crate, shared with TokenGauge" and 764b48d moving the subprocess helpers, both on 2026-09-16. The [distribution page](../architecture/distribution.md) describes the split.

**Revisit** When TailGauge needs update behaviour TokenGauge does not, or selvedge's release cadence blocks a fix.

**Alternatives** Two vendored copies: the bugs above.

**Consequences** A selvedge change reaches TailGauge only through a new tag and lockfile update; working on both at once uses the local patch file.

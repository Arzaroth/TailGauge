---
name: release
description: Cut a TailGauge release, the whole shebang - docs sweep (CHANGELOG, README), bump the version everywhere it is written, run the local gate, commit, annotated tag, push, then watch the Release workflow until the GitHub release carries every asset. Use when the user says "cut a release", "release", "ship 0.x.y", or "the whole release shebang".
---

# Release shebang

Everything between "the code is on `master`" and "the GitHub release has its
assets". There is no release task: the bump is by hand, and the value of this
skill is not forgetting one of the places a version lives. A tag that disagrees
with any manifest refuses to publish (`.github/workflows/release.yml`, "Check the
tag matches the manifests"), and since a pushed tag is never moved, a forgotten
file costs a whole patch release.

## 1. Pre-flight

- Use a clean Worktrunk release branch based on the latest `origin/master`.
- Previous version: `git describe --tags --abbrev=0` (tags are `vX.Y.Z`).
- Pick the next semver: **minor** for a new way to use the thing (a feature, a
  new frontend or subcommand), **patch** for fix-only.

## 2. Docs sweep (against `git log v<last>..HEAD` and `git diff v<last>..HEAD`)

- **CHANGELOG.md `[Unreleased]`** must cover every user-visible change since the
  last tag. Entries are normally written on the feature branch, so this is a
  completeness check. House style: a bold one-sentence headline that says what
  changed for the user, then a paragraph on why or how. Categories in use:
  `Added`, `Changed`, `Fixed`, and occasionally `Distribution` / `Shared`.
- **README.md** and **omarchy/arzaroth.tailgauge/README.md**: update whatever
  the release makes wrong (a new subcommand, flag, setting, provider, asset, or
  CI step).
- **brain/**: a doc the release makes wrong (the **brain** skill). Normally
  fixed on the feature branch, so this too is a completeness check.
- If the sweep changes anything, commit it on the release branch first as
  `[<branch>] docs: ...`, separate from the release commit.

## 3. Bump

Move `## [Unreleased]`'s content under a new `## [x.y.z]` heading (no date, that
is the house format) and leave `## [Unreleased]` empty above it. Then:

| File | Field |
| --- | --- |
| `Cargo.toml` | `[workspace.package] version` |
| `Cargo.lock` | follows: run `cargo check --workspace` after the Cargo.toml edit |
| `plasma/org.tailgauge.plasmoid/metadata.json` | `KPlugin.Version` |
| `gnome/tailgauge@arzaroth.github.io/metadata.json` | `version-name`, **and `version` +1** (the integer EGO orders uploads by; no version-string search finds it) |
| `omarchy/arzaroth.tailgauge/manifest.json` | `version` |
| `README.md` | the `tailgauge --update` sample output under "Updating" (`Current version` and `Already up to date`) |
| `.github/workflows/release.yml` | the `workflow_dispatch` tag description example |
| `packaging/arch/tailgauge/PKGBUILD`, `packaging/arch/tailgauge-bin/PKGBUILD` | `pkgver` (the release renders its own copies, but the committed ones are what someone runs `makepkg` on from a clone) |

Check nothing still carries the old version:

```bash
git grep -n -F '<old x.y.z>' -- ':!CHANGELOG.md'
```

## 4. Prepare the release checks

Use a Linux checkout with full history. Install the Qt 6 declarative tools,
QML runtime, GLib tools and systemd-analyze. Fetch the base and install the
pinned tools and frontend dependencies.

```bash
git fetch origin master
mise install
pnpm install --frozen-lockfile
```

Run the gate on the release commit in step 5. It runs the shared helper and
frontend checks from CI, Rust coverage, documentation checks and security
scans. A failed gate stops the release before tagging.

If the GNOME extension changed since the last
tag, also run `tests/gnome/shell/run.sh --gnome 45` and `--gnome 50` (podman or
docker). Nothing else loads `extension.js`.

## 5. Commit, tag, push

```bash
version=x.y.z
git commit -am "[$(git branch --show-current)] chore(release): $version" -m "<why minor or patch, in a sentence or two>" \
  -m "The GNOME extension's integer version goes to <N>. It is what EGO orders uploads by, and no version-string search can find it." \
  -m "Decision: DEC-20261219-c0191f" \
  -m "Co-Authored-By: <the session's attribution trailer>" || exit 1
TAILGAUGE_RELEASE_VERSION="$version" BASE_REF=origin/master mise run gate || exit 1
```

Use babysit-pr to push the release branch to origin and open a ready PR
on the GitHub mirror. Wait for CI, hosted OCR and required approvals.
Integrate under AGENTS.md and verify the resulting master on both hosts.
Check the integrated version and changelog. Set `integrated_sha` to the full
commit ID verified on both hosts. Fetch the integration before tagging it.

```bash
git fetch origin master || exit 1
commit=$(git rev-parse --verify --end-of-options "${integrated_sha:?verify the merged release commit first}^{commit}") || exit 1
test "$commit" = "$integrated_sha" || exit 1
git merge-base --is-ancestor "$commit" FETCH_HEAD || exit 1
git tag -a "v$version" "$commit" -m "v$version" || exit 1
git push origin "v$version"
```

Set `version` to the intended release before running the commands. The gate
compares that value with the manifests. If it fails, leave the commit untagged,
commit any corrections as a new layer, then rerun the gate with the same intended
version. Resume with PR delivery after the gate passes.

The `Decision:` line is what lets the gate's decision check pass: it names
[the release bump record](../../../brain/decisions/DEC-20261219-c0191f-release-bump-files.md),
which lists every file in the bump table. A file that starts carrying the
version joins the table and that record in the same branch.

## 6. Watch the release

```bash
gh run list --workflow release.yml --branch vx.y.z --event push   # empty for a few seconds after the push; list again
gh run watch <run-id> --exit-status
gh release view vx.y.z --json assets --jq '.assets[].name'
```

Expect `-plasmoid.plasmoid`, `-gnome-shell-extension.zip`,
`-omarchy-plugin.tar.gz`, `-linux-x86_64.tar.gz`, `-linux-aarch64.tar.gz`,
`-helpers.tar.gz` (the bootstrap installs from 0.4.0 or earlier still ask for),
`-pkgbuild.tar.gz`, a `.deb` and an `.rpm` per architecture, the two
`tailgauge-bin` `.pkg.tar.zst`, `SHA256SUMS`, a `.sig` per Arch package,
`SHA256SUMS.asc` and `tailgauge-release-key.asc`. A release without the
`TAILGAUGE_GPG_KEY` secret refuses to publish; the key is in
`~/.config/tailgauge/` (see `brain/operations.md`). The workflow publishes only after the `verify` job
has installed every package on a clean distribution.
The release body is the `## [x.y.z]` CHANGELOG section followed by GitHub's
generated "What's Changed" list (the workflow asks for both). If the run warns
that it fell back to auto-generated notes, the heading did not match.

If the workflow fails after the tag is pushed, fix through a PR, then either
re-run it against the existing tag (`gh workflow run release.yml -f tag=vx.y.z`)
when the fix is outside the tagged tree, or cut the next patch when it is inside.
Never move a pushed tag.

## 7. Hand off

The stores are manual and not this skill's to do: the `.plasmoid` goes to
store.kde.org and the extension zip to extensions.gnome.org. Tell the user they
are ready, with the release URL.

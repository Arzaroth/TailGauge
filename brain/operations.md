# Operations

How TailGauge is built, tested, installed, released and run.

## The gate

Install the frontend dependencies with `pnpm install --frozen-lockfile`.
Use `mise run check` while editing. Run `BASE_REF=origin/master mise run gate`
on committed work with full Git history. It runs the checks, Rust tests with
coverage, documentation checks and security scans against the merge base.
The helper checks run Bash syntax checks, ShellCheck and executable-bit checks.
On Linux the gate also verifies the systemd unit, runs the desktop build,
checks the built assets, runs both frontend harnesses and enforces the 85%
line coverage floor. Run `mise run audit` for the full security and documentation audit.

| CI job | Steps |
| --- | --- |
| `binary` (x86_64 on `ubuntu-latest`, aarch64 on `ubuntu-24.04-arm`) | `cargo fmt --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo test --locked` |
| `frontends` | `pnpm install --frozen-lockfile`; `scripts/build.sh`; `qmllint` over `build/org.tailgauge.plasmoid/contents/{ui,config}/*.qml build/arzaroth.tailgauge/*.qml` (explicit errors, syntax diagnostics and tool failures block the gate, missing desktop imports can warn); `pnpm typecheck`; `tests/qml/run.sh`; `node --import ./tests/gnome/register.js --test 'tests/gnome/**/*.test.js'`; `node --input-type=module --check` per built extension `.js`; JSON parse of every manifest; `glib-compile-schemas --strict --dry-run` on the gschema and an XML parse of Plasma's `main.xml`; the four versions agree (plasmoid `KPlugin.Version`, GNOME `version-name`, Omarchy `version`, `Cargo.toml`) |
| `helpers` | `bash -n`, `shellcheck --severity=warning` and an executable-bit check on `scripts/*.sh`, `scripts/compat/*`, Bash gate tasks, repository helpers and `tests/qml/lint.sh`; `systemd-analyze verify --user` on the Taildrop unit (isolated home with an executable stand-in for the installed binary) |
| `coverage` | `.repo/coverage` runs the Rust workspace with the 85% Linux line floor |

- The QML, extension, manifest and helper checks fail when their input list is empty.
- Not in CI, run by hand: `tests/gnome/shell/run.sh --gnome 45` and
  `--gnome 50` whenever `extension.ts` changed, since nothing else loads it
  ([architecture/testing.md](architecture/testing.md)).
- Run `mise install` for the pinned tools, including ShellCheck. On Linux,
  install Qt 6 declarative tools, the QML runtime, GLib tools and systemd-analyze.

The baseline workflow runs the checks from the submitted branch. A maintainer
reviews changes to the workflows, `.repo` rules and `mise-tasks` before landing
on Forgejo. A green run alone cannot establish that the check itself is sound.

## Build and install

- `scripts/build.sh` (also `pnpm build`): installs the TypeScript toolchain if
  `node_modules/.bin/tsc` is missing, compiles the extension, then assembles
  `build/org.tailgauge.plasmoid`, `build/tailgauge@arzaroth.github.io` (`.ts`
  removed, schemas compiled, plus a `.shell-extension.zip` when `zip` exists)
  and `build/arzaroth.tailgauge` (copied, never symlinked: Omarchy's plugin
  registry refuses symlinks).
- `scripts/install.sh [--plasma] [--gnome] [--omarchy] [--no-frontend]
  [--no-taildrop] [--placement=left|center|right] [--version vX.Y.Z]`: with no
  target flag it picks from `XDG_CURRENT_DESKTOP`. Its sources depend on where
  it runs ([architecture/distribution.md](architecture/distribution.md#installsh)):
  in a clone it runs `build.sh` and `cargo build --release --locked`; piped, or
  with `--version`, it fetches and checks a release archive. Then it installs
  `~/.local/bin/tailgauge`, removes a stale `tailgauge-update`, writes
  the `tailgauge-<alias>` symlinks, then the Taildrop unit (unless
  `--no-taildrop`), then each desktop payload: Plasma through `kpackagetool6`
  (`-u` when installed, `-i` otherwise); GNOME through `gnome-extensions install
  --force` on the zip, falling back to a stage-and-swap that moves the old copy
  aside so a failed copy keeps it; Omarchy copied to a staging directory, then
  the old plugin `rm -rf`'d and the new one `mv`'d in. `--placement` is Omarchy
  only; `--no-frontend` skips every payload and the desktop detection.
- Taildrop unit: `systemd/tailgauge-receive.service`, a user unit
  (`ExecStart=%h/.local/bin/tailgauge receive`, `Restart=always`,
  `WantedBy=graphical-session.target`). Installed and enabled by
  `install.sh`, refreshed by the 0.4 bootstrap, shipped in each binary archive
  under `systemd/`. See [features/taildrop.md](features/taildrop.md).
- From a release, `tailgauge --update` and `--install-frontend` replace
  `install.sh` ([features/updates.md](features/updates.md),
  [architecture/distribution.md](architecture/distribution.md)).

## Upgrading from 0.4.0 or earlier

Those installs update by running their own `tailgauge-update`, which fetches a
`helpers` asset. The release still publishes one, carrying
`scripts/compat/tailgauge-update`: a bootstrap that works out the architecture,
downloads `tailgauge-$tag-linux-$arch.tar.gz`, proves the binary runs
(`--version`) before renaming it into place, links the aliases, refreshes the
unit, and only then deletes itself. It also answers `--json` with
`available: true` so a 0.4 panel offers the migration. Users run
`tailgauge-update` twice. Guarded by
`the_release_still_publishes_the_helpers_asset_older_installs_ask_for` and
`the_bootstrap_downloads_an_archive_the_release_publishes` in
`crates/tailgauge/src/project.rs`.

## Release

Follow the [release skill](../.claude/skills/release/SKILL.md). Before 1.0,
bump the minor version for a new way to use the product and the patch
version for fixes. On a release branch, update `[Unreleased]` in
`CHANGELOG.md` and check `README.md` and `omarchy/arzaroth.tailgauge/README.md`.
Commit any docs changes before the version bump, prefixing both subjects
with the branch name in brackets. Run the gate and open a ready PR on the
GitHub mirror. After CI, hosted OCR and required approvals, integrate on
Forgejo and verify the resulting commit on both hosts. Fetch it, tag that
exact commit with an annotated `vx.y.z`, push the tag and watch `release.yml`.

A pushed tag is never moved:
a failure inside the tagged tree costs a patch release; one outside it re-runs
with `gh workflow run release.yml -f tag=vx.y.z`.

Every place the version lives:

| File | Field |
| --- | --- |
| `Cargo.toml` | `[workspace.package] version` |
| `Cargo.lock` | follows, via `cargo check --workspace` |
| `plasma/org.tailgauge.plasmoid/metadata.json` | `KPlugin.Version` |
| `gnome/tailgauge@arzaroth.github.io/metadata.json` | `version-name`, and the integer `version` +1 (EGO orders uploads by it) |
| `omarchy/arzaroth.tailgauge/manifest.json` | `version` |
| `README.md` | the `tailgauge --update` sample output |
| `.github/workflows/release.yml` | the `workflow_dispatch` tag example |

Then `git grep -n -F '<old>' -- ':!CHANGELOG.md'` must come back empty.
`release.yml` rebuilds and retests, refuses a tag that disagrees with any
manifest or with `tailgauge --version`, builds the archives and the packages, installs every package on a clean
distribution before publishing (see
[architecture/distribution.md](architecture/distribution.md#packages)) and takes the
release notes from the `## [x.y.z]` CHANGELOG section (house format: no date).
The KDE Store and EGO uploads are manual and come after.

The release key lives outside the repository, in `~/.config/tailgauge/`
(`gnupg/`, and `release-signing.{fingerprint,passphrase,public.asc,secret.asc,revoke.asc}`),
the same layout as smith's and wyrmyon's. The repository secrets
`TAILGAUGE_GPG_KEY` and `TAILGAUGE_GPG_PASSPHRASE` are set from the
`secret.asc` and `passphrase` files; the public half is
`packaging/tailgauge.asc`.

Prepare branches with `babysit-pr`. Update the brain, run the committed gate
and follow hosted OCR on ready PRs. Verify the current head before merging.

## Upstream watching

The `upstream-check` skill reviews basecamp/omarchy (the plugin TailGauge was
ported from, and the `shell/Ui` components the Omarchy widget imports) and
tailscale/tailscale (the CLI output the parsers read), against
`.claude/skills/upstream-check/BASELINES.md`, which each run rewrites (last:
2026-09-14, omarchy `b679363b`, Tailscale CLI 1.102.4). It points at the Rust
parsers in `crates/tailgauge-core/src/` (`status`, `accounts`, `exit_nodes`,
`peer`), the captures in `crates/tailgauge-core/tests/fixtures/`, and Taildrop
in `crates/tailgauge/src/send.rs` / `receive.rs`.

## Logs

| Where | How to read it |
| --- | --- |
| Plasma | `journalctl --user --identifier=plasmashell -f`. `console.log` is filtered out; probe with `console.warn` |
| GNOME | `journalctl --user -u org.gnome.Shell@wayland -f` |
| Omarchy | `qs log --pid "$(pgrep -f 'quickshell -n -p /usr/share/omarchy/shell')" -t 50` |
| Taildrop receiver | `journalctl --user -u tailgauge-receive` |
| The binary | stderr, prefixed `tailgauge:`; panels surface it as `lastError` |

Reloading: Plasma needs its shell restarted (`install.sh` prints the
`app-plasmashell@*.service` unit), GNOME on Wayland needs a new session,
Omarchy needs `omarchy-restart-shell` for QML edits.

## Sources

- `.github/workflows/ci.yml` (jobs `binary`, `frontends`, `helpers`, `coverage`), `.github/workflows/release.yml`
- `scripts/build.sh`, `scripts/install.sh`, `scripts/compat/tailgauge-update`, `systemd/tailgauge-receive.service`
- `.claude/skills/release/SKILL.md`, `.claude/skills/upstream-check/SKILL.md`, `.claude/skills/upstream-check/BASELINES.md`
- `crates/tailgauge/src/project.rs` (distribution tests), `README.md` (Development)

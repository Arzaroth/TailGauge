# Testing

The first five layers run in [CI](../operations.md). The live GNOME Shell
suite is local and opt-in.

| Layer | What it proves | Run |
| --- | --- | --- |
| `specification.rs` | what the panel should say, from real captures | `cargo test` |
| `parity.rs` | no frontend decides what the panel already decided | `cargo test` |
| `e2e.rs` + inner tests | the shipped binary, the CLI surface, distribution | `cargo test` |
| `install.rs` | `install.sh` piped, against a release laid out on disk | `cargo test` |
| `tests/qml`, `tests/gnome` | each frontend's service, and the Plasma popup, against a recorded panel | `tests/qml/run.sh`, `node --test` |
| `tests/gnome/shell` | the extension's menu in a real GNOME Shell | `tests/gnome/shell/run.sh` |
| `tests/zerotier` | not a suite: records the ZeroTier captures from two real nodes | `tests/zerotier/record.sh` (docker) |

The [TUI tests](../../crates/tailgauge/src/tui.rs) render synthetic loading, warning and ready states in memory, including the header at narrow widths.

## Specification (`crates/tailgauge-core/tests/specification.rs`)

The behaviour of `panel_spec` and the parsers, around 130 tests grouped by
banner comments: parsers, sections, machines and search, header / status /
traversal, banner and footer, provider registry, NetBird, the bar, expanded
rows, Headscale, ZeroTier. It resolves panels from captures in
`tests/fixtures/`: `status.json`, `status-light.json` (`--peers=false`), `exit-nodes.txt`, `accounts.json`
(Tailscale), `headscale-status.json`, `headscale-exit-nodes.txt` (a client on
Headscale), `netbird-status.json`, `netbird-status-idle.json`,
`netbird-networks.txt`, and the `zerotier-*.json` captures, at a fixed `NOW`.
When a CLI's shape changes, update the capture first; a suite passing against
a stale capture is how a parser breaks silently. ZeroTier's are re-recorded by
`tests/zerotier/record.sh`: two `zerotier/zerotier` containers, one hosting
the networks on its built-in controller, so no account is needed; it scrubs
the public address ZeroTier reports in `info`.

## Parity (`crates/tailgauge-core/tests/parity.rs`)

Source-grepping guards over the Plasma, GNOME and Omarchy sources (not the TUI):
no user-visible string written in a frontend, no re-derived section visibility,
exit-node list, copy options, status precedence or search haystack, no provider
binary named in an argv, a GNOME slot for every section, every provider's mark
on every desktop, no bar-icon click that toggles a connection, no GNOME header switch that toggles while mirroring the
daemon. Details and the full
list in [panel-spec.md](panel-spec.md).

## The binary (`crates/tailgauge/tests/e2e.rs` and inner tests)

- `e2e.rs` runs `CARGO_BIN_EXE_tailgauge` on a `Machine`: a temp `HOME` whose
  `bin/` holds fake `tailscale` / `netbird` / `zerotier-cli` shell scripts
  that `cat` the core fixtures (the ZeroTier one joins and leaves for real,
  through a marker per network), with `PATH` set to that directory alone (a real `tailscale` once
  answered instead) and the XDG dirs moved inside it. Covers the gather end to
  end: no CLI, a running tailnet, Mullvad regions, the bar, a dead daemon,
  optimistic state, `the_panel_never_waits_on_github`, `ctl` per provider,
  ZeroTier's switch and its remembered networks, renaming a profile (a
  `tailscale-profiles` fake that logs every call and keeps the selected
  profile in a file, so a switch racing a rename shows up in the order), and
  `every_command_the_frontends_invoke_exists`, which greps the frontend sources
  for `tailgauge` argv literals and `_ctl(...)` calls and runs each with
  `--help`. One thing it cannot isolate: NetBird's socket fallback reads the
  real `/var/run/netbird/`, so `a_netbird_without_its_daemon_is_not_asked`
  steps aside on a host whose NetBird listens there.
- Inner unit tests: `main.rs` (alias splicing, update-flag exclusivity,
  `the_installer_the_packages_and_the_updater_write_the_same_aliases`, over
  every file with a `for alias in` loop), `send.rs`,
  `file_select.rs`, `receive.rs`, `ctl.rs` (`rename_in_turn` against a
  recording runner), `tui.rs` (pane building, search, cursor, provider
  choice, renaming), and the distribution tests below.
- **Distribution tests** in `crates/tailgauge/src/project.rs` read
  `release.yml`, the manifests and `scripts/compat/tailgauge-update` as text:
  the published archive names match selvedge's `arch_target()` +
  `ARCHIVE_SUFFIX`, every packaged asset matches an upload glob, the archive
  has `frontends/<id>` for each payload, the plasmoid ships as a zip, the
  Omarchy tarball unpacks under its manifest id (never `omarchy.*`), EGO's
  `version` is an integer, every payload exists and declares the binary's
  version, aliases and legacy names stay disjoint, the 0.4 bootstrap is still
  published and proves the binary before deleting itself, `SHA256SUMS` is taken
  after the last asset and uploaded, `install.sh` reads each payload where
  the Package step puts it, every package puts the payloads where the desktop
  looks (as nfpm `tree`s), points the unit at `/usr/bin` and is built from the
  archive, and the release uploads every package and publishes only after
  `verify`. See [distribution.md](distribution.md).
- The packages themselves are only checked in CI: `release.yml`'s `verify` job
  installs each one in a clean container and runs `scripts/check-package.sh`.
- `tests/install.rs` pipes `scripts/install.sh` into `bash -s` from a temp
  directory, with `PATH=/usr/bin:/bin`, a temp `HOME` and
  `TAILGAUGE_DOWNLOAD_BASE` pointing at a release it builds from
  `CARGO_BIN_EXE_tailgauge` and `sha256sum`: the binary and every alias land,
  and a tampered archive installs nothing.

## Frontend harnesses

- **QML** (`tests/qml/run.sh`): runs `plasma.qml` and `omarchy.qml` in a plain
  `qml` runtime (`QT_QPA_PLATFORM=offscreen`), with `tests/qml/stubs/` standing
  in for Plasma's `plasma5support` DataSource and Quickshell's `Process` /
  `FileView` / `IpcHandler`; the stubs record command lines in
  `Harness/Registry.qml` and let the test answer them. `Check.qml` is the
  framework: `equal` / `ok` / `fail`, `load()` of a single file (a directory
  import would drag in unresolvable desktop modules), `run(fixture, body)` via
  XHR, a 10 s watchdog, and `Qt.exit` as the result. Each harness loads the
  service, feeds it `tests/qml/fixtures/panel.json`, and checks what it parsed
  and what it sends back (Plasma: the `sh -c` quoting of the `--ui` JSON).
  `plasma-view.qml` draws the Plasma popup itself (`FullRep.qml`) offscreen,
  with Kirigami and the Plasma components stubbed over the real QtQuick
  Controls, against the fixture grown to 200 machines: the cursor walked down
  the machines list stays inside the list's visible area, and a machine coming
  or going leaves the list where it was. The popup sits below the pointer's
  resting place, since a row scrolled under it takes the cursor as a hover
  does. Nothing loads the Omarchy panel off its shell; parity holds it to the
  same shapes (`a_machines_list_keeps_its_place_and_shows_the_cursor`).
- **GNOME node tests** (`tests/gnome/*.test.js`): `node --import
  ./tests/gnome/register.js` installs `gi-loader.js`, which answers `gi://Gio`,
  `gi://GLib`, `gi://GObject` with `tests/gnome/mocks/`. They import the
  *built* `panel.js` and `provider.js`, so `scripts/build.sh` runs first;
  `provider.test.js` reads the same `panel.json`. They never load
  `extension.js`.
- `tests/qml/fixtures/panel.json` is a hand-recorded `tailgauge panel --json`
  output (seven sections); nothing regenerates it. A change to the panel JSON
  that the harnesses assert on means re-recording it.

## Real GNOME Shell (`tests/gnome/shell/run.sh`)

The only thing that loads `extension.js`. Builds a Fedora image
(`Containerfile`, Fedora = GNOME - 6, so `--gnome 45` is Fedora 39) with
podman or docker, mounts the built extension, a probe extension
(`probe@tailgauge.test`) and a fake `tailgauge` that `cat`s the panel, and
`boot.sh` starts `gnome-shell --headless --wayland --virtual-monitor` (default
1280x720) under dbusmock'd logind and upower. The probe opens the menu, writes
geometry to `probe.txt` and screenshots top and bottom. Fails when the probe
never finishes, records `error:`, or the shell log shows a JS error from the
extension. Flags: `--live` (serve the installed `tailgauge panel --json`),
`--json FILE`, `--gnome N` (45 or later, default 50), `--monitor WxH`, `--out
DIR`. Exists because GNOME 45 drew every section one pixel tall and no other
test could see it. Run at 45 and 50 after any
`extension.ts` change.

[The QML lint test](../../tests/qml/lint.sh) covers the built Plasma settings file and
missing UI directories. CI installs QtQuick.Shapes for both icon sets. Missing
imports fail even on exit 0, except for the exact KDE, Quickshell and qs modules
used by the frontends. The [JSON checker](../../.repo/qml_lint.py) runs once per file.
Exit codes 1 and 255 require an expected missing module in that file and only
recognized companion warnings. Qt 6.4 reports unclassified warnings in revision 3.
A missing desktop import cannot excuse unrelated binding errors in the same file.
The checker allows known desktop members and delegate diagnostics explicitly.
Qt 6.10 also reports bindings on unresolved objects. Match them to the object
named by the import warning. A misspelled Rectangle property still fails, even
inside a missing Plasma component.
Syntax errors, file access errors and tool diagnostics on stderr fail the check.
Source comments never act as diagnostics.

## Branch checks

Run `mise run check` during development. Run `mise run gate` on committed
changes after fetching the target branch. If `origin/HEAD` is missing or points to the wrong target,
set `BASE_REF` to the remote-tracking ref for the PR target branch. For a PR
that targets `master` on `origin`, run
`BASE_REF=origin/master mise run gate`. Lint runs `pnpm install --frozen-lockfile` if the local TypeScript compiler is missing. The local gate and CI share helper checks for shell syntax,
ShellCheck and executable modes on scripts, gate tasks, repository helpers and the QML lint test. On Linux they also check the systemd unit,
QML syntax, built extension, manifests, versions and settings schemas, then
exercise the GNOME and QML frontends. Linux CI enforces at least 85% Rust line coverage across the workspace. Raise the floor toward 98% as coverage improves.

The gate fails if the branch has no commits beyond the comparison base.
It also fails if the branch exceeds a file limit in
[reviewers.json](../../.repo/reviewers.json). See
[DEC-20261222-d54e8c](../decisions/DEC-20261222-d54e8c-reviewer-file-limits.md).
On a fork, fetch the upstream target and set `BASE_REF` to that ref.
For a full scan without a branch diff, use `mise run audit`.

PRs check mapped contracts and compare security findings with the merge base.
`mise run audit` checks the full history for secrets and the current tree for
security issues. It also lists source changes since each mapped page was edited.
Review those candidates against the tests before changing the documentation.

## PR comparison

The read-only evidence job runs on relevant changes, including drafts.
The workload is **GNOME extension panel tests including Node startup**.
The visual fixture is **GNOME popup with the recorded panel**. The report compares equal viewports and highlights changed pixels.
Rust-only changes use the offline test named in the scenario instead.
The driver compares the unique merge base with the PR head. The artifact keeps
the original base and head IDs and records the merge base as `measured_base`.
Each timed sample has 60 seconds before the driver stops its process group.
CI selects Node 22.23.3 from the project tool configuration.

Both revisions run with the same driver. After warm-up, eleven alternating
runs per revision give median and p95 elapsed time and peak resident memory.
Use the CI summary and the bot's `ci-comparison` artifact for investigation.
These measurements neither approve changes nor trigger OCR.

## Sources

- [Workflow](../../.github/workflows/evidence.yml), [paired measurements](../../.repo/evidence.py) and [workload](../../.repo/scenario.py)

[Gate](../../mise-tasks/gate), [project tests](../../.repo/test),
[helper checks](../../.repo/check-helpers), [asset checks](../../.repo/check-assets),
[QML lint](../../.repo/check-qml), [coverage](../../.repo/coverage), [security workflow](../../.github/workflows/baseline.yml),
[documentation checks](../../.repo/brain.py)

- [`crates/tailgauge-core/tests/specification.rs`](../../crates/tailgauge-core/tests/specification.rs) (`fixture`, `NOW`), `crates/tailgauge-core/tests/fixtures/`
- [`crates/tailgauge-core/tests/parity.rs`](../../crates/tailgauge-core/tests/parity.rs) (`PLASMA`, `GNOME`, `OMARCHY`, `frontends`)
- [`crates/tailgauge/tests/e2e.rs`](../../crates/tailgauge/tests/e2e.rs) (`Machine::with`, `Machine::run`, `every_command_the_frontends_invoke_exists`)
- [`crates/tailgauge/tests/install.rs`](../../crates/tailgauge/tests/install.rs) (`Release::new`, `Release::install`)
- [`crates/tailgauge/src/project.rs`](../../crates/tailgauge/src/project.rs) (`mod tests`, `published_suffixes`), [`crates/tailgauge/src/main.rs`](../../crates/tailgauge/src/main.rs) (`mod tests`)
- [`tests/qml/run.sh`](../../tests/qml/run.sh), [`tests/qml/Check.qml`](../../tests/qml/Check.qml), [`tests/qml/plasma.qml`](../../tests/qml/plasma.qml), [`tests/qml/plasma-view.qml`](../../tests/qml/plasma-view.qml), [`tests/qml/omarchy.qml`](../../tests/qml/omarchy.qml), `tests/qml/stubs/`, [`tests/qml/fixtures/panel.json`](../../tests/qml/fixtures/panel.json)
- [`tests/gnome/register.js`](../../tests/gnome/register.js), [`tests/gnome/gi-loader.js`](../../tests/gnome/gi-loader.js), `tests/gnome/mocks/`, [`tests/gnome/panel.test.js`](../../tests/gnome/panel.test.js), [`tests/gnome/provider.test.js`](../../tests/gnome/provider.test.js)
- [`tests/gnome/shell/run.sh`](../../tests/gnome/shell/run.sh), [`tests/gnome/shell/boot.sh`](../../tests/gnome/shell/boot.sh), [`tests/gnome/shell/Containerfile`](../../tests/gnome/shell/Containerfile), `tests/gnome/shell/probe@tailgauge.test/`
- [`tests/zerotier/record.sh`](../../tests/zerotier/record.sh)

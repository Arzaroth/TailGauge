# Upstream baselines

Rewritten at the end of every `upstream-check` run.

## Last checked: 2026-12-09

| Upstream | Baseline | Notes |
| --- | --- | --- |
| basecamp/omarchy | `e828d50c` on `quattro` (2026-12-09) | Local omarchy is `4.6.0-1`; `omarchy-plugin-validate build/arzaroth.tailgauge` exits 0 against it |
| tailscale/tailscale | `v1.106.4` (2026-12-04) | Local CLI is 1.104.7. Live `Self` carries every field the fixture reads, `switch --list --json` keys unchanged. `exit-node list` not checked live: this tailnet has no exit nodes, and the live `Peer` was null |
| netbirdio/netbird | `v0.85.0` (2026-12-07) | Local CLI is 0.84.1; `status --json` and `networks list` both answer this user and match the fixtures' shape |
| zerotier/ZeroTierOne | `1.16.2` (2026-05-28), `dev` HEAD `899352e3` (2026-07-22) | Newest Docker Hub tag is still `1.14.2`, `record.sh`'s default. No local CLI |
| GNOME Shell | `51.2` | `metadata.json` lists 45 to 51 |
| Plasma | `v6.8.4` | Still the 6.x API |
| selvedge | pinned `v0.8.0`, latest `v0.17.0` | 0.14 to 0.17: brand marks, hourly usage export, macOS `proc::start_time`; no updater fix, no bump needed |
| tsui | `2018695b` on `main` (2026-10-25) | No commits since the last check |
| trayscale | `9519976f` on `master` (2026-12-08) | |
| KTailctl | `290e54bd` on `main` (v0.23.1, 2026-12-07) | |

Checked against TailGauge at `6e880c5` (0.11.0).

## Where we forked from

- Omarchy: the port landed 2026-08-29 (`982b01b`), against omarchy
  `4.0.0.alpha` and `omarchy.tailscale` 1.0.0. The model was their `Model.js`
  of that date plus our own additions; since the Rust port (0.5.0) it lives in
  `crates/tailgauge-core` (`status.rs`, `accounts.rs`, `exit_nodes.rs`,
  `panel.rs`). `tailgauge send` / `tailgauge receive`
  (`crates/tailgauge/src/send.rs`, `receive.rs`) are their
  `omarchy-tailscale-*` scripts with the file chooser and notifier swapped for
  desktop-neutral ones.
- The Omarchy frontend (`omarchy/arzaroth.tailgauge`) landed 2026-09-02 against
  the same shell. It is a third-party plugin and shares no files with theirs
  except the dot-grid icon.

## Backport status (2026-12-09)

The 2026-11-04 backports (GNOME 51, peer key expiry, no-animations mode)
merged in `b188b6f` and shipped by 0.11.0.

### Diverged on purpose: received images still get no notification preview

`d743f8e8` (2026-10-22) reverted the `dc2b1809` change we backported in
`c6ae698`: `omarchy-tailscale-receive` passes `--image` again for image
extensions. Ours keeps `image: None` in `announce`
(`crates/tailgauge/src/receive.rs`). Revisit only if a user asks.

### Backported on `fix/upstream-backports-2`

- **A dangling symlink strands a Taildrop file** (`4574aa8b`). `claim_path`
  tested `exists()`, which follows the link, so a dangling symlink with the
  incoming name kept the file staged forever; it now reads
  `symlink_metadata`.
- **Staging is `0700`** (`4574aa8b`), set again when it already existed.
- **A nickname that mirrors the login yields to the tailnet** (`2d33fd59`).
  This machine's own profile has `nickname == account`.
- Found on the way: NetBird 0.84 listens on `/var/run/netbird/main.sock`, so
  the e2e test for a stopped NetBird met the host's real daemon through the
  instance-directory fallback. It steps aside when one listens.

### In progress on their own branches

- **Rename a connection from the panel** (`3a1ab846`), on
  `feature/rename-connection`.
- **Huge tailnets** (`c872d57c`, `2f5ef897`): light polling while the panel
  is closed and row virtualization, on `feature/light-polling`.

### Verified, no action

- `d756cd8d` (Taildrop clipboard sharing) is a new Omarchy feature built on
  `wl-copy` and their notification actions; nothing in ours to fix.
- `3b717fad` (`--help` on `omarchy-tailscale-send`); `tailgauge send` has
  clap.
- `2f5ef897` also validates `$USER` before `pkexec tailscale set --operator`;
  ours expands `$(id -un)` inside the shell command, so no user-controlled
  string reaches it.
- `shell/Ui`: every component we import only gained properties
  (`BarIconButton` insets, `KeyboardPanel.yielding`, `PanelActionButton`
  `outlined` / `iconSource`, `PanelKeyCatcher.shiftHeld`, `TextField`
  `revealed` / `trailingPadding`). Upstream now runs qmllint in CI
  (`7e2c163e`).
- `PluginRegistry.qml` (`0810fdb9`, `4918a612`, `cbc96b06`): manifest scan
  hardening and parallel startup; validation still passes.
- Tailscale: `c069cc65` / `5e622e4a` add `Protocol` / `LastProtocol` to
  `PeerStatus` (hybrid post-quantum sessions), additive. `8610e7cc`
  (unreleased) keeps prefs on a bare `tailscale up` in `NeedsLogin`, which is
  what `login_plan` runs: it only gets better.
- NetBird 0.82 to 0.85: `2d3c816a` adds IPC authorization and profile
  ownership, deprecating TCP daemon IPC (our socket probe already leaves a
  non-`unix://` address to the CLI). `status` and `networks list` still
  answer this user on 0.84.1; `up` / `down` by a non-owner were not tried.
  `c3c854ca` / `f2745710` moved global flags we never pass.
- ZeroTier: nothing since the last release.
- Peers: trayscale moved to bus-driven refreshes and fixed profile-switch
  races in its LocalAPI layer, which we do not have. KTailctl added a ping on
  peer pages, a settings submenu, and middle click toggles Tailscale again
  (ours cycles the provider on purpose). tsui is quiet.

## Known one-way differences, ours ahead, not to be "fixed" toward upstream

- The panel is resolved in `crates/tailgauge-core` (`panel_spec`) and rendered
  identically by every frontend. Upstream assembles its panel in QML.
- Our panel has a This device section, offline machines, the owner on every
  machine row, a machine search past eight machines, and an update banner.
  None of those exist upstream.
- Cursor traversal is one index into `panel.navigation`. Upstream keeps a
  per-section focus state machine.
- Upstream is translated (`omarchy-i18n`, 50 languages); we are English only.

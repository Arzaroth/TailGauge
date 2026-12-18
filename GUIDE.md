# TailGauge

How TailGauge works lives in `brain/` (start at `brain/BRAIN.md`); this file
holds the rules a change can break. **The brain is load-bearing (hard rule):** a
change that makes a brain doc wrong fixes that doc in the same branch, and an
inconsistency you spot gets fixed with the code as the source of truth. See
"The brain (knowledge base)" below.

## Frontend parity (hard rule)

TailGauge ships one panel on four surfaces. **A user-facing feature lands on
all of them, or it is not done.**

| Surface | Where | Draws the panel |
| --- | --- | --- |
| Plasma | `plasma/org.tailgauge.plasmoid` | yes |
| GNOME | `gnome/tailgauge@arzaroth.github.io` (TypeScript, see below) | yes, as native `PopupMenu` rows |
| Omarchy | `omarchy/arzaroth.tailgauge` | yes |
| TUI | `crates/tailgauge/src/tui.rs` | yes, in tsui's layout rather than the desktops' |

The desktop frontends install separately from the binary, so a gap there is
invisible from the crate that grew the feature.

`crates/tailgauge-core/src/panel.rs` (`panel_spec`) decides **which sections
exist, in what order, when each is visible, which rows it holds, every label and
empty state, and the cursor order**. `tailgauge panel --json --ui '{...}'` is
the one call every desktop renders from; the TUI calls the same functions
in-process. A frontend draws, filters a list by substring as you type, and
hands back the state only it knows (`gather::Ui`). Nothing else. The details
are in `brain/architecture/panel-spec.md`.

This is enforced, not remembered: `crates/tailgauge-core/tests/parity.rs` reads
the frontend sources and fails on each way one has drifted before. The rules
below are the ones with an incident behind them.

- **A frontend never names a provider CLI in an argv.** It runs `tailgauge ctl
  --provider ID ...`; the argv lives on the provider's backend
  (`providers/<id>.rs`, a `Backend` whose optional commands are `None` unless
  that provider has them), while capabilities, narrowed by what the daemon
  reports (`provider_supports`), decide which sections exist. Each service once spelled
  `tailscale` into its commands, which is how a panel could show one provider
  and drive another (0.4.0).
  `no_frontend_names_a_provider_binary_in_an_argv`; a missing capability is a
  `None` argv, refused before anything spawns
  (`a_provider_is_never_asked_for_what_it_does_not_have`).
- **`panel.ts` `SECTION_IDS` lists every section `panel_spec` emits, in
  order.** A section GNOME has no slot for is silently not drawn: GNOME could
  not switch provider or join a network because `providers` and `networks`
  had no slot.
  `the_gnome_extension_has_a_slot_for_every_section_the_panel_emits`.
- **No control is gated on `busy`.** A background poll is nearly always in
  flight, and the header switch could not be clicked while it ran.
  `no_frontend_gates_a_control_on_background_work`,
  `the_switch_stays_enabled_while_a_background_poll_runs`.
- **An absent `active` in `--ui` means "ask the daemon"; `false` means "the user
  just turned it off".** Conflating them is a switch that takes a round trip to
  move, or a panel that never shows itself connected; the QML harness found the
  first on all three desktops (0.5.0).
  `the_optimistic_toggle_is_absent_rather_than_false`,
  `a_click_shows_what_was_asked_until_the_daemon_agrees`.
- **A refresh asked while a poll is in flight is queued, never dropped, and an
  answer asked for another provider is never drawn.** A poll is nearly always
  in flight, so a provider switch went unanswered until the next tick while
  the poll it raced drew the old provider's panel under the new one's name.
  Each service records the provider it asked for and runs the queued refresh
  when the poll lands. The QML harnesses and `provider.test.js` switch
  mid-poll.
- **Search keys come lowercased from the core; a frontend only tests the
  substring.** The panel call once took the machine and region queries, so
  every keystroke rebuilt the panel; since 0.5.0 the core hands each searchable
  row its `searchKey` and the panel stays the same object from one keystroke to
  the next.
  `no_frontend_assembles_its_own_search_haystack`,
  `both_searches_ignore_case_in_the_query_and_in_what_they_match`.
- **QML never hands the panel's arrays to a `Repeater`.** `panel` is a new
  object on every answer, so a Repeater rebuilt every row, destroying the
  search field being typed into. Counted models and `syncRegistration()`
  instead. `no_qml_frontend_rebuilds_its_rows_just_to_redraw_them`,
  `every_frontend_keeps_its_search_field_across_a_redraw`.
- **Mirroring the daemon onto a switch never fires its handler.** GNOME 47+
  emits `toggled` from `setToggleState` as well as from a click, so syncing the
  header switch toggled the connection and the next poll flipped it back: an
  on/off loop on Fedora bad enough that a user disabled the extension (every
  release through 0.8.0). The extension blocks the handler around the call.
  `the_gnome_switch_mirrors_the_daemon_without_toggling_it`.
- **A GNOME click acts on the row as it is now.** The menu rebuilds only when
  the set of row ids changes, and a click bound to the row its item was built
  from left a ZeroTier network the user had already left, instead of joining
  it back: joining or leaving keeps the id. `_applyRow` refreshes `item._row`
  and every handler reads it. `a_gnome_click_acts_on_the_row_as_it_is_now`.
- **Plasma draws panel text as plain text.** `Label` and `Heading` render
  rich text by default, a network's name is whatever its owner chose, and a
  ZeroTier controller's `<img>` in one was fetched on every redraw (found in
  review). `every_plasma_label_draws_panel_text_as_plain_text`.
- **A closed panel asks light, an absent `closed` means the whole panel, and
  a light answer is never drawn on an open panel.** On a tailnet of
  thousands, every background poll read and printed every peer (13 MB, 180 ms
  at 4,000) for a bar icon that needs none of them; upstream Omarchy hit it
  first. A frontend that has not learned the flag must keep its full panel,
  and a light poll landing just after the panel opens would empty its machine
  list. Each service sends `closed: !attentive`, refreshes on opening, and
  drops `light` while attentive. A light read that names an exit node with no
  remembered name is read in full, or the tooltip would lose it.
  `every_frontend_asks_for_a_light_panel_while_it_is_closed`,
  `a_frontend_that_never_says_its_panel_is_closed_gets_the_whole_panel`,
  `a_closed_panel_reads_in_full_an_exit_node_it_has_no_name_for`; the QML
  harnesses and `provider.test.js` open mid-light-poll.
- **No frontend builds a row for every machine up front.** Plasma took 11 s
  and 4,013 row views to open on 4,000 machines. The QML panels put rows past
  `listStart` in a `ListView`, GNOME builds machines in batches as it scrolls,
  the TUI draws `visible_window`. The QML lists hold a `ListModel` grown at
  its end, since a count as a model threw the list to its top on every
  machine that came or went, and are asked to show the cursor's row whether
  or not they built it, since a built row can still be clipped (both found in
  review). `no_frontend_builds_a_row_for_every_machine_up_front`,
  `a_machines_list_keeps_its_place_and_shows_the_cursor`, `plasma-view.qml`.
- **Every subcommand a frontend spells exists.**
  `every_command_the_frontends_invoke_exists` (e2e).
- **What an older frontend would misdraw is opted into.** Desktop frontends
  update apart from the binary: a 0.11.0 GNOME turned a connection carrying a
  `rename` action into an empty submenu that no longer switched profile, and
  0.11.0 Plasma and Omarchy opened a copy menu for it (found in review). Each
  frontend lists what it draws in `--ui`'s `features`, and the core emits a
  new row action, kind or field only when the list names it.
  `a_frontend_that_does_not_ask_for_a_rename_gets_the_rows_0_11_0_drew`,
  `every_frontend_asks_for_every_feature_the_panel_offers`.

### The bar icon describes the machine

The bar icon and tooltip describe every installed provider, so a click on it
never toggles a connection: it toggled a provider you could not see and left
the icon lit while the other stayed up (0.4.0). Right click on Omarchy and
middle click on Plasma and GNOME cycle the provider instead. GNOME's middle
click kept calling `toggleTailscale` until a test looked at the click side.
`the_bar_icon_describes_the_machine_not_the_panel_view` covers the icon,
`no_click_on_the_bar_icon_toggles_a_connection` (`parity.rs`) the click
handlers on all three desktops.

**Every provider has its mark on every desktop.** A provider a desktop has no
mark for falls back to Tailscale's dots, and the parity check named NetBird
alone, so ZeroTier's first commits would have passed it drawn as Tailscale.
`every_desktop_draws_the_bar_as_the_provider_the_core_names` walks
`PROVIDERS`.

### The GNOME extension is compiled

Edit the `.ts` sources, never the copies under `build/`. `panel.ts` declares
the JSON the binary sends by hand: change a Rust panel struct and change it
too.

**GNOME 45 is a different shell.** Its `St.ScrollView` is an `St.Bin`; tell it
apart by `vadjustment`, never by `add_actor` (an extension that polyfills
`add_actor` sends 46-50 down the 45 path). Every section once drew one pixel
tall on 45. No CI test sees this: run `tests/gnome/shell/run.sh --gnome
45` (and a recent one) on any `extension.ts` change that touches layout.

**GNOME 50 pads status icons sideways.** Its theme gives `system-status-icon`
horizontal padding, which left the 16px bar icon 4px to paint in: it drew as a
flat line through 0.9.1. `stylesheet.css` zeroes it with a selector that
outranks the theme's, and the shell probe fails with "the panel icon is drawn
squashed" when the icon's content box shrinks again.

`scripts/build.sh` refuses to package the extension without compiled schemas:
GNOME reads the schema source the moment `schemas/` exists, and a half-built
directory is worse than none (0.3.4).

## Freshness: no daemon

TailGauge runs no service to draw. Each frontend arms `tailgauge watch 300`,
polls on its refresh interval (3 s while the panel is open), and refreshes once
600 ms after a command. `watch` covers every installed supported provider
(Tailscale on the IPN bus when it has one, the rest polled every 2 s) and exits
**0 on a change, 2 on expiry, 1 when no supported VPN CLI is installed**;
frontends refresh only on 0: the shell watcher it replaced always reported
expiry, so changes never reached the panels.
`a_change_exits_zero_and_an_expiry_does_not`,
`watch_on_a_quiet_netbird_expires_rather_than_giving_up`. See
`brain/architecture/overview.md`.

**A NetBird with no daemon behind its socket is not asked.** Its CLI redials a
socket nothing listens on for ten seconds before failing, and every panel
polls every installed provider, so an installed but stopped NetBird made
every panel call, Tailscale's included, take ten seconds.
`gather::status_output` resolves the socket the way the CLI does
(`NB_DAEMON_ADDR`, `WT_DAEMON_ADDR`, then the single `.sock` in
`/var/run/netbird/` when the configured one is missing) and connects to it;
only a missing socket or a refused connection skips the CLI, so a stale
socket file counts as down, and a permission error or a full backlog is left
to the CLI. The connect is non-blocking: a blocking one hangs on a full
backlog. The
e2e machines listen on a real socket;
`a_netbird_without_its_daemon_is_not_asked`,
`a_netbird_that_died_without_removing_its_socket_is_not_asked`.

**A status read is cut off after five seconds.** Every panel call waits on
every installed provider, and a frozen `zerotier-one` makes `zerotier-cli`
wait 60 s, so one hung daemon held Tailscale's panel, a provider switch and
`watch` for a minute (found in review). `gather::run_bounded` kills a read
still running at `READ_LIMIT` and reads it as failed, draining both pipes so a
large answer cannot stall it. `a_read_that_hangs_is_cut_off_and_reads_as_failed`.

## ZeroTier is switched by its networks

ZeroTier has no `up` / `down`: on is joined to any network, and the switch
leaves them all and joins back what it took, from the networks remembered in
`$XDG_STATE_HOME/tailgauge/networks-zerotier.json`. See
`brain/features/zerotier.md`.

- **A network left from its row is not `wanted`, and only the user and the
  switch set `wanted`, under a lock.** Without the flag, turning the switch
  off and on rejoined a network the user had just left by hand (found driving
  a real node); with it, a panel poll whose snapshot predated the leave
  wanted it again (found in review). A poll only adds networks it has not
  seen. `a_zerotier_network_left_by_hand_stays_listed_and_out_of_the_switch`,
  `the_switch_brings_back_what_it_took_and_not_what_was_left_by_hand`,
  `a_poll_adds_what_it_sees_and_never_wants_what_was_left`.
- **A peer with no live path and no measured latency is not a machine.**
  `zerotier-cli peers` also lists infrastructure the node has only heard of as
  `LEAF`s; the second recording put two of them in the machines list.
  `only_reachable_leaves_are_machines_and_a_preferred_path_is_direct`.
- **A CLI that refuses the user is access denied, not a stopped service.**
  The service token is root's; `is_access_denied` tells the refusal apart from
  "connection failed", so the panel offers to copy the token instead of
  reading as off. `a_zerotier_that_refuses_this_user_offers_to_let_them_in`.
- **Root only reads the token; the user writes it.** `ctl authorize` first
  ran `pkexec install` onto `~/.zeroTierOneAuthToken`, and root's `install`
  follows a symlink planted there into any directory, `/etc/cron.hourly`
  included (found in review). `only_the_read_of_the_token_runs_as_root`.
- **Its captures come from `tests/zerotier/record.sh`**, two real nodes in
  containers with no account; re-record rather than hand-edit them, and keep
  the public-address scrub.

## Renaming a connection borrows its profile

`tailscale set --nickname` names only the selected profile, so `ctl
rename-account ID -- NAME` switches to another, names it and always switches
back, reporting the first failure. See `brain/features/accounts.md`.

- **Every profile change queues on the profile lock.** A switch, an exit
  node or the header switch landing between a rename's two switches acts on
  the borrowed profile, or is undone by the switch back (upstream Omarchy,
  2026-11, guarded it in its one frontend; `up` and `down` were left out
  until review). `switch-account`, `exit-node`, `rename-account`, `up`,
  `down` and `toggle` hold `profile-<provider>.lock` in the cache directory,
  so the second waits. A flock is per open file, so a command holding it
  never calls another that takes it (`toggle` calls the `_holding_the_lock`
  halves). An unattended `up` lets go once its login URL is out: held to
  the end, a login left in the browser kept `down` waiting on the user
  (found in review). A rename that cannot take the lock refuses rather than
  borrow a profile unguarded.
  `a_switch_asked_while_a_rename_is_away_waits_for_it_to_come_back`,
  `the_switch_flipped_while_a_rename_is_away_waits_for_it_to_come_back`,
  `a_login_left_waiting_does_not_hold_the_switch`,
  `a_rename_without_the_profile_lock_runs_nothing`.
- **The name is one argv element after `--`**, never a shell line, and the
  editor draws from a draft held above the row, or a poll's redraw takes what
  was typed. `every_frontend_renames_a_connection_and_keeps_the_draft_across_a_redraw`.

## One binary, many names

Every job is a subcommand of `tailgauge`; a `tailgauge-<sub>` symlink per
subcommand keeps old key bindings working, turned into the subcommand by
`splice_alias`.

- **A new subcommand gets its alias in every list: `ALIASES` (`project.rs`),
  the `for alias in` loops of `scripts/install.sh`, `scripts/package.sh`,
  `scripts/check-package.sh` and both PKGBUILDs, and `ALIASES=(...)` in
  `scripts/compat/tailgauge-update` (the 0.4.0 bootstrap).** Each list was
  only checked against the subcommands, so an alias added to `install.sh` alone
  existed on a fresh install and vanished on the first `--update`.
  `the_installer_the_packages_and_the_updater_write_the_same_aliases`,
  `every_alias_names_a_subcommand_the_binary_has`; the bootstrap is held only
  by a substring check in
  `the_bootstrap_downloads_an_archive_the_release_publishes`, so check its
  array by eye.
- **Updating is a flag, `--update`, and has no alias.** `tailgauge-update` is
  the old shell updater's name; the binary refuses it and an update removes
  it.
- **Notification text always follows `--`.**
  `the_message_is_never_read_as_options`.

## Releases cannot strand an install

- **`helpers.tar.gz` and its bootstrap stay published, under that name.** A
  0.4.0 install updates by fetching exactly that asset; 0.5.0 dropped it and
  left those installs with a panel calling a binary nobody had installed
  (fixed in 0.5.1).
  `the_release_still_publishes_the_helpers_asset_older_installs_ask_for`,
  `the_bootstrap_downloads_an_archive_the_release_publishes`.
- **Every version agrees.** The workspace `Cargo.toml`, the plasmoid
  `metadata.json`, the extension `metadata.json` (`version-name`, plus the
  integer `version` EGO wants) and the Omarchy `manifest.json`. A tag is never
  moved, so a forgotten file costs a patch release.
  `every_payload_declares_the_same_version_as_the_binary`,
  `the_release_refuses_a_tag_the_manifests_disagree_with`,
  `the_extension_carries_the_integer_version_ego_expects`, and CI's "Check the
  versions agree". The release skill lists every place the version lives.
- **The release asset names are selvedge's.** The distribution tests in
  `project.rs` compare the workflow against `arch_target()`, not against a
  second copy of the name.

## Packages

`scripts/package.sh` (nfpm) and the PKGBUILDs install what the release archive
carries, system-wide. `scripts/check-package.sh` is what each one must pass on
a clean distribution, and the release does not publish until it has.

- **The release binary is static musl.** Built against the runner's glibc, the
  C under rustls asked for 2.38, and the 0.6.2 binary would not start on Debian
  12 or Ubuntu 22.04. The binary job refuses one that links a shared library.
- **A directory goes into nfpm as `type: tree`.** A plain directory source
  flattens it: the plasmoid lost `contents/ui/` and the extension its compiled
  schemas, and the package still built.
  `every_package_puts_the_desktop_payloads_where_the_desktop_looks`.
- **Each packager points the Taildrop unit at `/usr/bin`.** The unit runs
  `%h/.local/bin/tailgauge`, where `install.sh` puts it, and every packager
  rewrites that one line with the same `sed`.
  `every_package_points_the_taildrop_unit_at_usr_bin`.
- **`verify` imports `packaging/tailgauge.asc` before it installs the `.rpm`.**
  Fedora's rpm once let a signature by an unknown key through; when
  `fedora:latest` stopped (`NOKEY`), the 0.8.1 tag failed to publish.
- **A pull request's `.rpm` installs with `--nosignature`, a release's never.**
  The rehearsal has no signing key, and `fedora:latest` moved to rpm 6.1,
  which refuses an unsigned package outright; every pull request touching the
  release paths went red (0.10.0). `verify` passes the flag only when
  `dist/SHA256SUMS.asc` is missing, so a signed release is still installed
  with every check.
- **No package installs the Omarchy widget.** The shell loads third-party
  plugins from `~/.config/omarchy/plugins/` only.
- **`packaging/tailgauge.asc` being committed is what turns signing on**, and
  with it a release without `TAILGAUGE_GPG_KEY` refuses to publish. The key
  itself lives in `~/.config/tailgauge/`, never in the tree.

## The updater is a crate, and it is not in this repository

Fetching a release, replacing the binary and reinstalling frontend payloads is
[selvedge](https://github.com/Arzaroth/selvedge), pinned to a tag and shared
with TokenGauge. A fix to that machinery is a selvedge release and a bump here,
not a patch in this tree. To work on both, copy `.cargo/config.toml.example` to
`.cargo/config.toml` (gitignored). See `brain/architecture/distribution.md`.

## Tests

- **e2e fakes run on an isolated `PATH`.** `crates/tailgauge/tests/e2e.rs`
  runs the real binary with `PATH` set to the fake `tailscale` / `netbird` /
  `zerotier-cli` scripts and nothing else, so a real CLI on the machine can never answer
  instead of the fixture. Keep it that way.
- `specification.rs` resolves whole panels from recorded daemon output with a
  fixed `now`; a new behaviour gets a case there against a fixture, not a
  hand-built `PanelState` alone.
- Plasma filters `console.log` out of the journal; a temporary probe uses
  `console.warn`.

## The brain (knowledge base)

`brain/` is the committed knowledge base describing how TailGauge works:
architecture, features, decisions, glossary. It exists so a developer or AI can
understand the project **without reading the source**. `brain/BRAIN.md` is the
entry index - it links to the `architecture/` and `features/` sub-indexes, which
link to leaf docs. Read it before hunting for where something lives, and
navigate via the indexes rather than grepping the whole tree. The `brain` skill
is the procedure.

- It is load-bearing: keep it TRUE to the code. When a change makes a brain doc
  wrong, fix the doc in the same branch, as its own docs layer on top of the
  behaviour commit.
- The code is the source of truth. If the brain disagrees with reality, reality
  wins: correct the brain.
- New feature -> add `brain/features/<name>.md`, plus a row in
  `brain/features/index.md` and the features table in `brain/BRAIN.md`. New
  cross-cutting subsystem -> add or update a `brain/architecture/*.md` and its
  index rows.
- Capture the WHY as a record in `brain/decisions/` with
  `mise run decision new <slug>` (append `--adr` for a decision with real
  alternatives) and new or renamed terms in `brain/glossary.md`,
  with an `Avoid:` list, as they happen.
- A new rule a future change could break, with the incident that taught it,
  goes in the matching section of this file; the brain doc links to it rather
  than repeating the incident.
- Don't restate code: cite source paths, end every leaf with `## Sources`, and
  cross-link sibling docs with relative markdown links. Dense, skimmable,
  present tense, no em-dashes.

## Conventions

- Commit subjects start with the branch name in brackets:
  `[feature/x] feat(scope): ...`. Branches are layered: mechanical, then
  behaviour, then tests and docs, each commit green on its own.
- The gate is all of `.github/workflows/ci.yml`; run it before a push. See the
  `release` skill for the platform-specific checks.
- User-visible changes go in `CHANGELOG.md` `[Unreleased]` and, where a
  setting, flag or behaviour is described there, `README.md`.
- No em-dashes in docs, comments or commit messages.

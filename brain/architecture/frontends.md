# Frontends

The three desktop surfaces, plus the TUI. Everything a user reads comes from
[panel-spec.md](panel-spec.md); a frontend owns chrome, the search substring
test, and the state only it knows. A user-facing feature lands on all three
desktops (and the TUI) or it is not done, and `parity.rs` fails the build when a
desktop starts deciding something the panel already decided.

| Surface | Where | Toolkit | Calls the binary through |
| --- | --- | --- | --- |
| Plasma | `plasma/org.tailgauge.plasmoid` | QML, Plasma 6 (`X-Plasma-API-Minimum-Version` 6.0) | `Plasma5Support.DataSource`, `executable` engine, `sh -c` command lines |
| GNOME | `gnome/tailgauge@arzaroth.github.io` | TypeScript compiled to GJS, `shell-version` 45 to 51 | `Gio.Subprocess` on `sh -c '<PATH>; exec "$@"' sh argv...` |
| Omarchy | `omarchy/arzaroth.tailgauge` | Quickshell QML plugin (`kinds: ["bar-widget"]`) | `Quickshell.Io.Process` argv, `Quickshell.execDetached` |
| TUI | `crates/tailgauge/src/tui.rs` | ratatui + crossterm | in-process `gather::panel_state` + `panel_spec` |

## What every desktop does the same way

Each has one service file that owns the subprocesses (`ProviderService.qml`,
`provider.ts`, `Service.qml`) and a view that draws (`FullRep.qml` +
`PanelRowView.qml`, `extension.ts`, `Panel.qml`). The service:

- **Asks.** `refresh()` runs `tailgauge panel --json --ui <json>` where the JSON
  is `_ui()`: shown provider, `busy`, `updating`, `version`, `actionStatus`,
  `lastError`, the in-flight ids, `features` (what it can draw,
  [panel-spec.md](panel-spec.md#the---ui-state-a-frontend-hands-back)),
  `active` only while an optimistic toggle is pending, merged with the view's `ui` (`recentRegions`, `mullvadPickerOpen`,
  `expandedPeerId`, `phraseIndex`), and `closed: !attentive`. Assigning `ui` re-asks at once (`onUiChanged`
  on the QML services, the `set ui` accessor in `provider.ts`). GNOME's
  `_pushUi` always sends `mullvadPickerOpen: true` and never sends
  `expandedPeerId`. The answer
  is push-assigned to `panel`; output without a `header` is ignored and the last
  good panel stays. One panel call runs at a time: a `refresh()` asked during
  one sets `_refreshAgain` and runs when it lands, after that answer is taken
  so it does not carry an override the answer settled, and an answer is dropped when
  `activeProviderId` has moved since it was asked (`_askedProviderId`, the
  `asked` closure in `provider.ts`), so a switch mid-poll never draws the old
  provider.
- **Asks light while closed.** A closed panel sends `closed: true` and draws
  the light answer (the bar, the header, no machines). An answer with
  `light: true` is never drawn while `attentive`: opening asks again at once
  (the `attentive` setter in `provider.ts`, `onAttentiveChanged` in the QML
  services), queued behind the light poll in flight, so the machines arrive
  with the first whole answer and are never emptied by a light one
  ([decision 0013](../decisions.md#0013-a-closed-panel-is-read-light-and-the-core-says-so)).
- **Skips an answer it has already drawn.** `_drawn` holds the text of the
  answer last assigned; the same text again is not parsed (a 4,000-machine
  panel is 13 MB of JSON), only checked against `_desired`. A local patch
  (`_showOptimistically`) or a provider switch clears it.
- **Acts** only through the binary: `_ctl(kind, action, extra)` runs what
  `_ctlArgv(action, extra)` builds,
  `tailgauge ctl [--provider <id>] <action>` (`up`, `down`, `switch-account`,
  `rename-account <id> -- <name>`, `exit-node --peer <payload>`, `select-network <id> [--leave]`, `authorize`);
  copy is `tailgauge copy <text>`, send is `tailgauge send --peer <payload>`,
  URLs go to `xdg-open`, updates are `tailgauge --check-update [--force]` and
  `tailgauge --update`. One command per kind runs at a time; a second of the
  same kind is dropped, except a rename, which waits in `_renames` and runs
  when the one before it ends.
- **Shows a click on the same frame.** `_showOptimistically` patches only the
  header (`toggleChecked`, `dimmed`, `crossed`), shallowly so `sections` stays
  the same array and nothing rebuilds; `_desired` (-1, 0, 1) is sent as `active`
  until the binary's header agrees.
- **Keeps fresh** with the three clocks in [overview.md](overview.md): `tailgauge
  watch 300` re-armed after 250 ms or backed off 30 s, a poll at the configured
  interval (3 s while `attentive`, i.e. open, light while not), a 600 ms settle refresh after a
  command, and `--check-update` every six hours.
- **Persists** the shown provider and the recent Mullvad regions (five, chosen
  one first) in the desktop's own settings.
- **Switching provider** blanks the panel to the empty one before re-asking, so
  one provider's machines are never listed under the other's name.
- **Reads its own version** from the manifest it shipped with and sends it, so
  the footer can show widget and binary skew.
- **Keys**, resolved against the focused row: `t` toggle, `r` refresh, `c` /
  `n` / `d` copy IP / name / DNS on a row with copy options, `s` send on a row
  carrying the `send` action. Plasma and Omarchy also move a cursor through
  `panel.navigation` with `j` / `k` and the arrows; GNOME leaves arrows and Enter
  to `PopupMenu`. See [../features/keyboard.md](../features/keyboard.md).

## The bar icon

It draws `panel.bar` (connected, crossed, warning badge) and its tooltip is
`bar.tooltip`, so it describes the machine, not the provider shown. The mark is
`bar.providerId`'s: Tailscale's dot grid, NetBird's (`NetBirdIcon.qml` on
Plasma and Omarchy, `NETBIRD_PATHS` drawn with cairo on GNOME) or ZeroTier's
(`ZeroTierIcon.qml`, a `PathSvg` filled by winding; `drawZeroTier` from its
shapes on GNOME). NetBird's disconnected slash runs the other way so the mark
does not swallow it; ZeroTier's filled square would swallow any slash, so it
sits in a band cleared out of the mark on GNOME and drawn in the background
colour on Plasma and Omarchy. The QML marks set `strokeWidth: -1`: Qt 6.6's
software renderer strokes a zero width in white. A provider with no mark of
its own would fall back to the dots, so parity requires every provider's on
every desktop. Omarchy's hero is the same `TailGaugeIcon`, as Plasma's is.
Plasma draws every panel label as `Text.PlainText`: a network's name is its
owner's to choose, and rich text fetched an `<img>` in it
(`every_plasma_label_draws_panel_text_as_plain_text`).
`bar.badge` is drawn raised to the right of the mark, never over it: inside
`TailGaugeIcon.qml`'s width on Plasma and Omarchy (Omarchy keeps the mark
centred in its slot and lets the count hang out), as the `tailgauge-panel-count`
label on GNOME. `every_desktop_draws_the_bar_as_the_provider_the_core_names`
holds all three to it.

| | Left | Middle | Right |
| --- | --- | --- | --- |
| Plasma (`CompactRep.qml`) | open / close the popup | cycle provider (`root.cycleProvider`) | Plasma's applet menu: `toggleHint` entry and Refresh (`Plasmoid.contextualActions`) |
| GNOME (`extension.ts`) | open the menu (`PanelMenu.Button`) | cycle provider (`_cycleProvider`) | opens the menu |
| Omarchy (`Panel.qml` `BarIconButton`) | open / close the panel | refresh | cycle provider |

Cycling walks the rows of the `providers` section and does nothing with fewer
than two. No bar click turns a connection on or off:
`no_click_on_the_bar_icon_toggles_a_connection` (`parity.rs`) reads each
desktop's click handler and fails if it calls `toggleTailscale` or stops
calling `cycleProvider`. GNOME's middle click toggled the active provider until
that test existed.

## Plasma

- `main.qml` (`PlasmoidItem`) wires `ProviderService` to
  `Plasmoid.configuration` (`activeProvider`, `refreshIntervalSec`,
  `recentMullvadRegions`, `showStatusInPanel` in `contents/config/main.xml`),
  sets `attentive: root.expanded`, `version: Plasmoid.metaData.version`, and
  builds the tooltip: `bar.tooltip`, then `lastError`, then `Exit node: %1`
  from `bar.exitNode`, which a closed (light) panel carries too; a binary
  older than the widget sends no `exitNode`, and then the current
  `exitNode` row names it (`currentExitNodeRow`). `ConfigGeneral.qml` exposes the refresh
  interval (5 to 3600) and showing the machine name next to the icon.
- `ProviderService.qml` imports no plasmoid module, so `tests/qml/plasma.qml`
  can load it with `Plasma5Support` stubbed. The executable engine takes a
  command line with no stdin, so every argv goes out shell-quoted
  (`_quote`, `_command`), and each run gets a `# tailgauge-<seq>` suffix because
  the engine keys a source by its command line. `busy` counts only user kinds
  (`action`, `switch`, `exitNode`, `network`, `operator`, `applyUpdate`).
- `FullRep.qml` draws sections through a counted Repeater
  (`model: full.panel.sections.length`) so a new panel object does not destroy
  the delegate holding a search field. Each section's rows go through the
  inline `component RowGroup`: the rows before `listStart` (the search field's
  neighbours) through a counted Repeater, the rest through a `ListView` capped
  at `gridUnit * 20` whose delegate reads `rows[listRows[index]]`, so only the
  rows in sight exist (4,000 machines: 31 row views instead of 4,013). Its
  model is a `ListModel` (`rowSlots`) that `fitSlots` grows and shrinks at
  its end, since a count as a model resets the list to its top whenever a
  machine comes or goes. `registerList` keeps each list, and
  `scrollCursorIntoView` asks every list to `reveal(id)` the cursor's row
  (`positionViewAtIndex(..., ListView.Contain)`) before it scrolls the popup,
  built or not: a row built in the list's cache can still be clipped by it. `PanelRowView.qml` keeps row
  registration alive with `syncRegistration()`. Copy options open a popup menu.
- Global shortcut: none in the widget; bind `tailgauge-ctl toggle` as a custom
  command in System Settings.
- Logs: `journalctl --user --identifier=plasmashell -f`; `console.log` maps to
  `qDebug` and is filtered, so probe with `console.warn`.

## GNOME

- `panel.ts` is the hand-written contract (`Panel`, `PanelRow`, `Ui`,
  `Payload`), plus `SECTION_IDS`, `emptyPanel()` (status `Checking…`),
  `panelHasRow`, `mullvadRegionKey`, `pushRecentMullvad`. It is the one frontend
  where the panel shape is type-checked.
- `provider.ts` `ProviderService` is a `GObject` emitting `changed`; the clocks
  are `ATTENTIVE_INTERVAL_SEC` 3, `DELAYED_REFRESH_MS` 600, `ACTION_STATUS_MS`
  2200 (clears the progress line), `WATCH_TIMEOUT_SEC` 300, `WATCH_REARM_MS`
  250, `WATCH_BACKOFF_MS` 30000, `UPDATE_CHECK_MS` six hours.
- `extension.ts` `TailGaugeIndicator` (`PanelMenu.Button`): a
  `PopupSwitchMenuItem` header, a status line, one separator plus section per
  `SECTION_IDS` inside a scroll view sized to the work area, then Refresh
  (labelled from `header.actions`), Settings and the footer. Rows with
  children, copy options or actions become submenus; machines and the Mullvad
  picker are submenus. Machines are built `MACHINE_BATCH` (50) at a time:
  `_fillMachinesNearEnd`, on the scroll adjustment's `value` and `upper`,
  queues `_fillMachines` on idle as the view nears the end, a rebuild keeps
  the count already built, and a search builds what it needs to show its
  matches. A poll that changes which machines the query leaves, so the rows
  built are no longer its first ones, rebuilds as many as were built
  (`builtPrefixHolds`). The Mullvad picker is filled as it is built; every
  other submenu is a placeholder until first opened (`_fillSubmenu`).
  The menu rebuilds only when `_signatureOf(panel)`
  changes; typing filters by hiding rows (`_applySearch`), never by
  rebuilding the menu. The machine search is the exception within its
  section: a new machine query destroys the machine items built and fills a
  new batch of its matches (`_fillMachines`). A redraw (`_applyRow`) refreshes each item's `_row`, and every
  click, copy and send reads it: a network joined or left keeps its id, so a
  click bound to the row it was built from left it again
  (`a_gnome_click_acts_on_the_row_as_it_is_now`). `_syncHeader` mirrors `toggleChecked` onto the switch with its
  `'toggled'` handler (`_headerToggledId`) blocked: GNOME 47+ emits `toggled`
  from `setToggleState` too. Opening the menu sets `attentive`, scrolls to the
  top, refreshes and starts the phrase tick (`PHRASE_INTERVAL_MS` 2800).
- `TailGaugeIcon` draws the mark natively on an `St.DrawingArea`; with
  `show-status-in-panel` the header title sits beside it.
- Settings: GSettings schema `org.gnome.shell.extensions.tailgauge`
  (`refresh-interval`, `show-status-in-panel`, `toggle-shortcut`,
  `active-provider`, `recent-mullvad-regions`), edited in `prefs.ts` (Adwaita:
  name in panel, refresh interval, shortcut capture, clear recent regions). The
  toggle shortcut is registered with `Main.wm.addKeybinding` and calls the
  indicator's `toggle()`, which is `toggleTailscale()`: that returns early
  unless the binary has answered a panel, then spawns `tailgauge ctl` through
  `_ctl`. Without the binary the key does nothing.
- Shell differences, probed at run time rather than by version number: `box()`
  sets `orientation` where GNOME 48 dropped `vertical`; `scrollView()` uses
  `add_actor` on GNOME 45, where `St.ScrollView` is an `St.Bin` without a
  `vadjustment`, and `child` from 46 on (setting `child` on 45 drew the section
  one pixel tall, the GNOME 45 scroll fix). `tests/gnome/shell/run.sh --gnome 45` checks
  this in a real headless shell; it is local, not CI.
- GNOME 50's theme pads `system-status-icon` sideways, which shrank the bar
  icon's content box to 4x16 so it drew as a line. `stylesheet.css` zeroes the
  padding on `.tailgauge-icon`; the shell probe records the icon's content box
  and fails when it is drawn squashed.
- Build: `tsc -p tsconfig.gnome.json` emits to `build/.ts/gnome`;
  `scripts/build.sh` copies the `.js` over the `.ts` into
  `build/tailgauge@arzaroth.github.io`, compiles the schemas with
  `glib-compile-schemas --strict` (refusing to package without them) and zips
  it. Edit the `.ts`, never `build/`. `metadata.json` carries an integer
  `version` for EGO and `version-name` for the footer.
- Logs: `journalctl --user -u org.gnome.Shell@wayland -f`.

## Omarchy

- `Panel.qml` is a `qs.Ui` `Panel` with `moduleName` and `ipcTarget`
  `arzaroth.tailgauge` (`manageIpc: false`). Its `IpcHandler` answers
  `omarchy-shell arzaroth.tailgauge <open|close|show|hide|toggle|refresh|up|down|toggleTailscale|status|diagnose>`;
  `diagnose` returns the shown provider, header, tooltip and each section's
  visibility and row count as JSON.
- `Service.qml` runs one `Process` per command kind (an `Action` component
  that clears its in-flight id on exit) and `execDetached` for copy, send and
  `xdg-open`. Its `busy` covers `actionProc`, `switchProc`, `exitNodeProc`,
  `selectNetworkProc` and `operatorProc`.
  It reads its version from `manifest.json` with a `FileView` and refreshes
  once that loads.
- Settings live inline on the widget's entry in `~/.config/omarchy/shell.json`;
  `persistSetting` writes `activeProvider` and `recentMullvadRegions` back with
  `bar.shell.updateEntryInline`. The manifest's `barWidget.schema` exposes only
  `refreshIntervalSec`.
- `Panel.qml` draws rows through the same `RowGroup` split as Plasma's
  `FullRep.qml` (a counted Repeater up to `listStart`, then a `ListView`
  capped at `Style.space(300)`), with the same `rowSlots` model and the same
  `reveal` on the cursor.
- Keys go through a `PanelKeyCatcher` that blocks while the copy menu is open or
  when it is not focused, so search fields receive `h`, `j`, `k`, `l`, `x` and
  letters intact. Tab switches between bar panels.
- It draws `glyph`, not `icon`, so account rows (which carry no glyph) show
  bare. Colours come from the bar (`bar.foreground`, `bar.urgent`); a status
  with tone `error` uses the urgent colour, everything dim is
  `Qt.darker(foreground, 1.55)`.
- Every animation's duration goes through `motion()`, which is
  `Style.duration()` where the shell has it (4.5 and later, 0 in
  no-animations mode), and the plain duration on 4.0. The busy spinner also
  stops on `Style.reduceMotion`, since an infinite loop of 0 ms would spin.
- Installed by copying, never symlinking (the plugin registry refuses symlinks);
  reload with `omarchy-shell -q shell rescanPlugins`. TailGauge began as a port
  of Omarchy's first-party `omarchy.tailscale` plugin; the MIT notice is in
  `omarchy/arzaroth.tailgauge/NOTICE`.
- Logs: `qs log --pid "$(pgrep -f 'quickshell -n -p /usr/share/omarchy/shell')" -t 50`.

## The TUI

`tailgauge tui` (or `tailgauge-tui`) draws the same `panel_spec` in a terminal,
gathering and acting on a worker thread, re-gathering every 3 s and 600 ms after
a command. It has no watcher and no settings file. It renders only the rows
that fit the terminal (`visible_window` in `render.rs`) and always reads full. See
[../features/tui.md](../features/tui.md).

## Sources

- `plasma/org.tailgauge.plasmoid/contents/ui/{main,CompactRep,FullRep,PanelRowView,ProviderService,ConfigGeneral}.qml`, [`plasma/org.tailgauge.plasmoid/contents/config/main.xml`](../../plasma/org.tailgauge.plasmoid/contents/config/main.xml), [`plasma/org.tailgauge.plasmoid/metadata.json`](../../plasma/org.tailgauge.plasmoid/metadata.json)
- [`gnome/tailgauge@arzaroth.github.io/panel.ts`](../../gnome/tailgauge@arzaroth.github.io/panel.ts) (`SECTION_IDS`, `emptyPanel`), `provider.ts` (`ProviderService`, `ui` accessor, `_ui`, `_ctl`, `toggleTailscale`, `_showOptimistically`, `_watch`, `_armPoll`), `extension.ts` (`box`, `scrollView`, `TailGaugeIndicator`, `_cycleProvider`, `_pushUi`, `toggle`, `_signatureOf`, `_applySearch`, `_onMenuKey`, `_dispatch`, `_fillMachines`, `_fillMachinesNearEnd`, `_fillSubmenu`), `prefs.ts`, `metadata.json`, `schemas/org.gnome.shell.extensions.tailgauge.gschema.xml`
- `omarchy/arzaroth.tailgauge/{Panel,Service}.qml` (`IpcHandler`, `diagnose`, `persistSetting`, `cycleProvider`, `motion`), [`omarchy/arzaroth.tailgauge/manifest.json`](../../omarchy/arzaroth.tailgauge/manifest.json)
- [`crates/tailgauge/src/tui.rs`](../../crates/tailgauge/src/tui.rs), [`crates/tailgauge/src/tui/render.rs`](../../crates/tailgauge/src/tui/render.rs) (`visible_window`), [`crates/tailgauge/src/copy.rs`](../../crates/tailgauge/src/copy.rs)
- [`scripts/build.sh`](../../scripts/build.sh), `tsconfig.gnome.json`, [`tests/qml/run.sh`](../../tests/qml/run.sh), [`tests/gnome/shell/run.sh`](../../tests/gnome/shell/run.sh)
- [`crates/tailgauge-core/tests/parity.rs`](../../crates/tailgauge-core/tests/parity.rs) (`no_click_on_the_bar_icon_toggles_a_connection`), [`tests/gnome/provider.test.js`](../../tests/gnome/provider.test.js), [`crates/tailgauge/tests/e2e.rs`](../../crates/tailgauge/tests/e2e.rs) (`every_command_the_frontends_invoke_exists`)
- [`gnome/tailgauge@arzaroth.github.io/stylesheet.css`](../../gnome/tailgauge@arzaroth.github.io/stylesheet.css) (`.tailgauge-icon`, `.tailgauge-panel-count`), [`tests/gnome/shell/probe@tailgauge.test/extension.js`](../../tests/gnome/shell/probe@tailgauge.test/extension.js)
- [`plasma/org.tailgauge.plasmoid/contents/ui/TailGaugeIcon.qml`](../../plasma/org.tailgauge.plasmoid/contents/ui/TailGaugeIcon.qml), `NetBirdIcon.qml`, `ZeroTierIcon.qml`; [`omarchy/arzaroth.tailgauge/TailGaugeIcon.qml`](../../omarchy/arzaroth.tailgauge/TailGaugeIcon.qml), `NetBirdIcon.qml`, `ZeroTierIcon.qml`

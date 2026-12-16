# Accounts ("Connections")

Switching between Tailscale profiles (several logins or tailnets on one
daemon), and renaming them. The section is titled **Connections**, its rows are accounts; only
providers with the `accounts` capability have it, which today is Tailscale.

- **Reading.** `gather::extras` runs `tailscale switch --list --json` (the
  descriptor's `accounts()`) alongside the other extras. `parse_accounts` reads
  each entry through `first_of`, accepting every key spelling the CLI has used
  (`id`/`ID`, `nickname`/`Nickname`/`name`/`Name`, `tailnet`/`Tailnet`,
  `account`/`loginName`/`user`...; `either_spelling_the_cli_has_used_is_read`).
  Empty or non-array output is no accounts, not an error.
- **Label.** `account_label`: nickname, else tailnet, else account, else the id,
  else "Unknown account". A nickname equal to the account is skipped:
  Tailscale defaults the nickname to the login, so two profiles on one login
  would draw the same label (`two_profiles_on_one_login_are_told_apart_by_their_tailnets`).
  `account_labels` then lengthens a label two profiles still share, only for
  those profiles and until none is shared: the login, then the label with the
  login, then the label with the id, so different people on one tailnet read
  apart
  (`two_logins_on_one_tailnet_are_told_apart_by_their_logins`); the
  connection rows and `selectedAccountLabel` both use it.
- **Section.** `connections_section` emits one `account:<id>` row per profile
  (`action: switchAccount`, `current`/`bold` on the selected one, `busy` while
  `switchingAccountId` or `renamingAccountId` matches, and a `rename` row
  action, "Rename", when the provider has the `rename_accounts` capability
  and the frontend lists `rename` in `--ui`'s `features`: a 0.11.0 frontend
  misdraws an action it does not know, so it gets the rows it was written
  for, [decision 0012](../decisions.md#0012-a-frontend-opts-into-what-it-can-draw)).
  Visible when the provider has accounts
  **and** there is a choice: more than one profile, or the operator prompt
  (`connections_appear_only_with_a_choice_to_make`); or, for any provider,
  when its CLI refuses this user outright (`accessDenied`, below). Account rows carry no
  glyph, so Omarchy draws them bare; the code keeps that on purpose.
- **Switching.** The frontend runs `tailgauge ctl --provider tailscale
  switch-account <id>`, which runs `tailscale switch <id>`; failure is a
  critical notification "Could not switch profile" when unattended.

## Renaming

A row's `rename` action (its pen button, or `e` on the row) puts an editor
in the row's place, seeded with the row's label. The action's `value` is the
profile's own nickname (empty when it has none), and a name equal to it is
the unchanged one: the label may be the tailnet or the login standing in for
a missing nickname, and Enter on it pins it. Enter runs `tailgauge ctl
--provider tailscale rename-account <id> -- <name>`; Escape, an unchanged
name or a blank one runs nothing. A rename asked while another of the same
frontend's runs waits in that frontend's queue (`_renames` in each desktop
service; Omarchy starts each in a `Process` of its own) and runs after it,
in the order asked; the TUI's worker runs its jobs one at a time anyway. The name follows `--` so one starting with
a dash is not read as a flag. Each desktop holds the draft above the row
(`renameDraft` on the panel, `_rename` on the GNOME indicator, `renaming` in
the TUI), so a poll that redraws or rebuilds the row puts it back, and a row
that goes away closes its editor. GNOME keeps the row a plain item, so a
click still switches, and opens the editor as a row of its own beneath it.
On every desktop only the rename's first opening selects the name
(`renameFresh` on the QML panels), so a rebuild or a row moving to another
delegate mid-typing leaves the cursor at the end of the draft. Omarchy also
releases its queue when the rename's `Process` fails to start, which
Quickshell reports by `running` alone, never `exited`. In the TUI, Ctrl-C quits from the editor.

`ctl rename-account` (`ctl::rename_account`, `rename_in_turn`):

- Refuses a blank name, one holding a control character anywhere, even at
  an end trimming would remove (a newline, an escape), an empty id, or one
  starting with `-` (`tailscale switch --list` succeeds without switching),
  before anything runs, then trims the name. A provider
  without `rename_account()` is refused the same way.
- Reads the selected profile from `accounts()`. `tailscale set
  --nickname=NAME` names only that one, so for the selected profile that is
  the whole job. For another it runs `switch <id>`, then `set --nickname`
  only if the switch worked, then **always** `switch <selected>`; the first
  failure is the one reported ("could not switch to X to rename it", "could
  not rename X", "renamed X, but could not switch back to Y"). A selected
  profile it cannot read is a refusal: there would be nowhere to come back to.
- The name is one argv element (`--nickname=NAME`), never a shell line.
- Unattended, a failure is a critical notification "Could not rename the
  connection".

**The profile lock.** `switch-account`, `exit-node`, `rename-account`, `up`,
`down` and `toggle` each hold `profile-<provider>.lock` in the cache
directory while they run (`ctl::profile_lock`, a blocking `flock`; `toggle`
holds it across its read and its change). An unattended `up` lets go once
the login URL is out, so a login left waiting in the browser holds nothing.
A switch, an exit node or the
header switch asked from any surface while a rename is away on another
profile waits for it to come back instead of landing in between, where it
would act on the wrong profile or be undone by the switch back
([decision 0011](../decisions.md#0011-profile-changes-queue-on-a-lock-in-ctl)).
Without a lock (no cache directory) the command still runs, except a rename,
which refuses: it is the one that borrows a profile.

## The operator offer

Without operator rights, `tailscale switch --list` fails with "profiles access
denied" on stderr. `fmt::is_profiles_access_denied` (case-insensitive) turns
that into `accounts_access_denied`, and the section leads with an `auth` row,
`action: authorize` (`the_operator_prompt_leads_the_connections_section`).

The row's words and command are the backend's `authorization()`, so the same
row lets a user into any provider whose CLI refuses them. A status that comes
back access denied (ZeroTier without its token) sets `accessDenied`, which
shows the row with no accounts at all
(`a_cli_that_refuses_this_user_asks_for_it_whether_or_not_there_are_accounts`):

| Provider | Row | `ctl authorize` runs |
| --- | --- | --- |
| Tailscale | "Authorize Tailscale operator" / "Allow this user to operate this Tailscale profile" | `pkexec tailscale set --operator="$(id -un)"` |
| ZeroTier | "Allow access to ZeroTier" / "Copy the ZeroTier service token to this user" | `pkexec cat /var/lib/zerotier-one/authtoken.secret` into a `mktemp` file in `$HOME`, then `mv -fT` onto `~/.zeroTierOneAuthToken` |

`ctl authorize` runs the line with `sh -c`. The user is resolved by that
shell, because a widget started without `$USER` in its environment would
otherwise authorize nobody
(`the_operator_is_the_user_running_the_command_rather_than_the_one_here`).
Unattended, pkexec's stdio is nulled and a failure is a notification. A
provider with no `authorization()` (NetBird) is refused before anything
spawns. The frontends call it `authorizeOperator`.

## Sources

- [`crates/tailgauge-core/src/accounts.rs`](../../crates/tailgauge-core/src/accounts.rs) (`parse_accounts`, `first_of`, `account_label`, `account_labels`, `AccountsResult`)
- [`crates/tailgauge-core/src/panel.rs`](../../crates/tailgauge-core/src/panel.rs) (`connections_section`), [`crates/tailgauge-core/src/fmt.rs`](../../crates/tailgauge-core/src/fmt.rs) (`is_profiles_access_denied`)
- [`crates/tailgauge/src/gather.rs`](../../crates/tailgauge/src/gather.rs) (`extras`, `connect`), [`crates/tailgauge/src/ctl.rs`](../../crates/tailgauge/src/ctl.rs) (`switch_account`, `rename_account`, `rename_in_turn`, `profile_lock`, `authorize`), [`crates/tailgauge-core/src/providers/mod.rs`](../../crates/tailgauge-core/src/providers/mod.rs) (`Authorization`), `providers/tailscale.rs` and `providers/zerotier.rs` (`authorization`)
- [`crates/tailgauge-core/src/providers/tailscale.rs`](../../crates/tailgauge-core/src/providers/tailscale.rs) (`rename_account`)
- [`crates/tailgauge-core/src/panel.rs`](../../crates/tailgauge-core/src/panel.rs) (`FEATURE_RENAME`, `RowAction::value`), [`crates/tailgauge-core/src/providers/mod.rs`](../../crates/tailgauge-core/src/providers/mod.rs) (`Capability::RenameAccounts`)
- [`crates/tailgauge-core/tests/fixtures/accounts.json`](../../crates/tailgauge-core/tests/fixtures/accounts.json), [`crates/tailgauge-core/tests/specification.rs`](../../crates/tailgauge-core/tests/specification.rs) (`parse_accounts_finds_the_selected_profile`, `the_selected_account_is_the_current_row`, `every_connection_offers_a_rename_and_waits_on_it`, `a_frontend_that_does_not_ask_for_a_rename_gets_the_rows_0_11_0_drew`, `a_rename_compares_against_the_profiles_own_nickname_rather_than_its_label`, `only_a_provider_that_can_name_a_profile_is_asked_to`)
- [`crates/tailgauge/tests/e2e.rs`](../../crates/tailgauge/tests/e2e.rs) (`renaming_another_connection_switches_to_it_names_it_and_comes_back`, `a_rename_that_fails_still_comes_back_and_says_so`, `a_switch_asked_while_a_rename_is_away_waits_for_it_to_come_back`, `the_switch_flipped_while_a_rename_is_away_waits_for_it_to_come_back`, `a_frontend_that_does_not_ask_for_a_rename_is_not_offered_one`), [`crates/tailgauge-core/tests/parity.rs`](../../crates/tailgauge-core/tests/parity.rs) (`every_frontend_renames_a_connection_and_keeps_the_draft_across_a_redraw`, `every_frontend_asks_for_every_feature_the_panel_offers`)
- [`tests/qml/plasma.qml`](../../tests/qml/plasma.qml), [`tests/qml/omarchy.qml`](../../tests/qml/omarchy.qml), [`tests/gnome/provider.test.js`](../../tests/gnome/provider.test.js) (a second rename waits its turn)

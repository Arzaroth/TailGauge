# DEC-0004 One binary, with aliases spliced into argv

**Kind** ADR

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-15

**What** Every job is a subcommand of one `tailgauge` binary. The installer and the updater write a `tailgauge-<sub>` symlink per subcommand, and `splice_alias` turns the invoked name into the subcommand.

**Why** Eight shell helpers (969 lines of bash, including `tailscale status --json` parsed with `sed`) duplicated the parsing the core does properly. Key bindings and scripts written against `tailgauge-ctl toggle` must keep working.

**Where** `crates/tailgauge/src/main.rs#splice_alias` `crates/tailgauge/src/project.rs#ALIASES` `crates/tailgauge/Cargo.toml` `scripts/install.sh` `scripts/compat/tailgauge-update` and the helpers' jobs as subcommands: `crates/tailgauge/src/ctl.rs#toggle` `crates/tailgauge/src/watch.rs#run` `crates/tailgauge/src/copy.rs#run` `crates/tailgauge/src/file_select.rs#run` `crates/tailgauge/src/notify.rs#run` `crates/tailgauge/src/send.rs#run` `crates/tailgauge/src/receive.rs#run` `crates/tailgauge/src/tailscale.rs#current_exit_node`

**Tests** `crates/tailgauge/src/main.rs#the_installer_the_packages_and_the_updater_write_the_same_aliases` keeps the three alias lists equal. `crates/tailgauge/src/main.rs#every_alias_the_installer_writes_is_a_subcommand` and `crates/tailgauge/src/project.rs#every_alias_names_a_subcommand_the_binary_has` check each alias resolves. `crates/tailgauge/tests/install.rs` checks a piped install lands every alias.

**Evidence** Retired register entry 0004 (`brain/decisions.md`, written in 0207023 on 2026-10-12). eff693a on 2026-09-15 removed the 969 lines of bash; 9ef1256 added `splice_alias` on 2026-09-16; both shipped in 0.5.0. The helpers are listed in the v0.4.0 tree under `bin/`.

**Revisit** If the aliases stop being used by key bindings, or a job needs a separate process lifetime.

**Alternatives** Keeping the shell helpers: the parsing they did is what the core exists for. Dropping the old names: breaks every existing key binding.

**Consequences** `ALIASES` (`project.rs`), the alias loop in `install.sh` and `ALIASES=(...)` in `scripts/compat/tailgauge-update` must list the same names.

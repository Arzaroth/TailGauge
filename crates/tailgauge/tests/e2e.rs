//! The binary, end to end, against daemons that are not there.
//!
//! Everything else in this repository tests a function. This runs the shipped
//! executable the way a panel runs it - probe PATH, poll whatever answered,
//! parse it, resolve the panel, print JSON - against fake `tailscale`,
//! `netbird` and `zerotier-cli` commands that print captures of what the real
//! ones said.
//!
//! It is the only test that covers the gather, which is the one part of the
//! port with no counterpart to be held against: the TypeScript model never
//! gathered, the frontends did.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .join("tailgauge-core/tests/fixtures")
}

/// A machine with the given CLIs on its PATH and nothing else of ours.
struct Machine {
    home: PathBuf,
    /// The NetBird daemon's socket: listening, so the binary's probe finds a
    /// daemon behind it and asks the fake CLI.
    netbird_daemon: Option<std::os::unix::net::UnixListener>,
}

impl Machine {
    fn with(clis: &[&str]) -> Machine {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("tg-e2e-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("bin")).expect("a bin dir");

        for cli in clis {
            let script = match *cli {
                "tailscale" => format!(
                    "#!/bin/sh\ncase \"$1 $2\" in\n\
                     'status --json') /bin/cat '{f}/status.json' ;;\n\
                     'exit-node list') /bin/cat '{f}/exit-nodes.txt' ;;\n\
                     'switch --list') /bin/cat '{f}/accounts.json' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                "netbird" => format!(
                    "#!/bin/sh\ncase \"$1 $2\" in\n\
                     'status --json') /bin/cat '{f}/netbird-status.json' ;;\n\
                     'networks list') /bin/cat '{f}/netbird-networks.txt' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // Two profiles, the selected one kept in `selected`. Every
                // call is logged as it starts; a nickname of `fail` fails and
                // one of `slow` takes a second.
                "tailscale-profiles" => format!(
                    "#!/bin/sh\necho \"$*\" >> \"$HOME/log\"\n\
                     sel=$(/bin/cat \"$HOME/selected\" 2>/dev/null || echo aaaa)\n\
                     if [ \"$sel\" = aaaa ]; then a=true; b=false; else a=false; b=true; fi\n\
                     case \"$1 $2\" in\n\
                     'status --json') /bin/cat '{f}/status.json' ;;\n\
                     'switch --list') printf '[{{\"id\":\"aaaa\",\"nickname\":\"work\",\"selected\":%s}},\
                     {{\"id\":\"bbbb\",\"nickname\":\"personal\",\"selected\":%s}}]\\n' \"$a\" \"$b\" ;;\n\
                     'switch '*) echo \"$2\" > \"$HOME/selected\" ;;\n\
                     'set --nickname=fail') exit 1 ;;\n\
                     'set --nickname=slow') /bin/sleep 1 ;;\n\
                     'set '*) ;;\n\
                     'up '*|'down '*) ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // Notes every call it answers in `calls`, one argv a line,
                // and leaves its peers out when asked to.
                "tailscale-counting" => format!(
                    "#!/bin/sh\necho \"$*\" >> \"$HOME/calls\"\ncase \"$*\" in\n\
                     'status --json --peers=false') /bin/cat '{f}/status-light.json' ;;\n\
                     'status --json') /bin/cat '{f}/status.json' ;;\n\
                     'exit-node list') /bin/cat '{f}/exit-nodes.txt' ;;\n\
                     'switch --list --json') /bin/cat '{f}/accounts.json' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // The counting fake with its exit node selected but gone from
                // the tailnet, so no row names it.
                "tailscale-exit-offline" => format!(
                    "#!/bin/sh\necho \"$*\" >> \"$HOME/calls\"\ncase \"$*\" in\n\
                     'status --json --peers=false') /bin/cat '{f}/status-light.json' ;;\n\
                     'status --json') /bin/sed 's/\"ExitNodeOption\": true, \"ExitNode\": true/\"Online\": false/' '{f}/status.json' ;;\n\
                     'exit-node list') ;;\n\
                     'switch --list --json') /bin/cat '{f}/accounts.json' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // A daemon that is installed but answering nothing, which is
                // what a stopped service looks like.
                "tailscale-down" => "#!/bin/sh\nexit 1\n".to_string(),
                // Down until `tailscale-up` appears in its home.
                "tailscale-switching" => format!(
                    "#!/bin/sh\ncase \"$1 $2\" in\n\
                     'status --json') [ -e \"$HOME/tailscale-up\" ] && /bin/cat '{f}/status.json' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // `up` prints its login URL and then waits for the login, as
                // the real one does; it notes whether the page was opened
                // while it was still waiting.
                "tailscale-login" => format!(
                    "#!/bin/sh\ncase \"$1\" in\n\
                     up) echo 'To authenticate, visit:' >&2\n\
                         echo '\thttps://login.tailscale.com/a/e2e' >&2\n\
                         : > \"$HOME/waiting\"\n\
                         i=0\n\
                         while [ ! -e \"$HOME/opened\" ] && [ ! -e \"$HOME/release\" ] && [ $i -lt 300 ]; do /bin/sleep 0.1; i=$((i+1)); done\n\
                         [ -e \"$HOME/opened\" ] && : > \"$HOME/opened-while-waiting\"\n\
                         : > \"$HOME/login-ended\" ;;\n\
                     down) : > \"$HOME/down\" ;;\n\
                     status) /bin/cat '{f}/status.json' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // NetBird with no bus to watch: idle until `connected`
                // appears in its home. Each status read leaves `read` once it
                // has answered.
                "netbird-switching" => format!(
                    "#!/bin/sh\ncase \"$1 $2\" in\n\
                     'status --json') if [ -e \"$HOME/connected\" ]; then /bin/cat '{f}/netbird-status.json'; \
                     else /bin/cat '{f}/netbird-status-idle.json'; fi; : > \"$HOME/read\" ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // `up` opens the browser itself unless told not to, as the
                // real one does, then waits for the login.
                "netbird-login" => format!(
                    "#!/bin/sh\ncase \"$1\" in\n\
                     up) url=https://login.netbird.io/e2e\n\
                         echo 'Please do the SSO login in your browser.'\n\
                         echo \"$url\"\n\
                         [ \"$NB_NO_BROWSER\" = true ] || xdg-open \"$url\"\n\
                         i=0\n\
                         while [ ! -e \"$HOME/opened\" ] && [ $i -lt 50 ]; do /bin/sleep 0.1; i=$((i+1)); done\n\
                         /bin/sleep 0.2 ;;\n\
                     status) /bin/cat '{f}/netbird-status.json' ;;\n\
                     *) exit 1 ;;\nesac\n",
                    f = fixtures().display()
                ),
                // Joined to every network in the capture. `join` and `leave`
                // move a marker per network, and `listnetworks` prints the
                // captured entry of each one marked joined.
                "zerotier" => {
                    let listed: Vec<Value> = serde_json::from_str(
                        &std::fs::read_to_string(fixtures().join("zerotier-listnetworks.json"))
                            .expect("the capture"),
                    )
                    .expect("a list");
                    for network in &listed {
                        let id = network["nwid"].as_str().expect("an id");
                        std::fs::write(home.join(format!("zt-net-{id}.json")), network.to_string())
                            .expect("the entry");
                        std::fs::write(home.join(format!("zt-joined-{id}")), "").expect("joined");
                    }
                    format!(
                        "#!/bin/sh\n[ \"$1\" = -j ] && shift\ncase \"$1\" in\n\
                         info) /bin/cat '{f}/zerotier-info.json' ;;\n\
                         peers) /bin/cat '{f}/zerotier-peers.json' ;;\n\
                         listnetworks) sep=''; printf '['\n\
                             for n in \"$HOME\"/zt-net-*.json; do id=${{n##*/zt-net-}}; id=${{id%.json}}\n\
                             [ -e \"$HOME/zt-joined-$id\" ] || continue\n\
                             printf '%s' \"$sep\"; /bin/cat \"$n\"; sep=','; done; printf ']'; : > \"$HOME/read\" ;;\n\
                         join) : > \"$HOME/zt-joined-$2\"; echo '200 join OK' ;;\n\
                         leave) /bin/rm -f \"$HOME/zt-joined-$2\"; echo '200 leave OK' ;;\n\
                         *) exit 1 ;;\nesac\n",
                        f = fixtures().display()
                    )
                }
                // The service token is root's, as it is until a user copies it.
                "zerotier-denied" => "#!/bin/sh\n\
                     echo 'zerotier-cli: authtoken.secret not found or readable in /var/lib/zerotier-one (try again as root)' >&2\n\
                     exit 2\n"
                    .to_string(),
                "xdg-open" => "#!/bin/sh\necho \"$1\" >> \"$HOME/opened\"\n".to_string(),
                other => panic!("no fake {other}"),
            };
            let name = match *cli {
                "tailscale-down"
                | "tailscale-login"
                | "tailscale-switching"
                | "tailscale-profiles"
                | "tailscale-counting"
                | "tailscale-exit-offline" => "tailscale",
                "netbird-switching" | "netbird-login" => "netbird",
                "zerotier" | "zerotier-denied" => "zerotier-cli",
                other => other,
            };
            let path = home.join("bin").join(name);
            std::fs::write(&path, script).expect("the fake CLI");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                    .expect("executable");
            }
        }
        let netbird_daemon = std::os::unix::net::UnixListener::bind(home.join("netbird.sock"))
            .expect("the daemon's socket");
        Machine {
            home,
            netbird_daemon: Some(netbird_daemon),
        }
    }

    /// Run the shipped binary as a panel would, with only our fakes visible.
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = self.command(args).output().expect("the binary runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tailgauge"));
        command
            .args(args)
            // Nothing but the fakes. Leaving the system directories on would
            // let a real tailscale on the machine running these tests answer
            // instead of the capture - which is exactly what the first
            // version of this did, and what the no-CLI case caught.
            .env("PATH", format!("{}/bin", self.home.display()))
            .env("HOME", &self.home)
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_DATA_HOME", self.home.join("data"))
            .env("XDG_CONFIG_HOME", self.home.join("config"))
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env(
                "NB_DAEMON_ADDR",
                format!("unix://{}", self.home.join("netbird.sock").display()),
            );
        command
    }

    fn panel(&self, ui: &str) -> Value {
        let (code, stdout, stderr) = self.run(&["panel", "--json", "--ui", ui]);
        assert_eq!(code, 0, "panel failed: {stderr}");
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("not JSON: {e}\n{stdout}"))
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

fn section<'a>(panel: &'a Value, id: &str) -> &'a Value {
    panel["sections"]
        .as_array()
        .expect("sections")
        .iter()
        .find(|s| s["id"] == id)
        .unwrap_or_else(|| panic!("no section {id}"))
}

fn labels(section: &Value) -> Vec<String> {
    section["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| r["label"].as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn a_machine_with_no_vpn_cli_is_told_what_would_work() {
    let machine = Machine::with(&[]);
    let panel = machine.panel("{}");

    assert_eq!(
        panel["status"]["text"],
        "No supported VPN CLI on PATH. Looked for Tailscale, NetBird, ZeroTier."
    );
    assert_eq!(panel["header"]["title"], "TailGauge");
    assert_eq!(panel["header"]["toggleVisible"], false);
    assert_eq!(
        panel["navigation"].as_array().expect("nav").len(),
        1,
        "the header alone"
    );
    assert_eq!(panel["bar"]["crossed"], true);
}

#[test]
fn a_running_tailnet_comes_back_as_the_panel_a_frontend_draws() {
    let machine = Machine::with(&["tailscale"]);
    let panel = machine.panel(r#"{"version":"9.9.9"}"#);

    assert_eq!(panel["header"]["title"], "workstation");
    assert_eq!(panel["header"]["toggleChecked"], true);
    assert_eq!(panel["header"]["toggleHint"], "Turn Tailscale off");
    assert_eq!(panel["status"]["text"], "");
    assert_eq!(panel["footer"], "TailGauge v9.9.9");
    assert_eq!(panel["bar"]["connected"], true);

    // The machines the capture holds, in the order the panel puts them.
    let machines = section(&panel, "machines");
    assert_eq!(machines["visible"], true);
    let peers: Vec<String> = machines["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .filter(|r| r["kind"] == "peer")
        .map(|r| r["label"].as_str().unwrap_or("").to_string())
        .collect();
    assert_eq!(peers, ["laptop", "phone", "router", "offline-box"]);

    // This device, with the copy options a machine row gets.
    let this = section(&panel, "self");
    assert_eq!(this["visible"], true);
    assert_eq!(this["rows"][0]["sublabel"], "100.64.0.1 · Alice");

    // Every cursor stop resolves to a row that is drawn.
    let drawn: Vec<&str> = panel["sections"]
        .as_array()
        .expect("sections")
        .iter()
        .filter(|s| s["visible"] == true)
        .flat_map(|s| s["rows"].as_array().expect("rows"))
        .flat_map(|r| std::iter::once(r).chain(r["children"].as_array().expect("children")))
        .map(|r| r["id"].as_str().unwrap_or(""))
        .collect();
    for entry in panel["navigation"].as_array().expect("nav").iter().skip(1) {
        let id = entry["rowId"].as_str().unwrap_or("");
        assert!(
            drawn.contains(&id),
            "{id} is a cursor stop but is not drawn"
        );
    }
}

#[test]
fn the_exit_node_table_becomes_a_picker_of_regions() {
    let machine = Machine::with(&["tailscale"]);
    let panel = machine.panel(r#"{"mullvadPickerOpen":true}"#);

    let exit_nodes = section(&panel, "exitNodes");
    assert_eq!(exit_nodes["visible"], true);

    let picker = exit_nodes["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["kind"] == "mullvadPicker")
        .expect("the picker");
    assert_eq!(picker["expanded"], true);

    let cities: Vec<String> = picker["children"]
        .as_array()
        .expect("children")
        .iter()
        .filter(|c| c["kind"] == "mullvadRegion")
        .map(|c| c["label"].as_str().unwrap_or("").to_string())
        .collect();
    assert!(cities.contains(&"Paris".to_string()), "{cities:?}");

    // Every region carries the key a frontend filters on, lowercased.
    for child in picker["children"].as_array().expect("children") {
        if child["kind"] != "mullvadRegion" {
            continue;
        }
        let key = child["searchKey"].as_str().expect("a key");
        assert_eq!(key, key.to_lowercase());
        assert_eq!(child["searchScope"], "mullvad");
    }
}

#[test]
fn the_bar_describes_the_machine_rather_than_the_provider_being_shown() {
    let machine = Machine::with(&["tailscale", "netbird"]);
    let panel = machine.panel(r#"{"activeProviderId":"netbird"}"#);

    // The panel shows NetBird...
    assert_eq!(panel["header"]["providerId"], "netbird");
    assert_eq!(section(&panel, "networks")["visible"], true);
    assert_eq!(
        section(&panel, "exitNodes")["visible"],
        false,
        "NetBird has none"
    );

    // ...and the tooltip still answers for both, the shown one first.
    let tooltip: Vec<String> = panel["bar"]["tooltip"]
        .as_array()
        .expect("tooltip")
        .iter()
        .map(|l| l.as_str().unwrap_or("").to_string())
        .collect();
    assert_eq!(tooltip.len(), 2);
    assert!(tooltip[0].starts_with("NetBird"), "{tooltip:?}");
    assert!(tooltip[1].starts_with("Tailscale"), "{tooltip:?}");
    // Both lines the same width, because the bar centres each on its own.
    assert_eq!(tooltip[0].chars().count(), tooltip[1].chars().count());

    // The switcher offers both.
    assert_eq!(
        labels(section(&panel, "providers")),
        ["Tailscale", "NetBird"]
    );
}

#[test]
fn the_bar_icon_stays_the_provider_that_connected_first() {
    let machine = Machine::with(&["tailscale-switching", "netbird"]);
    let panel = machine.panel("{}");
    assert_eq!(panel["bar"]["providerId"], "netbird");
    assert_eq!(panel["bar"]["badge"], "");

    // Tailscale comes first in the registry, so only having seen NetBird come
    // up first keeps it on the icon.
    std::fs::write(machine.home.join("tailscale-up"), "").expect("the switch");
    let panel = machine.panel(r#"{"activeProviderId":"tailscale"}"#);
    assert_eq!(panel["bar"]["providerId"], "netbird");
    assert_eq!(panel["bar"]["badge"], "2");
}

fn host_netbird_listens() -> bool {
    use socket2::{Domain, SockAddr, Socket, Type};
    let entries: Vec<PathBuf> = std::fs::read_dir("/var/run/netbird")
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    let Some(socket) = tailgauge_core::providers::instance_socket(&entries) else {
        return false;
    };
    let (Ok(probe), Ok(addr)) = (
        Socket::new(Domain::UNIX, Type::STREAM, None),
        SockAddr::unix(&socket),
    ) else {
        return false;
    };
    if probe.set_nonblocking(true).is_err() {
        return true;
    }
    match probe.connect(&addr) {
        Ok(()) => true,
        Err(e) => !matches!(
            e.kind(),
            std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
        ),
    }
}

#[test]
fn a_netbird_without_its_daemon_is_not_asked() {
    if host_netbird_listens() {
        eprintln!("skipped: this host's NetBird answers in /var/run/netbird");
        return;
    }
    let mut machine = Machine::with(&["tailscale", "netbird-switching"]);
    machine.netbird_daemon = None;
    std::fs::remove_file(machine.home.join("netbird.sock")).expect("the daemon stops");
    let started = std::time::Instant::now();
    let panel = machine.panel(r#"{"activeProviderId":"netbird"}"#);
    assert!(
        !machine.home.join("read").exists(),
        "the CLI was asked about a daemon that is not there"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(panel["header"]["providerId"], "netbird");
    assert_eq!(
        panel["bar"]["providerId"], "tailscale",
        "Tailscale is still up"
    );

    let (code, stdout, _) = machine.run(&["ctl", "--provider", "netbird", "status"]);
    assert!(stdout.contains("not answering"), "{stdout}");
    assert_ne!(code, 0);
    assert!(!machine.home.join("read").exists());
}

#[test]
fn a_netbird_that_died_without_removing_its_socket_is_not_asked() {
    let mut machine = Machine::with(&["tailscale", "netbird-switching"]);
    machine.netbird_daemon = None;
    assert!(
        machine.home.join("netbird.sock").exists(),
        "the socket outlives its daemon"
    );
    let started = std::time::Instant::now();
    let panel = machine.panel(r#"{"activeProviderId":"netbird"}"#);
    assert!(
        !machine.home.join("read").exists(),
        "the CLI was asked about a socket nothing listens on"
    );
    assert_eq!(
        panel["header"]["toggleChecked"], false,
        "and it reads as down"
    );
    assert_eq!(panel["bar"]["providerId"], "tailscale");
    assert_eq!(panel["bar"]["badge"], "", "only Tailscale is up");
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn a_daemon_that_answers_nothing_reads_as_disconnected() {
    let machine = Machine::with(&["tailscale-down"]);
    let panel = machine.panel("{}");

    assert_eq!(panel["header"]["toggleChecked"], false);
    assert_eq!(panel["header"]["toggleHint"], "Turn Tailscale on");
    assert_eq!(panel["header"]["meta"], "Tailscale is disconnected");
    assert_eq!(
        panel["header"]["toggleVisible"], true,
        "installed, just not up"
    );
    assert_eq!(section(&panel, "machines")["visible"], false);
    assert_eq!(panel["bar"]["crossed"], true);
}

#[test]
fn a_click_shows_what_was_asked_until_the_daemon_agrees() {
    // The optimistic toggle, which is the one piece of state a frontend keeps
    // and the binary honours: `false` while the daemon still says it is up.
    let machine = Machine::with(&["tailscale"]);

    let honest = machine.panel("{}");
    assert_eq!(honest["header"]["toggleChecked"], true);

    let clicked = machine.panel(r#"{"active":false}"#);
    assert_eq!(clicked["header"]["toggleChecked"], false);
    assert_eq!(clicked["header"]["dimmed"], true);
    assert_eq!(
        section(&clicked, "machines")["visible"],
        false,
        "an off panel draws no machines, however many the daemon still lists"
    );
}

#[test]
fn what_is_in_flight_reaches_the_row_it_belongs_to() {
    let machine = Machine::with(&["tailscale"]);
    let panel = machine.panel(r#"{"actionStatus":"Connecting…","lastError":"stale"}"#);

    // Progress beats a stale error, and both beat the idle line.
    assert_eq!(panel["status"]["text"], "Connecting…");
    assert_eq!(panel["status"]["tone"], "dim");

    let failed = machine.panel(r#"{"lastError":"Something broke"}"#);
    assert_eq!(failed["status"]["text"], "Something broke");
    assert_eq!(failed["status"]["tone"], "error");
}

#[test]
fn the_panel_never_waits_on_github() {
    // A cold cache means no update has been checked for, not a network round
    // trip while the panel is being drawn.
    let machine = Machine::with(&["tailscale"]);
    let started = std::time::Instant::now();
    let panel = machine.panel("{}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(3),
        "the panel waited on something it should not have"
    );
    assert_eq!(section(&panel, "update")["visible"], false);
}

#[test]
fn ctl_drives_whichever_provider_is_asked_for() {
    let machine = Machine::with(&["tailscale", "netbird"]);

    let (code, stdout, _) = machine.run(&["ctl", "status"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.starts_with("Connected as workstation (100.64.0.1)"),
        "{stdout}"
    );

    let (code, stdout, _) = machine.run(&["ctl", "--provider", "netbird", "status"]);
    assert_eq!(code, 0);
    assert!(
        stdout.starts_with("Connected as workstation (100.85.0.1)"),
        "{stdout}"
    );

    // A capability the provider does not have is refused by name rather than
    // fired at the other provider's binary.
    let (code, _, stderr) = machine.run(&["ctl", "--provider", "netbird", "exit-nodes"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("NetBird has no exit nodes"), "{stderr}");
}

#[test]
fn ctl_up_from_a_key_binding_opens_the_login_page_while_up_waits() {
    let machine = Machine::with(&["tailscale-login", "xdg-open"]);
    let (code, _, stderr) = machine.run(&["ctl", "up"]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        std::fs::read_to_string(machine.home.join("opened")).expect("the page was opened"),
        "https://login.tailscale.com/a/e2e\n"
    );
    assert!(
        machine.home.join("opened-while-waiting").exists(),
        "the login page opened only after `tailscale up` gave up waiting for it"
    );
}

#[test]
fn ctl_up_on_netbird_opens_the_login_page_once() {
    let machine = Machine::with(&["netbird-login", "xdg-open"]);
    let (code, _, stderr) = machine.run(&["ctl", "--provider", "netbird", "up"]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        std::fs::read_to_string(machine.home.join("opened")).expect("the page was opened"),
        "https://login.netbird.io/e2e\n"
    );
}

#[test]
fn watch_wakes_on_a_netbird_change() {
    let machine = Machine::with(&["netbird-switching"]);
    let mut watch = machine
        .command(&["watch", "20"])
        .spawn()
        .expect("the watcher runs");
    let started = std::time::Instant::now();
    while !machine.home.join("read").exists() {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "the watcher never read NetBird's status"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(machine.home.join("connected"), "").expect("the daemon connects");

    let started = std::time::Instant::now();
    let code = loop {
        if let Some(status) = watch.try_wait().expect("the watcher is waited on") {
            break status.code();
        }
        if started.elapsed() > std::time::Duration::from_secs(10) {
            let _ = watch.kill();
            panic!("a NetBird that connected did not wake the watcher");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    assert_eq!(code, Some(0));
}

#[test]
fn watch_on_a_quiet_netbird_expires_rather_than_giving_up() {
    // 1 makes a frontend back off for 30 seconds; 2 re-arms it.
    let machine = Machine::with(&["netbird"]);
    let (code, _, stderr) = machine.run(&["watch", "1"]);
    assert_eq!(code, 2, "{stderr}");
}

#[test]
fn ctl_reports_a_daemon_that_is_not_answering_without_failing() {
    let machine = Machine::with(&["tailscale-down"]);
    let (code, stdout, _) = machine.run(&["ctl", "status"]);
    // 3 is "not connected", which is a state a script can gate on rather than
    // a fault it has to handle.
    assert_eq!(code, 3);
    assert!(
        stdout.contains("not answering") || stdout.contains("Disconnected"),
        "{stdout}"
    );
}

#[test]
fn a_row_hands_its_own_payload_back_to_set_an_exit_node() {
    // The round trip a click makes: the panel names a node, the frontend hands
    // that payload back, and the binary works out the address from it. A
    // Mullvad node is set by address where a tailnet one is set by name, and
    // neither side of that is the frontend's to decide.
    let machine = Machine::with(&["tailscale"]);
    let panel = machine.panel(r#"{"mullvadPickerOpen":true}"#);
    let picker = section(&panel, "exitNodes")["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["kind"] == "mullvadPicker")
        .expect("the picker")
        .clone();
    let region = picker["children"]
        .as_array()
        .expect("children")
        .iter()
        .find(|c| c["kind"] == "mullvadRegion")
        .expect("a region")
        .clone();

    let payload = serde_json::to_string(&region["payload"]).expect("a payload");
    // The fake CLI refuses `set`, so this asserts the binary got as far as
    // running it rather than rejecting the payload.
    let (code, _, stderr) = machine.run(&["ctl", "exit-node", "--peer", &payload]);
    assert_eq!(code, 1, "the fake tailscale refuses `set`");
    assert!(stderr.contains("could not set the exit node"), "{stderr}");

    // A payload that is not a peer is refused before anything is run.
    let (code, _, stderr) = machine.run(&["ctl", "exit-node", "--peer", "not json"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("--peer is not a peer"), "{stderr}");
}

/// Every `tailgauge …` a frontend spells out has to be a command this binary
/// answers to. This is the drift the port is most exposed to: the frontends
/// name their commands in strings, and nothing else would notice a rename.
#[test]
fn every_command_the_frontends_invoke_exists() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo = crates
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let sources: Vec<String> = [
        "plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml",
        "omarchy/arzaroth.tailgauge/Service.qml",
        "omarchy/arzaroth.tailgauge/Panel.qml",
        "gnome/tailgauge@arzaroth.github.io/provider.ts",
    ]
    .iter()
    .map(|f| std::fs::read_to_string(repo.join(f)).unwrap_or_else(|e| panic!("{f}: {e}")))
    .collect();
    let source = sources.join("\n");

    let mut paths: Vec<Vec<String>> = Vec::new();

    // `["tailgauge", "panel", …]` and friends: the subcommand is the literal
    // after the binary's name.
    for open in ["\"tailgauge\", \"", "'tailgauge', '"] {
        let quote = open.chars().last().expect("a quote");
        let mut rest = source.as_str();
        while let Some(at) = rest.find(open) {
            rest = &rest[at + open.len()..];
            let Some(end) = rest.find(quote) else { break };
            paths.push(vec![rest[..end].to_string()]);
            rest = &rest[end..];
        }
    }

    // `_ctl(kind, "switch-account", …)`: the action is the second argument.
    for open in [
        "_ctl(actionProc, \"",
        "_ctl(switchProc, \"",
        "_ctl(renameProc, \"",
        "_ctl(exitNodeProc, \"",
        "_ctl(selectNetworkProc, \"",
        "_ctl(operatorProc, \"",
        "_ctl(\"action\", \"",
        "_ctl(\"switch\", \"",
        "_ctl(\"rename\", \"",
        "_ctl(\"exitNode\", \"",
        "_ctl(\"network\", \"",
        "_ctl(\"operator\", \"",
        "_ctl('action', '",
        "_ctl('switch', '",
        "_ctl('rename', '",
        "_ctl('exitNode', '",
        "_ctl('network', '",
        "_ctl('operator', '",
        "_ctlArgv(\"",
        "_ctlArgv('",
    ] {
        let quote = open.chars().last().expect("a quote");
        let mut rest = source.as_str();
        while let Some(at) = rest.find(open) {
            rest = &rest[at + open.len()..];
            let Some(end) = rest.find(quote) else { break };
            paths.push(vec!["ctl".to_string(), rest[..end].to_string()]);
            rest = &rest[end..];
        }
    }

    paths.sort();
    paths.dedup();
    assert!(paths.len() > 8, "found almost nothing to check: {paths:?}");

    let machine = Machine::with(&[]);
    for path in &paths {
        let mut args: Vec<&str> = path.iter().map(String::as_str).collect();
        args.push("--help");
        let (code, _, stderr) = machine.run(&args);
        assert_eq!(
            code,
            0,
            "the frontends invoke `tailgauge {}`: {stderr}",
            path.join(" ")
        );
    }
}

#[test]
fn plain_tailgauge_sums_up_the_connection_and_the_machines() {
    let machine = Machine::with(&["tailscale"]);
    let (code, stdout, _) = machine.run(&[]);
    assert_eq!(code, 0, "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines[0], "provider   tailscale", "{stdout}");
    assert_eq!(lines[1], "status     connected", "{stdout}");
    assert_eq!(lines[2], "exit node  router", "{stdout}");
    assert!(
        lines[4].starts_with("workstation") && lines[4].ends_with("this machine"),
        "{stdout}"
    );
    assert!(
        stdout.contains("laptop       100.64.0.2  online"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("mullvad"),
        "a relay is not a machine: {stdout}"
    );
    assert!(
        stdout.ends_with("and 1 machine not seen for 30 days\n"),
        "{stdout}"
    );
    assert!(
        !stdout.contains('\x1b'),
        "piped output has no colour: {stdout:?}"
    );
}

#[test]
fn plain_tailgauge_names_the_other_provider_and_a_daemon_that_is_down() {
    let both = Machine::with(&["tailscale", "netbird"]);
    let (_, stdout, _) = both.run(&[]);
    assert!(
        stdout.starts_with("provider   tailscale (netbird installed, "),
        "{stdout}"
    );

    let down = Machine::with(&["tailscale-down"]);
    let (code, stdout, _) = down.run(&[]);
    assert_eq!(
        code, 0,
        "a summary reports a state, it does not fail on one"
    );
    assert!(stdout.contains("status     disconnected"), "{stdout}");

    let none = Machine::with(&[]);
    let (code, stdout, _) = none.run(&[]);
    assert_eq!(code, 0);
    assert!(stdout.starts_with("no VPN client found"), "{stdout}");
}

fn rows<'a>(panel: &'a Value, id: &str) -> Vec<(&'a str, &'a str)> {
    section(panel, id)["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| {
            (
                r["label"].as_str().unwrap_or(""),
                r["hint"].as_str().unwrap_or(""),
            )
        })
        .collect()
}

const ZEROTIER: &str = r#"{"activeProviderId":"zerotier"}"#;

#[test]
fn a_zerotier_panel_lists_its_networks_by_name_and_the_machines_it_reaches() {
    let machine = Machine::with(&["zerotier"]);
    let panel = machine.panel(ZEROTIER);

    assert_eq!(panel["header"]["providerId"], "zerotier");
    assert_eq!(panel["header"]["toggleChecked"], true);
    assert_eq!(
        rows(&panel, "networks"),
        [("homelab", "Leave"), ("office", "Leave")]
    );
    assert!(labels(section(&panel, "machines")).contains(&"e0edd2bebd".to_string()));

    let (code, stdout, _) = machine.run(&["ctl", "--provider", "zerotier", "status"]);
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), "Connected as 148c386a05 (10.147.20.54)");
}

#[test]
fn the_zerotier_switch_leaves_every_network_and_joins_them_again() {
    let machine = Machine::with(&["zerotier"]);

    let (code, _, stderr) = machine.run(&["ctl", "--provider", "zerotier", "down"]);
    assert_eq!(code, 0, "{stderr}");
    let (code, stdout, _) = machine.run(&["ctl", "--provider", "zerotier", "status"]);
    assert_eq!(code, 3, "nothing joined is off");
    assert_eq!(stdout.trim(), "Stopped");
    assert_eq!(machine.panel(ZEROTIER)["header"]["toggleChecked"], false);

    let (code, _, stderr) = machine.run(&["ctl", "--provider", "zerotier", "up"]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        rows(&machine.panel(ZEROTIER), "networks"),
        [("homelab", "Leave"), ("office", "Leave")]
    );
}

#[test]
fn a_zerotier_network_left_by_hand_stays_listed_and_out_of_the_switch() {
    let machine = Machine::with(&["zerotier"]);
    machine.panel(ZEROTIER);

    let office = "e0edd2bebdfce22e";
    let (code, _, stderr) = machine.run(&[
        "ctl",
        "--provider",
        "zerotier",
        "select-network",
        office,
        "--leave",
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        rows(&machine.panel(ZEROTIER), "networks"),
        [("homelab", "Leave"), ("office", "Join")]
    );

    for _ in 0..2 {
        let (code, _, stderr) = machine.run(&["ctl", "--provider", "zerotier", "toggle"]);
        assert_eq!(code, 0, "{stderr}");
    }
    assert_eq!(
        rows(&machine.panel(ZEROTIER), "networks"),
        [("homelab", "Leave"), ("office", "Join")],
        "the switch brings back what it took, not what was left by hand"
    );
}

#[test]
fn a_zerotier_that_refuses_this_user_offers_to_let_them_in() {
    let machine = Machine::with(&["zerotier-denied"]);
    let panel = machine.panel(ZEROTIER);
    let connections = section(&panel, "connections");
    assert_eq!(connections["visible"], true);
    assert_eq!(connections["rows"][0]["action"], "authorize");
    assert_eq!(connections["rows"][0]["label"], "Allow access to ZeroTier");
}

#[test]
fn a_zerotier_network_left_by_id_before_any_panel_is_still_remembered() {
    let machine = Machine::with(&["zerotier"]);
    let (code, _, stderr) = machine.run(&[
        "ctl",
        "--provider",
        "zerotier",
        "select-network",
        "E0EDD2BEBDFCE22E",
        "--leave",
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        rows(&machine.panel(ZEROTIER), "networks"),
        [("homelab", "Leave"), ("e0edd2bebdfce22e", "Join")],
        "one row, under the id as ZeroTier lists it, whatever case was typed"
    );

    let state = machine.home.join("state/tailgauge/networks-zerotier.json");
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path| std::fs::metadata(p).expect("exists").permissions().mode() & 0o777;
    assert_eq!(mode(&state), 0o600, "it names every network joined");
    assert_eq!(mode(state.parent().expect("a dir")), 0o700);
}

#[test]
fn the_zerotier_switch_says_why_it_has_nothing_to_join() {
    let machine = Machine::with(&["zerotier"]);
    for id in ["e0edd2bebde885d3", "e0edd2bebdfce22e"] {
        let (code, _, stderr) = machine.run(&[
            "ctl",
            "--provider",
            "zerotier",
            "select-network",
            id,
            "--leave",
        ]);
        assert_eq!(code, 0, "{stderr}");
    }
    let (code, _, stderr) = machine.run(&["ctl", "--provider", "zerotier", "up"]);
    assert_eq!(code, 1);
    assert!(
        stderr.contains("every network was left by hand"),
        "{stderr}"
    );

    let fresh = Machine::with(&["zerotier"]);
    for id in ["e0edd2bebde885d3", "e0edd2bebdfce22e"] {
        std::fs::remove_file(fresh.home.join(format!("zt-joined-{id}"))).expect("left");
    }
    let (code, _, stderr) = fresh.run(&["ctl", "--provider", "zerotier", "up"]);
    assert_eq!(code, 1);
    assert!(
        stderr.contains("there is no network to join yet"),
        "{stderr}"
    );
}

#[test]
fn watch_wakes_when_a_zerotier_network_is_left_while_another_stays_up() {
    let machine = Machine::with(&["zerotier"]);
    let mut watch = machine
        .command(&["watch", "20"])
        .spawn()
        .expect("the watcher runs");
    let started = std::time::Instant::now();
    while !machine.home.join("read").exists() {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "the watcher never read ZeroTier's networks"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::remove_file(machine.home.join("zt-joined-e0edd2bebdfce22e")).expect("office is left");

    let started = std::time::Instant::now();
    let code = loop {
        if let Some(status) = watch.try_wait().expect("the watcher is waited on") {
            break status.code();
        }
        if started.elapsed() > std::time::Duration::from_secs(10) {
            let _ = watch.kill();
            panic!("leaving one network while homelab stayed up did not wake the watcher");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    assert_eq!(code, Some(0));
}

#[test]
fn the_last_zerotier_network_left_by_hand_keeps_its_row_to_join_it_back() {
    let machine = Machine::with(&["zerotier"]);
    machine.panel(ZEROTIER);
    for id in ["e0edd2bebde885d3", "e0edd2bebdfce22e"] {
        let (code, _, stderr) = machine.run(&[
            "ctl",
            "--provider",
            "zerotier",
            "select-network",
            id,
            "--leave",
        ]);
        assert_eq!(code, 0, "{stderr}");
    }
    let panel = machine.panel(ZEROTIER);
    assert_eq!(panel["header"]["toggleChecked"], false);
    assert_eq!(section(&panel, "networks")["visible"], true);
    assert_eq!(
        rows(&panel, "networks"),
        [("homelab", "Join"), ("office", "Join")]
    );
}

#[test]
fn a_zerotier_that_refuses_this_user_says_so_rather_than_reading_as_off() {
    let machine = Machine::with(&["zerotier-denied"]);
    let panel = machine.panel(ZEROTIER);
    assert_eq!(panel["header"]["toggleVisible"], false, "nothing to switch");
    assert_eq!(panel["header"]["meta"], "ZeroTier needs your permission");
    assert_eq!(panel["header"]["crossed"], false);
    assert_eq!(panel["bar"]["warning"], true);
    assert!(
        panel["bar"]["tooltip"][0]
            .as_str()
            .is_some_and(|line| line.ends_with("needs access")),
        "{}",
        panel["bar"]["tooltip"]
    );

    let (code, stdout, _) = machine.run(&["ctl", "--provider", "zerotier", "status"]);
    assert_eq!(code, 3);
    assert_eq!(
        stdout.trim(),
        "ZeroTier refuses this user: run tailgauge ctl --provider zerotier authorize"
    );
    let (code, _, stderr) = machine.run(&["ctl", "--provider", "zerotier", "toggle"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("refuses this user"), "{stderr}");
}

impl Machine {
    /// What the fake was asked to change, in order: the reads are left out.
    fn profile_calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.home.join("log"))
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.starts_with("switch --list") && !l.starts_with("status"))
            .map(str::to_string)
            .collect()
    }

    fn selected(&self) -> String {
        std::fs::read_to_string(self.home.join("selected"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "aaaa".into())
    }

    /// What the fake CLIs were asked since the last call, oldest first.
    fn calls(&self) -> Vec<String> {
        let path = self.home.join("calls");
        let calls = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = std::fs::remove_file(&path);
        calls.lines().map(str::to_string).collect()
    }
}

#[test]
fn renaming_another_connection_switches_to_it_names_it_and_comes_back() {
    let machine = Machine::with(&["tailscale-profiles"]);
    let (code, _, stderr) = machine.run(&[
        "ctl",
        "--provider",
        "tailscale",
        "rename-account",
        "bbbb",
        "--",
        "-home lab",
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        machine.profile_calls(),
        ["switch bbbb", "set --nickname=-home lab", "switch aaaa"]
    );
    assert_eq!(machine.selected(), "aaaa");

    let (code, _, stderr) = machine.run(&["ctl", "rename-account", "aaaa", "--", "Office"]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        machine.profile_calls().last().map(String::as_str),
        Some("set --nickname=Office"),
        "the selected profile is named where it stands"
    );
}

#[test]
fn a_closed_panel_reads_only_what_the_bar_draws() {
    let machine = Machine::with(&["tailscale-counting"]);

    // Absent is open: a frontend that never says gets the whole panel.
    let full = machine.panel("{}");
    let mut asked = machine.calls();
    asked.sort();
    assert_eq!(
        asked,
        ["exit-node list", "status --json", "switch --list --json"],
        "the whole panel reads everything"
    );
    assert_eq!(full["light"], false);
    assert!(
        !section(&full, "machines")["rows"]
            .as_array()
            .expect("rows")
            .is_empty()
    );
    assert_eq!(full["bar"]["exitNode"], "router");

    let light = machine.panel(r#"{"closed":true}"#);
    assert_eq!(
        machine.calls(),
        ["status --json --peers=false"],
        "a closed panel asks for no peers, no exit-node list and no accounts"
    );
    assert_eq!(light["light"], true);
    assert_eq!(
        light["bar"], full["bar"],
        "the bar describes the machine either way"
    );
    assert_eq!(light["header"], full["header"]);
    assert!(
        section(&light, "machines")["rows"]
            .as_array()
            .expect("rows")
            .is_empty()
    );

    let open = machine.panel(r#"{"closed":false}"#);
    assert_eq!(open["light"], false);
    assert_eq!(machine.calls().len(), 3, "open is the whole panel too");
}

#[test]
fn a_closed_panel_reads_in_full_an_exit_node_it_has_no_name_for() {
    let machine = Machine::with(&["tailscale-counting"]);
    let panel = machine.panel(r#"{"closed":true}"#);
    let asked = machine.calls();
    assert_eq!(asked[0], "status --json --peers=false");
    assert!(
        asked.iter().any(|call| call == "status --json"),
        "no full panel has named the exit node yet: {asked:?}"
    );
    assert_eq!(panel["light"], false);
    assert_eq!(panel["bar"]["exitNode"], "router");

    machine.panel(r#"{"closed":true}"#);
    assert_eq!(
        machine.calls(),
        ["status --json --peers=false"],
        "and named once is enough"
    );
}

#[test]
fn an_exit_node_with_no_name_is_never_remembered_as_named() {
    let offline = Machine::with(&["tailscale-exit-offline"]);
    let panel = offline.panel("{}");
    assert_eq!(panel["bar"]["exitNode"], "", "no row names the exit node");
    assert!(
        !offline.home.join("cache/tailgauge/exit-node.json").exists(),
        "an empty name was remembered"
    );

    let machine = Machine::with(&["tailscale-counting"]);
    let cache = machine.home.join("cache/tailgauge");
    std::fs::create_dir_all(&cache).expect("the cache directory");
    std::fs::write(
        cache.join("exit-node.json"),
        r#"{"provider":"tailscale","id":"nRouterCNTRL","label":""}"#,
    )
    .expect("an empty name from an older binary");
    let panel = machine.panel(r#"{"closed":true}"#);
    assert!(
        machine.calls().iter().any(|call| call == "status --json"),
        "an empty name read as known"
    );
    assert_eq!(panel["bar"]["exitNode"], "router");
    let remembered = std::fs::read_to_string(cache.join("exit-node.json")).expect("remembered");
    assert!(remembered.contains(r#""label":"router""#), "{remembered}");
}

#[test]
fn a_rename_that_fails_still_comes_back_and_says_so() {
    let machine = Machine::with(&["tailscale-profiles"]);
    let (code, _, stderr) = machine.run(&["ctl", "rename-account", "bbbb", "--", "fail"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("could not rename bbbb"), "{stderr}");
    assert_eq!(
        machine.profile_calls(),
        ["switch bbbb", "set --nickname=fail", "switch aaaa"]
    );
    assert_eq!(machine.selected(), "aaaa");

    let (code, _, stderr) = machine.run(&["ctl", "rename-account", "bbbb", "--", "  "]);
    assert_ne!(code, 0);
    assert!(stderr.contains("not blank"), "{stderr}");
    assert_eq!(
        machine.profile_calls().len(),
        3,
        "nothing ran for a blank name"
    );

    let (code, _, stderr) = machine.run(&["ctl", "rename-account", "bbbb", "--", "two\nlines"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("without control characters"), "{stderr}");
    assert_eq!(
        machine.profile_calls().len(),
        3,
        "nothing ran for a name on two lines"
    );
}

#[test]
fn a_frontend_that_does_not_ask_for_a_rename_is_not_offered_one() {
    let machine = Machine::with(&["tailscale-profiles"]);
    let actions = |ui: &str| -> Vec<Value> {
        section(&machine.panel(ui), "connections")["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .filter(|r| r["kind"] == "account")
            .map(|r| r["actions"].clone())
            .collect()
    };
    let older = actions(r#"{"activeProviderId":"tailscale","version":"0.11.0"}"#);
    assert_eq!(older.len(), 2);
    assert!(
        older
            .iter()
            .all(|a| a.as_array().is_some_and(Vec::is_empty)),
        "{older:?}"
    );
    let newer = actions(r#"{"activeProviderId":"tailscale","features":["rename"]}"#);
    assert!(newer.iter().all(|a| a[0]["id"] == "rename"), "{newer:?}");
}

#[test]
fn a_switch_asked_while_a_rename_is_away_waits_for_it_to_come_back() {
    let machine = Machine::with(&["tailscale-profiles"]);
    let mut rename = machine
        .command(&["ctl", "rename-account", "bbbb", "--", "slow"])
        .spawn()
        .expect("the rename starts");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !machine
        .profile_calls()
        .iter()
        .any(|l| l == "set --nickname=slow")
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the rename never got going"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    let (code, _, stderr) = machine.run(&["ctl", "switch-account", "bbbb"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(rename.wait().expect("the rename ends").success());
    assert_eq!(
        machine.profile_calls(),
        [
            "switch bbbb",
            "set --nickname=slow",
            "switch aaaa",
            "switch bbbb"
        ],
        "the switch landed inside the rename"
    );
    assert_eq!(
        machine.selected(),
        "bbbb",
        "the user's switch is the one that stands"
    );
}

#[test]
fn the_switch_flipped_while_a_rename_is_away_waits_for_it_to_come_back() {
    for (asked, ran) in [("down", "down"), ("toggle", "down"), ("up", "up")] {
        let machine = Machine::with(&["tailscale-profiles"]);
        let mut rename = machine
            .command(&["ctl", "rename-account", "bbbb", "--", "slow"])
            .spawn()
            .expect("the rename starts");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !machine
            .profile_calls()
            .iter()
            .any(|l| l == "set --nickname=slow")
        {
            assert!(
                std::time::Instant::now() < deadline,
                "the rename never got going"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        let (code, _, stderr) = machine.run(&["ctl", asked]);
        assert_eq!(code, 0, "{asked}: {stderr}");
        assert!(rename.wait().expect("the rename ends").success());
        assert_eq!(
            machine.profile_calls(),
            ["switch bbbb", "set --nickname=slow", "switch aaaa", ran],
            "{asked} landed on the profile the rename borrowed"
        );
    }
}

#[test]
fn a_profile_id_that_reads_as_an_option_renames_nothing() {
    let machine = Machine::with(&["tailscale-profiles"]);
    let (code, _, stderr) = machine.run(&["ctl", "rename-account", "--", "--list", "Home"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("is not a profile"), "{stderr}");
    assert_eq!(machine.profile_calls(), Vec::<String>::new());
}

#[test]
fn a_rename_without_the_profile_lock_runs_nothing() {
    let machine = Machine::with(&["tailscale-profiles"]);
    std::fs::write(machine.home.join("cache"), "").expect("a cache that is not a directory");
    let (code, _, stderr) = machine.run(&["ctl", "rename-account", "bbbb", "--", "Home"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("profile lock"), "{stderr}");
    assert_eq!(machine.profile_calls(), Vec::<String>::new());
    assert_eq!(machine.selected(), "aaaa");
}

#[test]
fn a_login_left_waiting_does_not_hold_the_switch() {
    let machine = Machine::with(&["tailscale-login"]);
    let mut up = machine
        .command(&["ctl", "up"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("up starts");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(4);
    while !machine.home.join("waiting").exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the login never got going"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    let started = std::time::Instant::now();
    let (code, _, stderr) = machine.run(&["ctl", "down"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        machine.home.join("down").exists(),
        "down never reached the CLI"
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(3),
        "down waited {:?} on a login nobody finished",
        started.elapsed()
    );
    assert!(
        up.try_wait().expect("up is still there").is_none(),
        "the login had already given up, so down proves nothing"
    );
    assert!(
        !machine.home.join("login-ended").exists(),
        "the login had already ended, so down proves nothing"
    );
    std::fs::write(machine.home.join("release"), "").expect("the login is let go");
    let _ = up.wait();
}

#[test]
fn watch_polls_the_light_status() {
    let machine = Machine::with(&["tailscale-counting"]);
    let (code, _, _) = machine.run(&["watch", "1"]);
    assert_eq!(code, 2, "a quiet tailnet expires");
    let asked = machine.calls();
    assert!(
        asked
            .iter()
            .any(|call| call == "status --json --peers=false"),
        "{asked:?}"
    );
    assert!(
        !asked.iter().any(|call| call == "status --json"),
        "watch never needs the peers: {asked:?}"
    );
}

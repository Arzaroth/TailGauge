//! `tailgauge ctl` - driving tailscaled from a key binding or a script.
//!
//! Both panels watch the IPN bus, so whatever this changes shows up in them at
//! once. That is the whole mechanism: there is no socket to talk to, which is
//! why binding `tailgauge-ctl toggle` to a key is enough.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, IsTerminal};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

use tailgauge_core as core;
use tailgauge_core::providers::{Capability, ProviderDescriptor, Switch};

use crate::notify::{self, Notification};
use crate::project::TAILGAUGE;
use crate::tailscale;
use selvedge::{proc, state};

/// `status` answers a script, so it reports the connection rather than a fault.
pub const EXIT_DISCONNECTED: u8 = 3;

/// Set by a caller that owns the screen, so nothing it runs writes on it.
static HEADLESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Say that stdout is not a place to print, whatever it looks like.
///
/// `is_terminal` answers "is a person watching this stream", and for a command
/// line that is the same question as "may a child write here". For the TUI it
/// is not: stdout is a terminal, and it is the one holding a drawn frame, so a
/// daemon's chatter lands on top of the panel.
pub fn take_over_terminal() {
    HEADLESS.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether a child may write to stdout and be read by a person.
fn attended() -> bool {
    !HEADLESS.load(std::sync::atomic::Ordering::Relaxed) && std::io::stdout().is_terminal()
}

pub enum Outcome {
    Ok,
    Disconnected,
    Failed(String),
}

/// Nothing to report to on a terminal - the command already printed there.
/// Bound to a key there is no terminal at all, and a notification is the only
/// way a failure reaches anyone.
fn announce(urgency: &str, summary: &str, body: &str) {
    if attended() {
        return;
    }
    let _ = notify::run(&Notification {
        summary,
        body,
        urgency,
        image: None,
        open: None,
    });
}

/// The provider's own status, through whichever parser it needs.
fn read(provider: &ProviderDescriptor) -> core::StatusResult {
    let raw = crate::gather::status_output(provider, tailgauge_core::providers::Detail::Full)
        .unwrap_or_default();
    provider.backend.parse_status(&raw)
}

/// Why a provider gave no answer, in words a person can act on: a CLI that
/// refuses this user is not the same as one that is down.
fn unanswered(provider: &ProviderDescriptor) -> String {
    match read(provider) {
        core::StatusResult::Unavailable(u) if u.access_denied => format!(
            "{} refuses this user: run tailgauge ctl --provider {} authorize",
            provider.label, provider.id
        ),
        _ => format!("{} is not answering", provider.label),
    }
}

pub fn status(provider: &ProviderDescriptor) -> Outcome {
    let core::StatusResult::Ok(status) = read(provider) else {
        println!("{}", unanswered(provider));
        return Outcome::Disconnected;
    };

    if !status.running {
        println!("{}", idle_line(&status.daemon_state));
        return Outcome::Disconnected;
    }

    println!("{}", connected_line(&status.self_name, &status.self_ip));
    if provider.capabilities.has(Capability::ExitNodes)
        && let Some(node) = tailscale::current_exit_node()
    {
        println!("Exit node: {node}");
    }
    Outcome::Ok
}

/// What `status` says when the daemon is not carrying traffic. A script reads
/// the exit code; a person reads this.
fn idle_line(daemon_state: &str) -> &str {
    match daemon_state {
        "NeedsLogin" => "Needs login",
        "" | "Unknown" => "Disconnected",
        other => other,
    }
}

fn connected_line(self_name: &str, self_ip: &str) -> String {
    let name = if self_name.is_empty() {
        "unknown"
    } else {
        self_name
    };
    let ip = if self_ip.is_empty() {
        "no address"
    } else {
        self_ip
    };
    format!("Connected as {name} ({ip})")
}

pub fn up(provider: &ProviderDescriptor) -> Outcome {
    up_holding_the_lock(provider, profile_lock(provider))
}

/// A login left waiting in the browser lets go of the lock as soon as its URL
/// is out, or `down` and every switch would wait on the user.
fn up_holding_the_lock(provider: &ProviderDescriptor, lock: Option<File>) -> Outcome {
    let Switch::Connection { up: argv, .. } = provider.backend.switch() else {
        return rejoin(provider);
    };
    if attended() {
        return match Command::new(&argv[0]).args(&argv[1..]).status() {
            Ok(s) if s.success() => Outcome::Ok,
            _ => Outcome::Failed(format!("{} failed", argv.join(" "))),
        };
    }

    // Bound to a key there is no terminal for `tailscale up` to print its
    // login URL on, so it is scraped out of the stream the way the panels do.
    // `up` waits for the login to finish, so the page opens while it waits.
    run_opening_login(&argv, provider.backend.unattended_up_env(), |url| {
        drop(lock);
        announce(
            "normal",
            "Authorize this device",
            &format!("Opening the {} login page", provider.label),
        );
        let _ = Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    });

    if matches!(read(provider), core::StatusResult::Ok(status) if status.running) {
        return Outcome::Ok;
    }
    announce(
        "critical",
        &format!("Could not turn {} on", provider.label),
        "Run tailgauge ctl up for the reason",
    );
    Outcome::Failed(format!("could not turn {} on", provider.label))
}

/// Run `tailscale up` to completion, handing the first login URL it prints on
/// either stream to `open` as soon as it appears.
fn run_opening_login(argv: &[String], env: &[(&str, &str)], open: impl FnOnce(String)) {
    let Ok(mut child) = Command::new(&argv[0])
        .args(&argv[1..])
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return;
    };

    let (tx, rx) = mpsc::channel();
    for stream in [
        child.stdout.take().map(readable),
        child.stderr.take().map(readable),
    ]
    .into_iter()
    .flatten()
    {
        let tx = tx.clone();
        thread::spawn(move || {
            for line in stream.lines().map_while(Result::ok) {
                if let Some(url) = login_url(&line) {
                    let _ = tx.send(url);
                }
            }
        });
    }
    drop(tx);

    if let Some(url) = rx.iter().next() {
        open(url);
    }
    let _ = child.wait();
}

fn readable(pipe: impl std::io::Read + Send + 'static) -> BufReader<Box<dyn std::io::Read + Send>> {
    BufReader::new(Box::new(pipe))
}

fn login_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let rest = &line[start..];
    let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

pub fn down(provider: &ProviderDescriptor) -> Outcome {
    let _lock = profile_lock(provider);
    down_holding_the_lock(provider)
}

fn down_holding_the_lock(provider: &ProviderDescriptor) -> Outcome {
    let Switch::Connection { down: argv, .. } = provider.backend.switch() else {
        return leave_all(provider);
    };
    if proc::run_quiet(&argv[0], &argv[1..]) {
        return Outcome::Ok;
    }
    announce(
        "critical",
        &format!("Could not turn {} off", provider.label),
        "Run tailgauge ctl down for the reason",
    );
    Outcome::Failed(format!("could not turn {} off", provider.label))
}

/// A provider with no connection of its own comes up by joining again every
/// network it was taken off, and every one it has joined is remembered first.
fn rejoin(provider: &ProviderDescriptor) -> Outcome {
    let Some(joined) = crate::networks::joined(provider) else {
        return Outcome::Failed(unanswered(provider));
    };
    let known = crate::networks::observe(provider, &joined);
    let missing = crate::networks::to_rejoin(&known, &joined);
    if missing.is_empty() && joined.is_empty() {
        let why = if known.is_empty() {
            "There is no network to join yet"
        } else {
            "Every network was left by hand"
        };
        announce(
            "critical",
            &format!("Could not turn {} on", provider.label),
            why,
        );
        return Outcome::Failed(format!(
            "{}: join one from its row or with tailgauge ctl --provider {} select-network ID",
            why.to_lowercase(),
            provider.id
        ));
    }
    let failed: Vec<&str> = missing
        .into_iter()
        .filter(|n| !switch_network(provider, &n.id, true))
        .map(|n| n.id.as_str())
        .collect();
    if failed.is_empty() {
        return Outcome::Ok;
    }
    announce(
        "critical",
        &format!("Could not turn {} on", provider.label),
        &format!("Could not join {}", failed.join(", ")),
    );
    Outcome::Failed(format!("could not join {}", failed.join(", ")))
}

/// Leave every network joined, remembering each so `rejoin` can bring it
/// back.
fn leave_all(provider: &ProviderDescriptor) -> Outcome {
    let Some(joined) = crate::networks::joined(provider) else {
        return Outcome::Failed(unanswered(provider));
    };
    if let Err(e) = crate::networks::take(provider, &joined) {
        announce(
            "critical",
            &format!("Could not turn {} off", provider.label),
            "Could not remember its networks, so none was left",
        );
        return Outcome::Failed(format!(
            "could not remember the {} networks to join back ({e}), so none was left",
            provider.label
        ));
    }
    let failed: Vec<&str> = joined
        .iter()
        .filter(|n| !switch_network(provider, &n.id, false))
        .map(|n| n.id.as_str())
        .collect();
    if failed.is_empty() {
        return Outcome::Ok;
    }
    announce(
        "critical",
        &format!("Could not turn {} off", provider.label),
        &format!("Could not leave {}", failed.join(", ")),
    );
    Outcome::Failed(format!("could not leave {}", failed.join(", ")))
}

fn switch_network(provider: &ProviderDescriptor, network_id: &str, join: bool) -> bool {
    provider
        .backend
        .select_network(network_id, join)
        .is_some_and(|argv| proc::run_quiet(&argv[0], &argv[1..]))
}

pub fn toggle(provider: &ProviderDescriptor) -> Outcome {
    // One lock for the read and the change: a flock is per open file, so
    // calling `up` or `down` here would wait on this very lock.
    let lock = profile_lock(provider);
    let core::StatusResult::Ok(status) = read(provider) else {
        return Outcome::Failed(unanswered(provider));
    };
    // Not `on && down || up`: a failed `down` would fall through and turn it
    // back on again.
    if status.running {
        down_holding_the_lock(provider)
    } else {
        up_holding_the_lock(provider, lock)
    }
}

/// The address a row's peer is reached at.
///
/// The frontend hands back the payload the model gave it rather than working
/// the address out itself: a Mullvad node is set by address and a tailnet one
/// by name, and that is the model's rule to keep.
pub fn target_of(peer_json: &str) -> Result<String, String> {
    let peer: core::Peer =
        serde_json::from_str(peer_json).map_err(|e| format!("--peer is not a peer: {e}"))?;
    Ok(if peer.exit_node {
        // Already the exit node, so the click is a disconnection.
        String::new()
    } else {
        core::panel::exit_node_target(&peer)
    })
}

pub fn address_of(peer_json: &str) -> Result<String, String> {
    let peer: core::Peer =
        serde_json::from_str(peer_json).map_err(|e| format!("--peer is not a peer: {e}"))?;
    Ok(core::panel::peer_address(&peer))
}

pub fn exit_node(provider: &ProviderDescriptor, target: Option<&str>) -> Outcome {
    if !provider.capabilities.has(Capability::ExitNodes) {
        return Outcome::Failed(format!("{} has no exit nodes", provider.label));
    }
    let Some(target) = target else {
        println!(
            "{}",
            tailscale::current_exit_node().unwrap_or_else(|| "none".into())
        );
        return Outcome::Ok;
    };

    let Some(argv) = provider.backend.set_exit_node(requested_node(target)) else {
        return Outcome::Failed(format!("{} cannot set an exit node", provider.label));
    };
    let _lock = profile_lock(provider);
    if proc::run_quiet(&argv[0], &argv[1..]) {
        return Outcome::Ok;
    }
    announce("critical", "Could not set the exit node", target);
    Outcome::Failed(format!("could not set the exit node to {target}"))
}

/// The empty target is how every provider is told to stop using an exit node,
/// and the three words for it are what a person types at a prompt.
fn requested_node(target: &str) -> &str {
    match target.to_lowercase().as_str() {
        "off" | "none" | "clear" => "",
        _ => target,
    }
}

/// Held while anything changes which profile is selected, or acts on the
/// selected one: up, down, toggle, a switch, an exit node and a rename. Renaming a profile that is not selected switches to it and
/// back, and a switch or an exit node landing in between would act on the
/// wrong profile: every frontend runs these through here, so they queue here.
/// Without a lock the command still runs: it is one more race, not a reason
/// to refuse the user. A rename is the exception, since it is the one that
/// borrows a profile and could name the wrong one.
fn profile_lock(provider: &ProviderDescriptor) -> Option<File> {
    let path = state::cache_dir(&TAILGAUGE).join(format!("profile-{}.lock", provider.id));
    fs::create_dir_all(path.parent()?).ok()?;
    let lock = File::create(path).ok()?;
    lock.lock().ok()?;
    Some(lock)
}

pub fn switch_account(provider: &ProviderDescriptor, account_id: &str) -> Outcome {
    let Some(argv) = provider.backend.switch_account(account_id) else {
        return Outcome::Failed(format!("{} has no profiles to switch", provider.label));
    };
    let _lock = profile_lock(provider);
    if proc::run_quiet(&argv[0], &argv[1..]) {
        return Outcome::Ok;
    }
    announce("critical", "Could not switch profile", account_id);
    Outcome::Failed(format!("could not switch to {account_id}"))
}

/// Name a profile. The provider names only the selected one, so another is
/// switched to, named, and switched away from again.
pub fn rename_account(provider: &ProviderDescriptor, account_id: &str, name: &str) -> Outcome {
    if account_id.is_empty() {
        return Outcome::Failed("no profile to rename".into());
    }
    if account_id.starts_with('-') {
        return Outcome::Failed(format!("{account_id} is not a profile"));
    }
    if name.trim().is_empty() {
        return Outcome::Failed(format!("{account_id} needs a name that is not blank"));
    }
    if name.chars().any(char::is_control) {
        return Outcome::Failed(format!(
            "{account_id} needs a name on one line, without control characters"
        ));
    }
    let name = name.trim();
    let Some(set) = provider.backend.rename_account(name) else {
        return Outcome::Failed(format!("{} has no profiles to rename", provider.label));
    };
    let Some(_lock) = profile_lock(provider) else {
        return Outcome::Failed(format!(
            "could not take the profile lock, so {account_id} was not renamed"
        ));
    };
    let selected = selected_account(provider);
    match rename_in_turn(provider, account_id, &selected, &set, &mut |argv| {
        proc::run_quiet(&argv[0], &argv[1..])
    }) {
        Ok(()) => Outcome::Ok,
        Err(why) => {
            announce("critical", "Could not rename the connection", &why);
            Outcome::Failed(why)
        }
    }
}

fn selected_account(provider: &ProviderDescriptor) -> String {
    provider
        .backend
        .accounts()
        .and_then(|argv| crate::gather::run_bounded(&argv, crate::gather::READ_LIMIT))
        .filter(|out| out.status.success())
        .map(|out| core::parse_accounts(&String::from_utf8_lossy(&out.stdout)).selected_account_id)
        .unwrap_or_default()
}

/// The switch back runs whatever happened before it, and the first failure is
/// the one reported: a profile put back must not hide a name that was not set.
fn rename_in_turn(
    provider: &ProviderDescriptor,
    account_id: &str,
    selected: &str,
    set: &[String],
    run: &mut dyn FnMut(&[String]) -> bool,
) -> Result<(), String> {
    if account_id == selected {
        return run(set)
            .then_some(())
            .ok_or_else(|| format!("could not rename {account_id}"));
    }
    if selected.is_empty() {
        return Err(format!(
            "could not tell which profile is selected, so {account_id} was not renamed"
        ));
    }
    let (Some(there), Some(back)) = (
        provider.backend.switch_account(account_id),
        provider.backend.switch_account(selected),
    ) else {
        return Err(format!("{} has no profiles to switch", provider.label));
    };
    let renamed = if !run(&there) {
        Err(format!("could not switch to {account_id} to rename it"))
    } else if !run(set) {
        Err(format!("could not rename {account_id}"))
    } else {
        Ok(())
    };
    let restored = run(&back);
    renamed.and_then(|()| {
        restored
            .then_some(())
            .ok_or_else(|| format!("renamed {account_id}, but could not switch back to {selected}"))
    })
}

pub fn select_network(provider: &ProviderDescriptor, network_id: &str, join: bool) -> Outcome {
    let network_id = &provider.backend.network_id(network_id);
    let Some(argv) = provider.backend.select_network(network_id, join) else {
        return Outcome::Failed(format!("{} has no networks", provider.label));
    };
    if proc::run_quiet(&argv[0], &argv[1..]) {
        // What the user joins or leaves by hand is what the switch brings
        // back, or leaves alone, the next time it comes on.
        if provider.backend.switch().by_networks()
            && let Err(e) = crate::networks::want(provider, network_id, join)
        {
            let done = if join { "Joined" } else { "Left" };
            announce(
                "critical",
                &format!("{done} {network_id}, but could not remember it"),
                "The switch may not bring it back as you left it",
            );
            return Outcome::Failed(format!(
                "{} {network_id}, but could not remember it ({e})",
                done.to_lowercase()
            ));
        }
        return Outcome::Ok;
    }
    let what = if join { "join" } else { "leave" };
    announce("critical", &format!("Could not {what} {network_id}"), "");
    Outcome::Failed(format!("could not {what} {network_id}"))
}

/// Let this user drive a provider whose CLI refuses them: Tailscale's
/// operator, ZeroTier's service token.
///
/// `pkexec` because it needs root, and the user name is resolved by the shell
/// that runs it rather than read here: a widget started without one in its
/// environment would otherwise authorize nobody.
pub fn authorize(provider: &ProviderDescriptor) -> Outcome {
    let Some(authorization) = provider.backend.authorization() else {
        return Outcome::Failed(format!("{} has no user to authorize", provider.label));
    };
    let mut command = Command::new("sh");
    command.arg("-c").arg(authorization.command);
    if !attended() {
        // pkexec would otherwise draw its own prompt over whatever is on
        // screen, and there is no way to type into it from here.
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
    match command.status() {
        Ok(status) if status.success() => Outcome::Ok,
        _ => {
            announce(
                "critical",
                &format!("Could not authorize {}", provider.label),
                "Run tailgauge ctl authorize for the reason",
            );
            Outcome::Failed(format!("could not authorize {}", provider.label))
        }
    }
}

pub fn exit_nodes(provider: &ProviderDescriptor) -> Outcome {
    let Some(argv) = provider.backend.exit_node_list() else {
        return Outcome::Failed(format!("{} has no exit nodes", provider.label));
    };
    match proc::run(&argv[0], &argv[1..]) {
        Ok(out) => {
            print!("{}", String::from_utf8_lossy(&out.stdout));
            if out.status.success() {
                Outcome::Ok
            } else {
                Outcome::Failed(format!("{} failed", argv.join(" ")))
            }
        }
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tailgauge_core::providers::provider_by_id;

    fn tailscale() -> &'static ProviderDescriptor {
        provider_by_id("tailscale").expect("tailscale is a provider")
    }

    fn netbird() -> &'static ProviderDescriptor {
        provider_by_id("netbird").expect("netbird is a provider")
    }

    fn why(outcome: Outcome) -> String {
        match outcome {
            Outcome::Failed(why) => why,
            Outcome::Ok => panic!("it went ahead"),
            Outcome::Disconnected => panic!("it reported a connection"),
        }
    }

    /// What a frontend hands back is what the panel gave it, so the cases are
    /// built the same way rather than written out by hand.
    fn payload(peer: &core::Peer) -> String {
        serde_json::to_string(peer).expect("a peer serializes")
    }

    fn tailnet_peer() -> core::Peer {
        core::Peer {
            id: "n1".into(),
            host_name: "box".into(),
            dns_name: "box.tail.ts.net.".into(),
            display_name: "box".into(),
            ipv4: vec!["100.64.0.1".into()],
            online: true,
            exit_node_option: true,
            ..core::Peer::default()
        }
    }

    fn mullvad_peer() -> core::Peer {
        core::Peer {
            id: "n2".into(),
            host_name: "de-ber-wg-001".into(),
            dns_name: "de-ber-wg-001.mullvad.ts.net.".into(),
            display_name: "de-ber-wg-001".into(),
            ipv4: vec!["100.64.0.9".into()],
            online: true,
            exit_node_option: true,
            mullvad: true,
            ..core::Peer::default()
        }
    }

    #[test]
    fn the_login_url_is_scraped_out_of_whatever_surrounds_it() {
        assert_eq!(login_url("To authenticate, visit:\n").as_deref(), None);
        assert_eq!(
            login_url("\thttps://login.tailscale.com/a/1234abcd").as_deref(),
            Some("https://login.tailscale.com/a/1234abcd")
        );
        assert_eq!(
            login_url("visit https://login.tailscale.com/a/1234abcd to log in").as_deref(),
            Some("https://login.tailscale.com/a/1234abcd"),
            "the URL must not swallow the rest of the sentence"
        );
    }

    #[test]
    fn a_daemon_that_is_not_carrying_traffic_says_why() {
        assert_eq!(idle_line("NeedsLogin"), "Needs login");
        assert_eq!(idle_line(""), "Disconnected");
        assert_eq!(idle_line("Unknown"), "Disconnected");
        // Anything else the daemon calls itself is worth printing as it stands
        // rather than flattening into "Disconnected".
        assert_eq!(idle_line("Starting"), "Starting");
    }

    #[test]
    fn a_connection_missing_its_name_or_address_still_reads_as_a_sentence() {
        assert_eq!(
            connected_line("box", "100.64.0.1"),
            "Connected as box (100.64.0.1)"
        );
        assert_eq!(connected_line("", ""), "Connected as unknown (no address)");
    }

    #[test]
    fn the_words_for_no_exit_node_all_mean_the_empty_target() {
        for word in ["off", "none", "clear", "OFF", "None"] {
            assert_eq!(requested_node(word), "", "{word}");
        }
        assert_eq!(requested_node("de-ber-wg-001"), "de-ber-wg-001");
    }

    #[test]
    fn the_operator_is_the_user_running_the_command_rather_than_the_one_here() {
        // Resolved by the shell that runs it: a widget started without a user
        // in its environment would otherwise authorize nobody.
        let command = tailscale()
            .backend
            .authorization()
            .expect("tailscale")
            .command;
        assert!(command.starts_with("pkexec tailscale set --operator="));
        assert!(command.contains("$(id -un)"));
    }

    #[test]
    fn a_peer_that_is_already_the_exit_node_resolves_to_a_disconnection() {
        let mut routing = tailnet_peer();
        routing.exit_node = true;
        assert_eq!(target_of(&payload(&routing)).as_deref(), Ok(""));
        assert_eq!(
            target_of(&payload(&tailnet_peer())).as_deref(),
            Ok("box.tail.ts.net")
        );
    }

    #[test]
    fn a_mullvad_node_is_routed_through_by_address_and_a_tailnet_one_by_name() {
        // A Mullvad node is not in the peer list under a name the CLI will
        // take back, so its address is the only handle on it.
        assert_eq!(
            target_of(&payload(&mullvad_peer())).as_deref(),
            Ok("100.64.0.9")
        );
        assert_eq!(
            address_of(&payload(&mullvad_peer())).as_deref(),
            Ok("de-ber-wg-001.mullvad.ts.net"),
            "the address it is shown and copied under is still the name"
        );
        assert_eq!(
            address_of(&payload(&tailnet_peer())).as_deref(),
            Ok("box.tail.ts.net")
        );
    }

    #[test]
    fn a_payload_that_is_not_a_peer_is_refused_rather_than_guessed_at() {
        for bad in ["not json", "[]", "{}", "null"] {
            assert!(target_of(bad).is_err(), "{bad}");
            assert!(address_of(bad).is_err(), "{bad}");
        }
    }

    /// Each of these returns before anything is spawned, which is what keeps
    /// one provider's command off another provider's daemon.
    #[test]
    fn a_provider_is_never_asked_for_what_it_does_not_have() {
        assert_eq!(
            why(exit_node(netbird(), Some("de-ber-wg-001"))),
            "NetBird has no exit nodes"
        );
        assert_eq!(why(exit_nodes(netbird())), "NetBird has no exit nodes");
        assert_eq!(
            why(switch_account(netbird(), "acct-1")),
            "NetBird has no profiles to switch"
        );
        assert_eq!(
            why(authorize(netbird())),
            "NetBird has no user to authorize"
        );
        assert_eq!(
            why(rename_account(netbird(), "acct-1", "work")),
            "NetBird has no profiles to rename"
        );
        assert_eq!(
            why(select_network(tailscale(), "net-1", true)),
            "Tailscale has no networks"
        );
    }

    /// Runs a rename against a fake that records each argv and fails the ones
    /// named, and answers what it ran and what was reported.
    fn rename_with(
        account_id: &str,
        selected: &str,
        failing: &[&str],
    ) -> (Vec<String>, Result<(), String>) {
        let set = tailscale()
            .backend
            .rename_account("Home lab")
            .expect("tailscale names a profile");
        let mut ran = Vec::new();
        let outcome = rename_in_turn(tailscale(), account_id, selected, &set, &mut |argv| {
            let line = argv.join(" ");
            let ok = !failing.contains(&line.as_str());
            ran.push(line);
            ok
        });
        (ran, outcome)
    }

    #[test]
    fn the_selected_profile_is_named_where_it_stands() {
        let (ran, outcome) = rename_with("aaaa", "aaaa", &[]);
        assert_eq!(ran, ["tailscale set --nickname=Home lab"]);
        assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn another_profile_is_switched_to_named_and_switched_away_from() {
        let (ran, outcome) = rename_with("bbbb", "aaaa", &[]);
        assert_eq!(
            ran,
            [
                "tailscale switch bbbb",
                "tailscale set --nickname=Home lab",
                "tailscale switch aaaa"
            ]
        );
        assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn a_failed_rename_still_switches_back_and_says_the_rename_failed() {
        let (ran, outcome) = rename_with("bbbb", "aaaa", &["tailscale set --nickname=Home lab"]);
        assert_eq!(
            ran.last().map(String::as_str),
            Some("tailscale switch aaaa")
        );
        assert_eq!(outcome, Err("could not rename bbbb".into()));

        let (ran, outcome) = rename_with("bbbb", "aaaa", &["tailscale switch bbbb"]);
        assert_eq!(
            ran,
            ["tailscale switch bbbb", "tailscale switch aaaa"],
            "nothing is named on a profile that was not reached"
        );
        assert_eq!(outcome, Err("could not switch to bbbb to rename it".into()));
    }

    #[test]
    fn a_profile_left_behind_is_reported_even_when_the_name_was_set() {
        let (_, outcome) = rename_with("bbbb", "aaaa", &["tailscale switch aaaa"]);
        assert_eq!(
            outcome,
            Err("renamed bbbb, but could not switch back to aaaa".into())
        );
    }

    #[test]
    fn a_rename_that_cannot_tell_where_to_come_back_to_changes_nothing() {
        let (ran, outcome) = rename_with("bbbb", "", &[]);
        assert!(ran.is_empty(), "{ran:?}");
        assert!(outcome.is_err());
    }

    #[test]
    fn a_blank_name_is_refused_before_anything_runs() {
        for blank in ["", "   ", "\t\n"] {
            assert_eq!(
                why(rename_account(tailscale(), "aaaa", blank)),
                "aaaa needs a name that is not blank"
            );
        }
        assert_eq!(
            why(rename_account(tailscale(), "", "work")),
            "no profile to rename"
        );
    }

    #[test]
    fn a_profile_id_that_reads_as_an_option_is_refused_before_anything_runs() {
        for id in ["--list", "-h"] {
            assert_eq!(
                why(rename_account(tailscale(), id, "Home")),
                format!("{id} is not a profile")
            );
        }
    }

    #[test]
    fn a_name_with_a_control_character_is_refused_before_anything_runs() {
        for name in [
            "home\nlab",
            "home\rlab",
            "home\tlab",
            "\u{1b}[31mred",
            "nul\0",
            "Home\n",
            "\tHome",
        ] {
            assert_eq!(
                why(rename_account(tailscale(), "aaaa", name)),
                "aaaa needs a name on one line, without control characters",
                "{name:?}"
            );
        }
    }
}

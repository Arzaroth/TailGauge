use super::{Authorization, Backend, Switch, argv};
use crate::status::StatusResult;

#[derive(Debug)]
pub struct Tailscale;

impl Backend for Tailscale {
    fn status(&self) -> Vec<String> {
        argv(&["tailscale", "status", "--json"])
    }

    fn light_status(&self) -> Option<Vec<String>> {
        Some(argv(&["tailscale", "status", "--json", "--peers=false"]))
    }

    fn parse_status(&self, raw: &str) -> StatusResult {
        crate::status::parse_status(raw)
    }

    fn switch(&self) -> Switch {
        Switch::Connection {
            up: argv(&["tailscale", "up"]),
            down: argv(&["tailscale", "down"]),
        }
    }

    fn exit_node_list(&self) -> Option<Vec<String>> {
        Some(argv(&["tailscale", "exit-node", "list"]))
    }

    fn accounts(&self) -> Option<Vec<String>> {
        Some(argv(&["tailscale", "switch", "--list", "--json"]))
    }

    fn events(&self) -> Option<Vec<String>> {
        Some(argv(&["tailscale", "debug", "watch-ipn"]))
    }

    fn event_markers(&self) -> &'static [&'static str] {
        &[
            "\"State\"",
            "\"Prefs\"",
            "\"LoginFinished\"",
            "\"BackendState\"",
        ]
    }

    fn switch_account(&self, account_id: &str) -> Option<Vec<String>> {
        Some(argv(&["tailscale", "switch", account_id]))
    }

    fn rename_account(&self, nickname: &str) -> Option<Vec<String>> {
        Some(vec![
            "tailscale".into(),
            "set".into(),
            format!("--nickname={nickname}"),
        ])
    }

    fn authorization(&self) -> Option<Authorization> {
        Some(Authorization {
            command: r#"pkexec tailscale set --operator="$(id -un)""#,
            label: "Authorize Tailscale operator",
            sublabel: "Allow this user to operate this Tailscale profile",
        })
    }

    fn set_exit_node(&self, target: &str) -> Option<Vec<String>> {
        Some(vec![
            "tailscale".into(),
            "set".into(),
            format!("--exit-node={target}"),
        ])
    }
}

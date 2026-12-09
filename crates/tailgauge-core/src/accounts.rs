//! `tailscale switch --list --json`, and the label a switcher row shows.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::peer::text;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountsResult {
    pub accounts: Vec<Account>,
    #[serde(rename = "selectedAccountId")]
    pub selected_account_id: String,
    #[serde(rename = "selectedAccountLabel")]
    pub selected_account_label: String,
}

/// The first key of each group that carries a value, because the CLI has
/// spelled these differently across versions and both spellings are still out
/// there on machines that have not updated.
fn first_of(raw: &Value, keys: &[&str]) -> String {
    for key in keys {
        let value = text(raw.get(*key));
        if !value.is_empty() {
            return value;
        }
    }
    String::new()
}

pub fn parse_accounts(raw: &str) -> AccountsResult {
    let text = raw.trim();
    if text.is_empty() {
        return AccountsResult::default();
    }
    let Ok(parsed) = serde_json::from_str::<Value>(text) else {
        return AccountsResult::default();
    };
    let Some(entries) = parsed.as_array() else {
        return AccountsResult::default();
    };

    let mut accounts = Vec::new();
    let mut selected: Option<Account> = None;
    for entry in entries {
        let account = Account {
            id: first_of(entry, &["id", "ID"]),
            nickname: Some(first_of(entry, &["nickname", "Nickname", "name", "Name"])),
            tailnet: Some(first_of(entry, &["tailnet", "Tailnet"])),
            account: Some(first_of(
                entry,
                &[
                    "account",
                    "Account",
                    "loginName",
                    "LoginName",
                    "user",
                    "User",
                ],
            )),
            selected: Some(
                entry.get("selected") == Some(&Value::Bool(true))
                    || entry.get("Selected") == Some(&Value::Bool(true)),
            ),
        };
        if account.selected == Some(true) {
            selected = Some(account.clone());
        }
        accounts.push(account);
    }

    let selected_account_label = account_labels(&accounts)
        .into_iter()
        .zip(&accounts)
        .find(|(_, a)| a.selected == Some(true))
        .map(|(label, _)| label)
        .unwrap_or_default();
    AccountsResult {
        selected_account_id: selected.as_ref().map(|a| a.id.clone()).unwrap_or_default(),
        selected_account_label,
        accounts,
    }
}

/// Every account's label. A label two accounts share is lengthened, only for
/// the accounts that share it, until none does: the login, then the label
/// with the login, then the label with the id.
pub fn account_labels(accounts: &[Account]) -> Vec<String> {
    let ladders: Vec<Vec<String>> = accounts
        .iter()
        .map(|account| {
            let label = account_label(account);
            let login = account.account.clone().unwrap_or_default();
            let mut rungs = vec![label.clone()];
            if !login.is_empty() {
                rungs.push(login.clone());
                rungs.push(format!("{label} ({login})"));
            }
            rungs.push(format!("{label} ({})", account.id));
            rungs
        })
        .collect();
    let mut rung = vec![0; accounts.len()];
    loop {
        let labels: Vec<&String> = ladders.iter().zip(&rung).map(|(l, &r)| &l[r]).collect();
        let mut moved = false;
        for (i, label) in labels.iter().enumerate() {
            let shared = labels.iter().filter(|other| *other == label).count() > 1;
            if shared && rung[i] + 1 < ladders[i].len() {
                rung[i] += 1;
                moved = true;
            }
        }
        if !moved {
            return labels.into_iter().cloned().collect();
        }
    }
}

/// What to call an account, in the order a person would recognise it.
pub fn account_label(account: &Account) -> String {
    let nickname = account
        .nickname
        .as_ref()
        .filter(|nickname| account.account.as_ref() != Some(*nickname));
    for value in [nickname, account.tailnet.as_ref(), account.account.as_ref()]
        .into_iter()
        .flatten()
    {
        if !value.is_empty() {
            return value.clone();
        }
    }
    if account.id.is_empty() {
        "Unknown account".to_string()
    } else {
        account.id.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_and_nonsense_both_read_as_no_accounts() {
        assert_eq!(parse_accounts(""), AccountsResult::default());
        assert_eq!(parse_accounts("not json"), AccountsResult::default());
        assert_eq!(
            parse_accounts("{}"),
            AccountsResult::default(),
            "an object is not a list"
        );
    }

    #[test]
    fn the_selected_account_is_reported_by_id_and_by_label() {
        let parsed = parse_accounts(
            r#"[{"id":"1","nickname":"work"},{"id":"2","tailnet":"home.ts.net","selected":true}]"#,
        );
        assert_eq!(parsed.accounts.len(), 2);
        assert_eq!(parsed.selected_account_id, "2");
        assert_eq!(parsed.selected_account_label, "home.ts.net");
    }

    #[test]
    fn either_spelling_the_cli_has_used_is_read() {
        let parsed = parse_accounts(r#"[{"ID":"7","Name":"Work","Selected":true}]"#);
        assert_eq!(parsed.selected_account_id, "7");
        assert_eq!(parsed.selected_account_label, "Work");
    }

    #[test]
    fn a_nickname_that_only_repeats_the_login_yields_to_the_tailnet() {
        let mirrored = Account {
            id: "1".into(),
            nickname: Some("ada@example.com".into()),
            tailnet: Some("lab.example.com".into()),
            account: Some("ada@example.com".into()),
            ..Account::default()
        };
        assert_eq!(account_label(&mirrored), "lab.example.com");

        let no_tailnet = Account {
            tailnet: None,
            ..mirrored.clone()
        };
        assert_eq!(account_label(&no_tailnet), "ada@example.com");

        let chosen = Account {
            nickname: Some("lab".into()),
            ..mirrored
        };
        assert_eq!(account_label(&chosen), "lab");
    }

    #[test]
    fn only_a_shared_label_gives_way_to_the_login() {
        let on = |id: &str, tailnet: &str, login: &str| Account {
            id: id.into(),
            nickname: Some(login.into()),
            tailnet: Some(tailnet.into()),
            account: Some(login.into()),
            ..Account::default()
        };
        let accounts = [
            on("1", "example.com", "ada@example.com"),
            on("2", "example.com", "admin@example.com"),
            on("3", "lab.example.com", "ada@example.com"),
        ];
        assert_eq!(
            account_labels(&accounts),
            ["ada@example.com", "admin@example.com", "lab.example.com"]
        );
    }

    #[test]
    fn a_login_that_lands_on_another_label_is_lengthened_again() {
        let named = |id: &str, nickname: &str, login: &str| Account {
            id: id.into(),
            nickname: Some(nickname.into()),
            account: Some(login.into()),
            ..Account::default()
        };
        let accounts = [
            named("a", "work", "ada@example.com"),
            named("b", "work", "admin@example.com"),
            named("c", "ada@example.com", "claire@example.com"),
        ];
        assert_eq!(
            account_labels(&accounts),
            [
                "work (ada@example.com)",
                "admin@example.com",
                "claire@example.com"
            ]
        );

        let twins = [
            named("x", "home", "ada@example.com"),
            named("y", "home", "ada@example.com"),
        ];
        assert_eq!(account_labels(&twins), ["home (x)", "home (y)"]);
    }

    #[test]
    fn a_label_falls_through_to_whatever_is_left() {
        let by_id = Account {
            id: "9".into(),
            ..Account::default()
        };
        assert_eq!(account_label(&by_id), "9");
        assert_eq!(account_label(&Account::default()), "Unknown account");
    }
}

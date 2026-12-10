//! What a frontend hands the resolver: everything it has read, and nothing it
//! has decided.

use serde::{Deserialize, Serialize};

use crate::accounts::Account;
use crate::network::Network;
use crate::peer::Peer;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProviderState {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub installed: bool,
}

/// One provider's state, gathered whether or not the panel is showing it: the
/// bar describes the machine, not the view.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProviderSummary {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub running: bool,
    #[serde(default, rename = "needsLogin")]
    pub needs_login: bool,
    #[serde(default, rename = "selfName")]
    pub self_name: String,
    #[serde(default, rename = "selfIp")]
    pub self_ip: String,
    #[serde(default)]
    pub state: String,
    /// Its CLI refuses this user, so nothing else here is known.
    #[serde(default, rename = "accessDenied")]
    pub access_denied: bool,
}

/// What `tailgauge --check-update` last reported, as the panel reads it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateInfo {
    #[serde(default)]
    pub current: String,
    #[serde(default)]
    pub latest: String,
    #[serde(default)]
    pub available: bool,
    /// What upgrades this install when `--update` may not, such as the
    /// package manager that owns it; empty when the binary replaces itself.
    #[serde(default, rename = "upgradedBy")]
    pub upgraded_by: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelState {
    pub providers: Option<Vec<ProviderState>>,
    #[serde(rename = "activeProviderId")]
    pub active_provider_id: String,
    pub summaries: Option<Vec<ProviderSummary>>,
    /// Oldest connection first.
    #[serde(rename = "connectedOrder")]
    pub connected_order: Vec<String>,
    pub installed: bool,
    pub running: bool,
    pub active: bool,
    #[serde(rename = "needsLogin")]
    pub needs_login: bool,
    pub busy: bool,
    pub helpers: bool,
    pub updating: bool,
    #[serde(rename = "selfName")]
    pub self_name: String,
    #[serde(rename = "selfIp")]
    pub self_ip: String,
    #[serde(rename = "selfUserId")]
    pub self_user_id: String,
    #[serde(rename = "selfPeer")]
    pub self_peer: Option<Peer>,
    #[serde(rename = "fileSharing")]
    pub file_sharing: bool,
    pub peers: Vec<Peer>,
    #[serde(rename = "ownExitNodes")]
    pub own_exit_nodes: Vec<Peer>,
    pub networks: Vec<Network>,
    #[serde(rename = "selectingNetworkId")]
    pub selecting_network_id: String,
    #[serde(rename = "mullvadRegions")]
    pub mullvad_regions: Vec<Peer>,
    pub accounts: Vec<Account>,
    #[serde(rename = "selectedAccountId")]
    pub selected_account_id: String,
    #[serde(rename = "switchingAccountId")]
    pub switching_account_id: String,
    #[serde(rename = "renamingAccountId")]
    pub renaming_account_id: String,
    /// What the frontend says it can draw, from `--ui`.
    pub features: Vec<String>,
    #[serde(rename = "settingExitNodeId")]
    pub setting_exit_node_id: String,
    #[serde(rename = "accountsAccessDenied")]
    pub accounts_access_denied: bool,
    /// The provider's CLI refuses this user outright, so nothing it knows can
    /// be read until the user is let in.
    #[serde(rename = "accessDenied")]
    pub access_denied: bool,
    #[serde(rename = "actionStatus")]
    pub action_status: String,
    #[serde(rename = "lastError")]
    pub last_error: String,
    pub update: Option<UpdateInfo>,
    pub version: String,
    /// Read for a panel that is not on screen: the bar and the header only, so
    /// no machine, account or exit-node list was asked for.
    pub light: bool,
    /// The exit node the provider routes through, by the id its status names.
    #[serde(rename = "exitNodeId")]
    pub exit_node_id: String,
    /// The addresses that exit node answers on, by the same status.
    #[serde(rename = "exitNodeIps")]
    pub exit_node_ips: Vec<String>,
    /// What the last full panel called that exit node, for a light one that
    /// has no rows to read it from.
    #[serde(rename = "exitNodeLabel")]
    pub exit_node_label: String,
}

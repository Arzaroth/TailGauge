//! The parity rule, enforced rather than remembered.
//!
//! This crate decides what the panel contains; a frontend decides only how a
//! row looks. These tests fail when a layout decision leaks back into one
//! desktop, which is how the three would start to disagree.
//!
//! Ported from `test/parity.test.ts`, which went with the TypeScript model it
//! was guarding. The rules did not go with it: they are about the boundary
//! between this crate and the three frontends, and that boundary outlived the
//! model.

use std::path::PathBuf;

fn repo_file(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

const PLASMA: &[&str] = &[
    "plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml",
    "plasma/org.tailgauge.plasmoid/contents/ui/PanelRowView.qml",
    "plasma/org.tailgauge.plasmoid/contents/ui/CompactRep.qml",
    "plasma/org.tailgauge.plasmoid/contents/ui/main.qml",
    "plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml",
];
const GNOME: &[&str] = &[
    "gnome/tailgauge@arzaroth.github.io/extension.ts",
    "gnome/tailgauge@arzaroth.github.io/provider.ts",
];
const OMARCHY: &[&str] = &[
    "omarchy/arzaroth.tailgauge/Panel.qml",
    "omarchy/arzaroth.tailgauge/Service.qml",
];

fn source_of(files: &[&str]) -> String {
    files
        .iter()
        .map(|f| repo_file(f))
        .collect::<Vec<_>>()
        .join("\n")
}

fn frontends() -> Vec<(&'static str, String)> {
    vec![
        ("plasma", source_of(PLASMA)),
        ("gnome", source_of(GNOME)),
        ("omarchy", source_of(OMARCHY)),
    ]
}

/// Every string a frontend passes to its desktop's translator. Those are the
/// ones it wrote itself; everything else on screen arrived finished.
fn translated(source: &str, open: &str) -> Vec<String> {
    let quote = open.chars().last().expect("an opening delimiter");
    let mut out = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find(open) {
        rest = &rest[at + open.len()..];
        let Some(end) = rest.find(quote) else {
            break;
        };
        let text = &rest[..end];
        if text.chars().count() >= 4 && !text.contains('\n') {
            out.push(text.to_string());
        }
        rest = &rest[end..];
    }
    out.sort();
    out.dedup();
    out
}

fn plasma_strings() -> Vec<String> {
    translated(&source_of(PLASMA), "i18n(\"")
}

fn gnome_strings() -> Vec<String> {
    translated(&source_of(GNOME), "_('")
}

/// Rows GNOME shows that Plasma puts in the applet context menu instead, and
/// the words a settings dialog needs. Both are desktop conventions, not panel
/// content, so they are allowed to differ - and they are the only strings a
/// frontend may write at all.
const DESKTOP_ONLY: &[&str] = &["Refresh", "Settings"];

/// Strings a frontend still writes about work it is doing or a command that
/// failed. The panel has no vocabulary for these yet, so they are recorded
/// here rather than passing unnoticed: a rule with a list of exceptions is
/// still a rule, and an empty list is the goal.
const PROGRESS_STRINGS: &[&str] = &[
    // The moment before the first answer arrives, which the binary cannot
    // provide because it has not answered yet.
    "TailGauge",
    "Checking…",
    "Turning it on…",
    "Authorizing…",
    "Updating TailGauge…",
    "The command failed",
    "The update failed",
    "The panel could not be read",
    "Exit node: %1",
];

fn allowed(text: &str) -> bool {
    DESKTOP_ONLY.contains(&text) || PROGRESS_STRINGS.contains(&text)
}

#[test]
fn no_user_visible_string_is_written_in_both_frontends() {
    let gnome = gnome_strings();
    let shared: Vec<String> = plasma_strings()
        .into_iter()
        .filter(|s| gnome.contains(s) && !allowed(s))
        .collect();
    assert!(
        shared.is_empty(),
        "these belong in the panel, not in each frontend: {shared:?}"
    );
}

#[test]
fn frontend_local_strings_are_conventions_and_progress_only() {
    let stray: Vec<String> = plasma_strings()
        .into_iter()
        .chain(gnome_strings())
        .filter(|s| !allowed(s))
        .collect();
    assert!(
        stray.is_empty(),
        "the panel should be producing these: {stray:?}"
    );
}

/// Omarchy's shell has no translation layer, so its labels would be plain
/// strings rather than a call this can spot. The rule is checked from the
/// other end there: nothing user-visible is written in the file at all.
#[test]
fn the_omarchy_frontend_writes_no_user_visible_string() {
    let source = source_of(OMARCHY);
    let mut written = Vec::new();
    for property in [
        "text: ",
        "placeholderText: ",
        "tooltipText: ",
        "title: ",
        "label: ",
    ] {
        let mut rest = source.as_str();
        while let Some(at) = rest.find(property) {
            rest = &rest[at + property.len()..];
            let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                continue;
            };
            let Some(end) = rest[1..].find(quote) else {
                continue;
            };
            let text = &rest[1..1 + end];
            if text.chars().count() >= 4 && !allowed(text) {
                written.push(text.to_string());
            }
        }
    }
    assert!(
        written.is_empty(),
        "the panel should be producing these: {written:?}"
    );
}

#[test]
fn no_frontend_re_derives_which_sections_are_visible() {
    for (name, source) in frontends() {
        for marker in ["showConnections", "showExitNodes", "showPeers"] {
            assert!(
                !source.contains(marker),
                "{name} computes section visibility; the panel already did"
            );
        }
    }
}

#[test]
fn no_frontend_rebuilds_the_exit_node_or_copy_option_lists() {
    for (name, source) in frontends() {
        assert!(
            !source.contains("displayExitNodes"),
            "{name} assembles its own exit-node list"
        );
        assert!(
            !source.contains("peerCopyOptions"),
            "{name} assembles its own copy options"
        );
    }
}

#[test]
fn no_frontend_re_derives_the_status_precedence() {
    for (name, source) in frontends() {
        assert!(
            !source.contains("actionStatus !== \"\" ?")
                && !source.contains("actionStatus !== '' ?"),
            "{name} ranks actionStatus against lastError; the panel already did"
        );
    }
}

/// The panel writes the strings; a frontend that wraps one in its desktop's
/// translator is either translating something already finished, or writing one
/// of its own.
#[test]
fn no_frontend_hands_a_panel_string_to_a_translator() {
    for (name, source) in frontends() {
        assert!(
            !source.contains("Translate"),
            "{name} still passes a translator"
        );
    }
}

/// Every frontend draws what the binary sent and nothing it worked out itself.
/// The panel arrives; it is not derived.
#[test]
fn every_frontend_is_flipped_and_none_has_a_model_left_to_call() {
    let sets: [(&str, &[&str]); 3] = [("plasma", PLASMA), ("gnome", GNOME), ("omarchy", OMARCHY)];
    for (name, files) in sets {
        let source = source_of(files);
        assert!(
            !source.contains("model.js") && !source.contains("Model.js"),
            "{name} still imports a model"
        );
        for derived in [
            "resolvePanel",
            "parseStatus",
            "parseAccounts",
            "parseExitNodeList",
        ] {
            assert!(
                !source.contains(derived),
                "{name} still calls {derived} for itself"
            );
        }
        assert!(
            source.contains(r#"'tailgauge', 'panel', '--json'"#)
                || source.contains(r#""tailgauge", "panel", "--json""#),
            "{name} does not ask the binary for its panel"
        );
    }
}

/// `panel` is a new object whenever the binary answers. A QML Repeater handed
/// that array rebuilds every delegate it holds, which destroyed the field being
/// typed into. Counted models keep the delegates and re-read them by index.
#[test]
fn no_qml_frontend_rebuilds_its_rows_just_to_redraw_them() {
    for (name, file) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml",
        ),
        ("omarchy", "omarchy/arzaroth.tailgauge/Panel.qml"),
    ] {
        let source = repo_file(file);
        assert!(
            source.contains("model: full.panel.sections.length")
                || source.contains("model: root.panel.sections.length"),
            "{name} hands the sections array to a Repeater"
        );
        assert!(
            source.contains(".listStart : 0"),
            "{name} hands rows to a Repeater"
        );
        assert!(
            source.contains(".children.length : 0"),
            "{name} hands children to a Repeater"
        );
    }
}

/// Whatever a frontend does to redraw, the field someone is typing into has to
/// come out the other side.
#[test]
fn every_frontend_keeps_its_search_field_across_a_redraw() {
    for file in [
        "plasma/org.tailgauge.plasmoid/contents/ui/PanelRowView.qml",
        "omarchy/arzaroth.tailgauge/Panel.qml",
    ] {
        assert!(
            repo_file(file).contains("function syncRegistration()"),
            "{file} registers rows by component lifetime, which no longer tracks the row"
        );
    }
    // GNOME rebuilds its menu outright, so it hides the rows a query excludes
    // rather than rebuilding around the entry, and gates a rebuild on the
    // signature - which the query is not an input to.
    let gnome = repo_file("gnome/tailgauge@arzaroth.github.io/extension.ts");
    assert!(gnome.contains("this._applySearch()"));
    assert!(gnome.contains("signature !== this._signature"));
}

/// A connection is renamed through `ctl rename-account`, whose name follows
/// `--` so one starting with a dash is not read as a flag, and the editor
/// reads its text from a draft held above the row: a poll redraws the row,
/// and a draft held in it went with it.
#[test]
fn every_frontend_renames_a_connection_and_keeps_the_draft_across_a_redraw() {
    for (name, service, call) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml",
            r#""rename-account", [accountId, "--", nickname]"#,
        ),
        (
            "omarchy",
            "omarchy/arzaroth.tailgauge/Service.qml",
            r#""rename-account", [accountId, "--", nickname]"#,
        ),
        (
            "gnome",
            "gnome/tailgauge@arzaroth.github.io/provider.ts",
            "'rename-account', [accountId, '--', nickname]",
        ),
        (
            "tui",
            "crates/tailgauge/src/tui.rs",
            "crate::ctl::rename_account(provider, &id, &name)",
        ),
    ] {
        assert!(
            repo_file(service).contains(call),
            "{name} does not rename through ctl with the name after --"
        );
    }
    for (name, panel, action, draft) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml",
            r#"actionId === "rename""#,
            "text: rowGroup.isRenaming ? full.renameDraft",
        ),
        (
            "omarchy",
            "omarchy/arzaroth.tailgauge/Panel.qml",
            r#"actionId === "rename""#,
            "text: rowGroup.isRenaming ? root.renameDraft",
        ),
        (
            "gnome",
            "gnome/tailgauge@arzaroth.github.io/extension.ts",
            "action.id === 'rename'",
            "text: rename.draft",
        ),
    ] {
        let source = repo_file(panel);
        assert!(source.contains(action), "{name} offers no rename");
        assert!(
            source.contains(r#"=== "rename") return String(actions[i].value || "")"#)
                || source.contains("action.id === 'rename')?.value ?? ''"),
            "{name} decides for itself what counts as an unchanged name"
        );
        assert!(
            source.contains(draft),
            "{name} keeps the draft in the field, where a redraw loses it"
        );
    }
}

/// A frontend lists in `--ui` what it can draw, and is offered nothing else:
/// a desktop frontend updates apart from the binary, and one that does not
/// list a feature is drawn the panel it was written for.
#[test]
fn every_frontend_asks_for_every_feature_the_panel_offers() {
    for (name, service, quote) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml",
            '"',
        ),
        ("omarchy", "omarchy/arzaroth.tailgauge/Service.qml", '"'),
        (
            "gnome",
            "gnome/tailgauge@arzaroth.github.io/provider.ts",
            '\'',
        ),
    ] {
        let source = repo_file(service);
        let listed = source
            .split_once("features: [")
            .and_then(|(_, rest)| rest.split_once(']'))
            .map(|(list, _)| list)
            .unwrap_or_else(|| panic!("{name} sends no features"));
        for feature in tailgauge_core::panel::FEATURES {
            assert!(
                listed.contains(&format!("{quote}{feature}{quote}")),
                "{name} does not ask for {feature}"
            );
        }
    }
    assert!(
        repo_file("crates/tailgauge/src/tui.rs").contains("features: FEATURES"),
        "the TUI asks for what its own build offers"
    );
}

/// The panel says what a row is findable by and hands it over as `searchKey`.
/// A frontend that builds a haystack of its own is a fourth search behaviour.
#[test]
fn no_frontend_assembles_its_own_search_haystack() {
    // The file that draws the panel, rather than the one that runs commands: a
    // service legitimately reads a peer's name to copy it, but nothing that
    // decides which rows a query leaves behind may look past `searchKey`.
    for (name, file) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml",
        ),
        ("gnome", "gnome/tailgauge@arzaroth.github.io/extension.ts"),
        ("omarchy", "omarchy/arzaroth.tailgauge/Panel.qml"),
    ] {
        let source = repo_file(file);
        assert!(source.contains("searchKey"), "{name} never reads searchKey");
        for field in [
            "DisplayName",
            "HostName",
            "DNSName",
            "UserName",
            "City",
            "Country",
        ] {
            assert!(
                !source.contains(&format!(".{field}")),
                "{name} reads {field} where it filters; searchKey already carries it"
            );
        }
    }
}

#[test]
fn no_frontend_gates_a_control_on_background_work() {
    // One line at a time: `source` is every file of a frontend joined, so
    // asking whether it contains both spellings anywhere passes whenever one
    // of them is absent and fails on two unrelated lines.
    for (name, source) in frontends() {
        for (number, line) in source.lines().enumerate() {
            let gated = line.contains("enabled:") || line.contains("enabled =");
            assert!(
                !(gated && line.contains("busy")),
                "{name}:{} disables a control while busy; the panel decides that: {}",
                number + 1,
                line.trim()
            );
        }
    }
}

/// A closed panel is asked for the bar and the header only, which is what keeps
/// a tailnet of thousands cheap between opens. Absent `closed` is the whole
/// panel, so a frontend that forgets to send it is slow rather than broken:
/// nothing but this check would notice.
#[test]
fn every_frontend_asks_for_a_light_panel_while_it_is_closed() {
    for (name, file) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml",
        ),
        ("gnome", "gnome/tailgauge@arzaroth.github.io/provider.ts"),
        ("omarchy", "omarchy/arzaroth.tailgauge/Service.qml"),
    ] {
        let source = code_only(&repo_file(file));
        assert!(
            source
                .lines()
                .any(|l| l.contains("closed: !") && l.contains("attentive")),
            "{name} never tells the binary its panel is closed"
        );
        // A light answer has no machines: drawn on an open panel, it empties
        // the list the user opened it to read.
        assert!(
            source
                .lines()
                .any(|l| l.contains("next.light &&") && l.contains("attentive")),
            "{name} draws a light answer on an open panel"
        );
    }
    let plasma = code_only(&repo_file(
        "plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml",
    ));
    let omarchy = code_only(&repo_file("omarchy/arzaroth.tailgauge/Service.qml"));
    for (name, source) in [("plasma", plasma), ("omarchy", omarchy)] {
        assert!(
            source.contains("onAttentiveChanged: if (attentive) refresh()"),
            "{name} waits for the next tick to ask an opened panel for its machines"
        );
    }
}

/// A tailnet of thousands is thousands of rows; every surface builds the ones
/// in sight.
#[test]
fn no_frontend_builds_a_row_for_every_machine_up_front() {
    for (name, file) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml",
        ),
        ("omarchy", "omarchy/arzaroth.tailgauge/Panel.qml"),
    ] {
        let source = code_only(&repo_file(file));
        assert!(
            source.contains("ListView") && source.contains("listRows.length"),
            "{name} no longer draws the machines through a ListView"
        );
    }
    let gnome = code_only(&repo_file(
        "gnome/tailgauge@arzaroth.github.io/extension.ts",
    ));
    assert!(
        gnome.contains("MACHINE_BATCH") && gnome.contains("_fillMachinesNearEnd"),
        "GNOME builds every machine row at once"
    );
    assert!(
        gnome.contains("this._fillSubmenu(item, item._row ?? row)"),
        "GNOME fills every machine's submenu before it is opened"
    );
    let tui = repo_file("crates/tailgauge/src/tui/render.rs");
    assert!(
        tui.contains("visible_window("),
        "the TUI builds a line for every row on every frame"
    );
}

/// `tests/qml/plasma-view.qml` drives the Plasma popup; nothing can load the
/// Omarchy panel off its shell, so both are held to the same two shapes here.
/// A count as a list's model resets it to the top on every machine that comes
/// or goes, and a list asked to reveal only rows it never built leaves a
/// clipped row hidden.
#[test]
fn a_machines_list_keeps_its_place_and_shows_the_cursor() {
    for (name, file) in [
        (
            "plasma",
            "plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml",
        ),
        ("omarchy", "omarchy/arzaroth.tailgauge/Panel.qml"),
    ] {
        let source = code_only(&repo_file(file));
        assert!(
            source.contains("model: ListModel { id: rowSlots }")
                && !source.contains("model: sectionView.listRows.length"),
            "{name}'s machines list goes back to the top when a machine comes or goes"
        );
        let reveal = source
            .split("function scrollCursorIntoView(revealed)")
            .nth(1)
            .unwrap_or_else(|| panic!("{name} no longer scrolls the cursor into view"));
        let asked = reveal
            .find(".reveal(")
            .unwrap_or_else(|| panic!("{name} never asks its list"));
        let built = reveal
            .find("rowItems[")
            .unwrap_or_else(|| panic!("{name} never measures the row"));
        assert!(
            asked < built && !reveal[..asked].contains("!item"),
            "{name} asks its list to show the cursor's row only when it was never built"
        );
    }
}

/// The tooltip's exit node is read off the bar, which a light panel still
/// carries and the exit-node rows do not; the rows are only for a binary older
/// than the widget, which never sends a light panel or the bar's name.
#[test]
fn the_plasma_tooltip_names_the_exit_node_from_the_bar() {
    let main = repo_file("plasma/org.tailgauge.plasmoid/contents/ui/main.qml");
    assert!(
        main.contains("root.barState.exitNode !== undefined ? root.barState.exitNode :"),
        "the tooltip reads a section a closed panel does not fill"
    );
}

#[test]
fn every_frontend_tells_the_service_when_the_panel_is_on_screen() {
    for (name, source) in frontends() {
        assert!(
            source.contains("attentive"),
            "{name} never says whether it is on screen"
        );
    }
}

/// A provider binary named in a frontend is a command that will one day be
/// fired at the wrong daemon. The argv belongs to the registry, which is the
/// only place that knows which CLI is active.
#[test]
fn no_frontend_names_a_provider_binary_in_an_argv() {
    for (name, source) in frontends() {
        for provider in tailgauge_core::providers::PROVIDERS {
            // In argv position, which is what would reach a daemon. A provider
            // id compared against to pick an icon is this file's own business.
            for spelling in [
                format!("\"{}\",", provider.cli),
                format!("'{}',", provider.cli),
            ] {
                assert!(
                    !source.contains(&spelling),
                    "{name} names {} in an argv; the registry owns that",
                    provider.cli
                );
            }
        }
    }
}

/// A control the panel puts on the header has to appear on every desktop, or
/// the panels differ in what you can do rather than in how they look.
#[test]
fn every_frontend_draws_the_header_controls_it_is_handed() {
    for (name, source) in frontends() {
        assert!(
            source.contains("header.actions"),
            "{name} never reads the header's actions"
        );
    }
}

/// The GNOME extension builds one menu slot per section id and silently drops
/// a section it has no slot for. That is how provider switching and network
/// selection went missing there while their actions sat in the dispatch, so
/// the list it builds from is held against the sections the panel emits.
#[test]
fn the_gnome_extension_has_a_slot_for_every_section_the_panel_emits() {
    let source = repo_file("gnome/tailgauge@arzaroth.github.io/panel.ts");
    let declared = source
        .split_once("export const SECTION_IDS = [")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| {
            list.split(',')
                .map(|id| id.trim().trim_matches('\'').trim_matches('"').to_string())
                .filter(|id| !id.is_empty())
                .collect::<Vec<_>>()
        })
        .expect("panel.ts declares SECTION_IDS");

    let state = tailgauge_core::panel_state::PanelState {
        installed: true,
        running: true,
        helpers: true,
        active: true,
        active_provider_id: "tailscale".into(),
        ..Default::default()
    };
    let emitted: Vec<String> = tailgauge_core::panel::panel_spec(&state, &Default::default())
        .sections
        .iter()
        .map(|s| s.id.clone())
        .collect();

    assert_eq!(
        declared, emitted,
        "panel.ts must list every section the panel emits, in the order it emits them"
    );
}

fn between<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = source
        .split_once(start)
        .unwrap_or_else(|| panic!("no {start:?}"));
    rest.split_once(end).map_or(rest, |(body, _)| body)
}

/// The bar describes the machine, so a click on it that toggled a connection
/// would act on a provider the icon is not about.
#[test]
fn no_click_on_the_bar_icon_toggles_a_connection() {
    let handlers = [
        (
            "plasma",
            repo_file("plasma/org.tailgauge.plasmoid/contents/ui/CompactRep.qml"),
            "onClicked:",
            "\n    }",
        ),
        (
            "gnome",
            repo_file("gnome/tailgauge@arzaroth.github.io/extension.ts"),
            "'button-press-event'",
            "});",
        ),
        (
            "omarchy",
            repo_file("omarchy/arzaroth.tailgauge/Panel.qml"),
            "onPressed: function (buttonCode)",
            "\n    }",
        ),
    ];
    for (name, source, start, end) in &handlers {
        let handler = between(source, start, end);
        assert!(
            !handler.contains("toggleTailscale"),
            "{name}: a click on the bar icon toggles the connection"
        );
        assert!(
            handler.contains("cycleProvider"),
            "{name}: a click on the bar icon no longer cycles the provider"
        );
    }
}

/// The bar icon is drawn as the provider the core names, with the count it
/// hands over. A desktop that kept its one Tailscale mark would show a NetBird
/// connection under Tailscale's face, and one that learned NetBird's alone
/// would show ZeroTier's the same way.
#[test]
fn every_desktop_draws_the_bar_as_the_provider_the_core_names() {
    let desktops = [
        (
            "plasma",
            source_of(PLASMA),
            "barState.providerId",
            "barState.badge",
            repo_file("plasma/org.tailgauge.plasmoid/contents/ui/TailGaugeIcon.qml"),
            '"',
        ),
        (
            "gnome",
            source_of(GNOME),
            "bar.providerId",
            "bar.badge",
            repo_file("gnome/tailgauge@arzaroth.github.io/extension.ts"),
            '\'',
        ),
        (
            "omarchy",
            source_of(OMARCHY),
            "bar.providerId",
            "bar.badge",
            repo_file("omarchy/arzaroth.tailgauge/TailGaugeIcon.qml"),
            '"',
        ),
    ];
    for (name, source, provider, badge, icon, quote) in &desktops {
        assert!(
            source.contains(provider),
            "{name}: the bar icon ignores which provider it is"
        );
        assert!(
            source.contains(badge),
            "{name}: the bar icon does not count the connections"
        );
        // Tailscale's dots are what a provider without a mark of its own
        // falls back to, so every other provider is named.
        for p in tailgauge_core::providers::PROVIDERS
            .iter()
            .filter(|p| p.id != "tailscale")
        {
            assert!(
                icon.contains(&format!("{quote}{}{quote}", p.id)),
                "{name}: no {} mark to draw",
                p.label
            );
        }
    }
}

/// Since GNOME 47 the switch item emits `toggled` from `setToggleState` as
/// well as from a click, so mirroring the daemon onto the header switch toggled
/// the connection, and the next poll mirrored that back: an endless on/off loop.
#[test]
fn the_gnome_switch_mirrors_the_daemon_without_toggling_it() {
    let source = repo_file("gnome/tailgauge@arzaroth.github.io/extension.ts");
    let handler = between(&source, "this.", " = this._headerItem.connect('toggled'");
    let handler = handler.rsplit("this.").next().expect("a field");
    let block = format!(".block_signal_handler(this.{handler})");
    let unblock = format!(".unblock_signal_handler(this.{handler})");
    let mut calls = source.match_indices("setToggleState(").peekable();
    assert!(
        calls.peek().is_some(),
        "the header switch is no longer synced"
    );
    for (at, _) in calls {
        let (before, after) = source.split_at(at);
        let last = before.rfind("_signal_handler(").expect("a blocked handler");
        let next = after.find("_signal_handler(").expect("an unblock");
        assert_eq!(
            before.rfind(&block).map(|b| b + ".block".len()),
            Some(last),
            "setToggleState runs with its 'toggled' handler connected"
        );
        let unblock_at = after.find(&unblock).expect("an unblock");
        let finally_at = after[..unblock_at].rfind("} finally {");
        assert!(
            finally_at.is_some_and(|f| !after[f + "} finally {".len()..unblock_at].contains('}')),
            "the 'toggled' handler is not unblocked in a finally"
        );
        assert_eq!(
            unblock_at + ".unblock".len(),
            next,
            "the 'toggled' handler stays blocked after setToggleState"
        );
    }
}

/// QML with every comment and string literal blanked to spaces, the same
/// length, so a brace inside one cannot end a block early.
fn code_only(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                out.push(' ');
                for c in chars.by_ref() {
                    if c == '\n' {
                        out.push('\n');
                        break;
                    }
                    out.push(' ');
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                out.push(' ');
                let mut last = ' ';
                for c in chars.by_ref() {
                    out.push(if c == '\n' { '\n' } else { ' ' });
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            '"' | '\'' => {
                out.push(c);
                let mut escaped = false;
                for inner in chars.by_ref() {
                    if !escaped && inner == c {
                        out.push(c);
                        break;
                    }
                    escaped = !escaped && inner == '\\';
                    out.push(if inner == '\n' { '\n' } else { ' ' });
                }
            }
            _ => out.push(c),
        }
    }
    out
}

#[test]
fn a_brace_in_a_comment_or_string_does_not_end_a_qml_block() {
    let source = "Label {\n    // a } here\n    tip: \"}\"\n    text: x\n}";
    let code = code_only(source);
    assert_eq!(code.len(), source.len());
    assert_eq!(code.matches('}').count(), 1, "{code}");
    assert!(code.contains("text: x"));
}

/// Plasma's `Label` and `Heading` render rich text by default, and a row's
/// label can be whatever a network's owner named it: a ZeroTier controller can
/// put an `<img>` in a name, and Plasma fetched it. Omarchy's labels and
/// GNOME's `St.Label` are plain already.
#[test]
fn every_plasma_label_draws_panel_text_as_plain_text() {
    let mut files = PLASMA.to_vec();
    files.push("plasma/org.tailgauge.plasmoid/contents/ui/SectionHeader.qml");
    for file in files {
        let source = code_only(&repo_file(file));
        for (at, _) in source
            .match_indices("Label {")
            .chain(source.match_indices("Heading {"))
        {
            let body = &source[at..];
            let mut depth = 0usize;
            let end = body
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    c == '}' && depth == 0
                })
                .map(|(i, _)| i)
                .unwrap_or(body.len());
            let block = &body[..end];
            if block.contains("text:") {
                assert!(
                    block.contains("textFormat: Text.PlainText"),
                    "{file}: a label draws text as rich text:\n{block}"
                );
            }
        }
    }
}

/// GNOME rebuilds its menu only when the set of row ids changes, and joining
/// or leaving a network keeps its id. A click bound to the row the item was
/// built from left a network it had already left, instead of joining it back.
#[test]
fn a_gnome_click_acts_on_the_row_as_it_is_now() {
    let source = repo_file("gnome/tailgauge@arzaroth.github.io/extension.ts");
    let apply = between(&source, "_applyRow(item: RowItem", "\n    }\n");
    assert!(
        apply.contains("item._row = row;"),
        "a redraw leaves the item holding the row it was built from"
    );
    for stale in [
        "() => this._dispatch(row)",
        "this._copyOption(row, option.kind)",
        "() => this._sendFile(row)",
    ] {
        assert!(
            !source.contains(stale),
            "a click acts on the row the item was built from: {stale}"
        );
    }
}

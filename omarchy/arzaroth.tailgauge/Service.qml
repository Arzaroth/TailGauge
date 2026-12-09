import QtQuick
import Quickshell
import Quickshell.Io

// Everything this widget knows, read by one call to the tailgauge binary.
//
// There is no model here and no parsing: `tailgauge panel --json` probes for
// the CLIs, polls every installed provider at once, and returns the whole
// resolved panel - the bar, the header, every section, and the cursor's
// traversal order. This file spawns it, pushes the answer into `panel`, and
// turns a row's action back into a command.
Item {
  id: root

  property var settings: ({})
  signal providerChanged(string id)

  // ---- what the binary answered ---------------------------------------------

  // Push-assigned when a snapshot lands, rather than computed: the panel is on
  // the far side of a process boundary now, so it arrives rather than being
  // derived. Everything bound downstream of it is unchanged.
  property var panel: _empty
  readonly property var _empty: ({
    light: false,
    bar: { connected: false, warning: false, crossed: true, providerId: "", badge: "", tooltip: [], exitNode: "" },
    header: { id: "header", title: "TailGauge", providerId: "", icon: "", glyph: "",
              meta: "", action: "toggle", toggleVisible: false, toggleEnabled: false,
              toggleChecked: false, busy: false, toggleHint: "", crossed: true,
              warning: false, dimmed: true, actions: [] },
    status: { text: "Checking…", tone: "dim" },
    sections: [],
    footer: "",
    navigation: []
  })

  readonly property bool installed: panel.header.toggleVisible
  readonly property bool active: panel.header.toggleChecked
  readonly property string statusText: panel.status.text

  // ---- what only this side knows --------------------------------------------

  property var ui: ({})
  property string activeProviderId: ""
  property string actionStatus: ""
  property string lastError: ""
  property bool updating: false

  // This widget's own version, read from the manifest sitting next to it: the
  // binary reports its own, and the footer says so when the two disagree.
  property string version: ""
  property string switchingAccountId: ""
  property string renamingAccountId: ""
  property string settingExitNodeId: ""
  property string selectingNetworkId: ""

  // The optimistic toggle: -1 is "whatever the daemon says", 0 and 1 are a
  // click that has not been reconciled yet. Only the layer it lives in moved.
  property int _desired: -1

  readonly property bool busy: actionProc.running || switchProc.running || exitNodeProc.running
    || selectNetworkProc.running || operatorProc.running || _renameProc !== null

  // An open panel is worth polling for; a closed one rides the watcher, and is
  // asked only for what the bar draws.
  property bool attentive: false
  onAttentiveChanged: if (attentive) refresh()

  readonly property int refreshIntervalSec: intSetting("refreshIntervalSec", 30, 5, 3600)

  function setting(name, fallback) {
    var value = settings ? settings[name] : undefined
    return value === undefined || value === null ? fallback : value
  }

  function intSetting(name, fallback, min, max) {
    var value = parseInt(setting(name, fallback), 10)
    if (isNaN(value)) return fallback
    return Math.max(min, Math.min(max, value))
  }

  // ---- asking ---------------------------------------------------------------

  // What the binary cannot read off the machine: which provider is being shown,
  // what this side is optimistically showing, and what it has in flight.
  function _ui() {
    var out = {
      activeProviderId: root.activeProviderId,
      busy: root.busy,
      updating: root.updating,
      version: root.version,
      actionStatus: root.actionStatus,
      lastError: root.lastError,
      switchingAccountId: root.switchingAccountId,
      renamingAccountId: root.renamingAccountId,
      features: ["rename"],
      settingExitNodeId: root.settingExitNodeId,
      selectingNetworkId: root.selectingNetworkId,
      closed: !root.attentive
    }
    if (root._desired !== -1) out.active = root._desired === 1
    for (var key in root.ui) out[key] = root.ui[key]
    return out
  }

  // A poll is nearly always in flight, so a refresh asked during one waits for
  // it rather than being dropped: a provider switch went unanswered until the
  // next tick.
  property bool _refreshAgain: false
  property string _drawn: ""
  property string _askedProviderId: ""

  function refresh() {
    if (panelProc.running) {
      _refreshAgain = true
      return
    }
    _askedProviderId = activeProviderId
    panelProc.command = ["tailgauge", "panel", "--json", "--ui", JSON.stringify(_ui())]
    panelProc.running = true
  }

  // A click that changes what the panel shows - opening the picker, expanding a
  // machine - has to redraw now rather than on the next tick.
  onUiChanged: refresh()

  Process {
    id: panelProc
    onRunningChanged: {
      if (running || !root._refreshAgain) return
      root._refreshAgain = false
      root.refresh()
    }
    stdout: StdioCollector {
      onStreamFinished: {
        // Asked for the provider the user has since switched away from.
        if (root._askedProviderId !== root.activeProviderId) return
        // The same answer draws the same panel, and a tailnet of thousands is
        // megabytes to parse for nothing.
        var next = root.panel
        if (text !== root._drawn) {
          try {
            next = JSON.parse(text)
          } catch (e) {
            root.lastError = "The panel could not be read: " + e
            return
          }
          if (!next || !next.header) return
          // Asked while the panel was closed, so it lists nothing; the open
          // panel's own ask is queued behind it.
          if (next.light && root.attentive) return
          root.panel = next
          root._drawn = text
        }
        // The daemon caught up with the click, so stop overriding it.
        if (root._desired !== -1 && next.header.toggleChecked === (root._desired === 1))
          root._desired = -1
      }
    }
    stderr: StdioCollector {
      onStreamFinished: if (text.trim() !== "") root.lastError = text.trim()
    }
  }

  // ---- acting ---------------------------------------------------------------

  // Every command is the binary's. Nothing here names a provider's CLI, so one
  // provider's argv can never be fired at another's daemon.
  function _ctl(proc, action, extra) {
    if (proc.running) return false
    proc.command = _ctlArgv(action, extra)
    proc.running = true
    return true
  }

  function _ctlArgv(action, extra) {
    var argv = ["tailgauge", "ctl"]
    if (root.activeProviderId !== "") argv = argv.concat(["--provider", root.activeProviderId])
    argv.push(action)
    if (extra !== undefined) argv = argv.concat(extra)
    return argv
  }

  // Not one shared Process: assigning `command` to a Process that is already
  // running and setting `running` again starts nothing, so a copy that lands
  // while a send is in flight is dropped without a word.
  function _detach(argv) {
    Quickshell.execDetached(argv)
  }

  // The click shows on the frame it was clicked rather than a round trip
  // later: the local copy of the panel is patched, and the next answer
  // replaces it wholesale. Only the header moves - the bar icon describes the
  // machine's connections, which a click on one provider has not changed yet.
  function _showOptimistically(on) {
    if (!panel || !panel.header) return
    var header = {}
    for (var key in panel.header) header[key] = panel.header[key]
    header.toggleChecked = on
    header.dimmed = !on
    header.crossed = !on && !header.warning
    var next = {}
    // Shallow: `sections` stays the same array, so the counted repeaters keep
    // the delegates they hold rather than rebuilding every row.
    for (var field in panel) next[field] = panel[field]
    next.header = header
    panel = next
    _drawn = ""
  }

  function toggleTailscale() {
    if (!installed) return
    if (active) down()
    else loginOrUp()
  }

  function down() {
    // No progress status here: the greyed icon and hero line already convey the
    // optimistic off, so only a failure is worth a message.
    _desired = 0
    _showOptimistically(false)
    refresh()
    _ctl(actionProc, "down")
  }

  // The binary scrapes the login URL off the daemon's own output and opens it,
  // so the state machine that used to live here - waiting on the stream,
  // guarding against opening twice, timing the wait out - is gone with it.
  function loginOrUp() {
    if (!installed) return
    _desired = 1
    _showOptimistically(true)
    refresh()
    if (_ctl(actionProc, "up")) actionStatus = "Turning it on…"
  }

  function switchAccount(id) {
    var accountId = String(id || "")
    if (!installed || accountId === "") return
    if (_ctl(switchProc, "switch-account", [accountId])) switchingAccountId = accountId
  }

  function renameAccount(id, name) {
    var accountId = String(id || "")
    var nickname = String(name || "").trim()
    if (!installed || accountId === "" || nickname === "") return
    _renames = _renames.concat([{ id: accountId, argv: _ctlArgv("rename-account", [accountId, "--", nickname]) }])
    _nextRename()
  }

  // A rename asked while another runs waits its turn rather than being
  // dropped, each in a Process of its own: one cannot be started again from
  // the handler of its own exit.
  property var _renames: []
  property var _renameProc: null

  function _nextRename() {
    if (_renameProc !== null || _renames.length === 0) return
    var next = _renames[0]
    _renames = _renames.slice(1)
    renamingAccountId = next.id
    _renameProc = renameAction.createObject(root)
    _renameProc.command = next.argv
    _renameProc.running = true
  }

  function _renameFailedToStart() {
    renamingAccountId = ""
    actionStatus = ""
    lastError = "Could not run tailgauge to rename the connection"
    _renameEnded()
  }

  function _renameEnded() {
    var ended = _renameProc
    _renameProc = null
    if (ended) ended.destroy()
    _nextRename()
  }

  // The row's payload goes back as it came: which address a peer is reached at
  // is the model's rule, and a Mullvad node is set by address where a tailnet
  // one is set by name.
  function setExitNode(peer) {
    if (!installed || !peer) return
    if (_ctl(exitNodeProc, "exit-node", ["--peer", JSON.stringify(peer)]))
      settingExitNodeId = String(peer.id || "")
  }

  function selectNetwork(network) {
    if (!installed || !network) return
    var id = String(network.id || "")
    if (id === "") return
    var argv = [id]
    if (network.selected === true) argv.push("--leave")
    if (_ctl(selectNetworkProc, "select-network", argv)) selectingNetworkId = id
  }

  function authorizeOperator() {
    if (!installed) return
    if (_ctl(operatorProc, "authorize")) actionStatus = "Authorizing…"
  }

  function switchProvider(provider) {
    if (!provider) return
    var id = String(provider.id || "")
    if (id === "" || id === activeProviderId) return
    activeProviderId = id
    // The panel belongs to the old provider until the next answer arrives.
    panel = _empty
    _drawn = ""
    providerChanged(id)
    refresh()
  }

  function openUrl(url) {
    var target = String(url || "")
    if (target !== "") _detach(["xdg-open", target])
  }

  function copyToClipboard(value) {
    var text = String(value || "")
    if (text !== "") _detach(["tailgauge", "copy", text])
  }

  function copyPeerName(peer) { if (peer) copyToClipboard(peer.DisplayName || peer.HostName) }
  function copyPeerDnsName(peer) { if (peer) copyToClipboard(peer.DNSName) }
  function copyPeerIp(peer) {
    if (peer && peer.IPv4 && peer.IPv4.length > 0) copyToClipboard(peer.IPv4[0])
  }

  function sendFile(peer) {
    if (peer) _detach(["tailgauge", "send", "--peer", JSON.stringify(peer)])
  }

  function checkUpdate(force) {
    if (updateProc.running) return
    var argv = ["tailgauge", "--check-update"]
    if (force === true) argv.push("--force")
    updateProc.command = argv
    updateProc.running = true
  }

  function applyUpdate() {
    if (updating) return
    updating = true
    actionStatus = "Updating TailGauge…"
    refresh()
    applyUpdateProc.running = true
  }

  // ---- the processes --------------------------------------------------------

  // One shape for every command: it either worked, or it said why. A failure
  // that names nothing still clears the progress line, or the panel reports
  // something in flight that finished minutes ago.
  component Action: Process {
    property string clears: ""
    stdout: StdioCollector {}
    stderr: StdioCollector { id: errors }
    onExited: function (exitCode) {
      if (clears === "account") root.switchingAccountId = ""
      else if (clears === "rename") root.renamingAccountId = ""
      else if (clears === "exitNode") root.settingExitNodeId = ""
      else if (clears === "network") root.selectingNetworkId = ""
      root.actionStatus = ""
      root.lastError = exitCode === 0 ? "" : (errors.text.trim() || "The command failed")
      delayedRefresh.restart()
      if (clears === "rename") root._renameEnded()
    }
  }

  Action { id: actionProc }
  Action { id: switchProc; clears: "account" }
  // Quickshell reports a command that failed to start by `running` alone,
  // never `started` nor `exited`, and the queue waits on an exit.
  Component {
    id: renameAction
    Action {
      id: rename
      clears: "rename"
      property bool began: false
      onStarted: began = true
      onRunningChanged: if (!running && !began && root._renameProc === rename) root._renameFailedToStart()
    }
  }
  Action { id: exitNodeProc; clears: "exitNode" }
  Action { id: selectNetworkProc; clears: "network" }
  Action { id: operatorProc }


  FileView {
    path: Qt.resolvedUrl("manifest.json").toString().replace(/^file:\/\//, "")
    watchChanges: false
    printErrors: false
    onLoaded: {
      try {
        root.version = String((JSON.parse(text()) || {}).version || "")
      } catch (e) {
        root.version = ""
      }
      root.refresh()
    }
    onLoadFailed: root.version = ""
  }

  Process {
    id: updateProc
    stdout: StdioCollector { onStreamFinished: root.refresh() }
  }

  Process {
    id: applyUpdateProc
    command: ["tailgauge", "--update"]
    stdout: StdioCollector {}
    stderr: StdioCollector { id: updateErrors }
    onExited: function (exitCode) {
      root.updating = false
      root.actionStatus = ""
      if (exitCode !== 0) root.lastError = updateErrors.text.trim() || "The update failed"
      root.checkUpdate(true)
    }
  }

  // The watcher carries the news: it blocks until the daemon reports a change,
  // so a change made anywhere shows up at once rather than on the next tick.
  Process {
    id: watchProc
    command: ["tailgauge", "watch", "300"]
    onExited: function (exitCode) {
      if (exitCode === 0) root.refresh()
      // 0 is a change and 2 is an expired wait; anything else is a broken
      // watcher, so back off rather than spin.
      rearmWatch.interval = (exitCode === 0 || exitCode === 2) ? 250 : 30000
      rearmWatch.restart()
    }
  }

  Timer {
    id: rearmWatch
    interval: 250
    onTriggered: if (!watchProc.running) watchProc.running = true
  }

  // The floor under the watcher, and the only thing running when there is no
  // watcher to be had.
  Timer {
    interval: (root.attentive ? 3 : Math.max(5, root.refreshIntervalSec)) * 1000
    repeat: true
    running: true
    triggeredOnStart: true
    onTriggered: root.refresh()
  }

  // A command changes what the daemon will say next, so ask again once it has
  // had a moment to settle rather than racing it.
  Timer {
    id: delayedRefresh
    interval: 600
    onTriggered: root.refresh()
  }

  // The check is cached for six hours in the binary, so this mostly reads a
  // file; the interval is about how stale the banner may be, not rate limits.
  Timer {
    interval: 6 * 3600 * 1000
    repeat: true
    running: true
    triggeredOnStart: true
    onTriggered: root.checkUpdate()
  }

  Component.onCompleted: {
    activeProviderId = String(setting("activeProvider", ""))
    watchProc.running = true
  }
}

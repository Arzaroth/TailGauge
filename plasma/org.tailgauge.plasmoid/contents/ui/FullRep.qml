import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.plasma.plasmoid
import org.kde.plasma.components as PlasmaComponents3
import org.kde.plasma.extras as PlasmaExtras
import org.kde.kirigami as Kirigami

Item {
    id: full

    readonly property var service: root.tailscale

    Layout.minimumWidth: Kirigami.Units.gridUnit * 20
    Layout.minimumHeight: Kirigami.Units.gridUnit * 18
    Layout.preferredWidth: Kirigami.Units.gridUnit * 24
    Layout.preferredHeight: Kirigami.Units.gridUnit * 30

    property bool cursorActive: false
    property int cursorIndex: 0
    property bool mullvadPickerOpen: false
    property string mullvadQuery: ""
    property string machineQuery: ""
    property string expandedPeerId: ""
    property int phraseIndex: 0
    // The row being renamed, and what has been typed so far: kept here rather
    // than in the field, so a redraw that hands the field another delegate
    // cannot take the draft with it.
    property string renamingRowId: ""
    property string renamingAccountId: ""
    property string renameDraft: ""
    property string renameOriginal: ""
    property bool renameFresh: false

    // Everything the panel shows is decided by the binary: which sections
    // exist, their order, their rows, every label, and the cursor's traversal
    // order. This file only decides what a row looks like, and does the
    // substring test the search fields need - which is the one thing that
    // cannot wait on a process.
    readonly property var panel: service.panel

    // What only this side decides. Assigning it makes the service re-ask, so a
    // click that changes what the panel shows redraws rather than waiting.
    Binding {
        target: service
        property: "ui"
        value: ({
            recentRegions: root.recentMullvadRegions,
            mullvadPickerOpen: full.mullvadPickerOpen,
            expandedPeerId: full.expandedPeerId,
            phraseIndex: full.phraseIndex
        })
    }

    readonly property color dimColor: Qt.darker(Kirigami.Theme.textColor, 1.55)

    // ---- search -------------------------------------------------------------
    // The model decides what a row is findable by and hands it over as a
    // pre-lowercased key; the only thing left here is the substring test.

    readonly property bool machinesMatched: scopeMatched("machines")
    readonly property bool mullvadMatched: scopeMatched("mullvad")

    function searchQuery(scope) {
        if (scope === "machines") return machineQuery.trim().toLowerCase()
        if (scope === "mullvad") return mullvadQuery.trim().toLowerCase()
        return ""
    }

    // Rows and navigation entries carry the same two fields, so both sides of
    // the panel stay filtered by one predicate rather than by two that drift.
    function searchMatches(item) {
        if (!item || item.searchScope === "") return true
        var query = searchQuery(item.searchScope)
        return query === "" || item.searchKey.indexOf(query) !== -1
    }

    function scopeMatched(scope) {
        if (searchQuery(scope) === "") return true
        var nav = panel.navigation
        for (var i = 0; i < nav.length; i++)
            if (nav[i].searchScope === scope && searchMatches(nav[i])) return true
        return false
    }

    function rowVisible(row) {
        if (!row || row.searchScope === "") return true
        if (row.searchKey !== "") return searchMatches(row)
        return !(row.searchScope === "machines" ? machinesMatched : mullvadMatched)
    }

    // ---- cursor -------------------------------------------------------------

    function moveCursor(delta) {
        cursorActive = true
        var nav = panel.navigation
        if (nav.length === 0) return
        var step = delta < 0 ? -1 : 1
        var index = cursorIndex
        for (var moves = Math.abs(delta); moves > 0; moves--) {
            var next = index + step
            while (next >= 0 && next < nav.length && !searchMatches(nav[next])) next += step
            if (next < 0 || next >= nav.length) break
            index = next
        }
        cursorIndex = index
        scrollCursorIntoView()
    }

    // A query that filters the selected row out from under the cursor has to
    // leave it somewhere it can still be seen.
    onMachineQueryChanged: keepCursorVisible()
    onMullvadQueryChanged: keepCursorVisible()

    // A search field is the binary's decision, so a query left behind when one
    // goes would filter a list with nothing on screen to clear it.
    function _drawn(rowId) {
        for (var s = 0; s < panel.sections.length; s++) {
            var rows = panel.sections[s].rows
            for (var r = 0; r < rows.length; r++) {
                if (rows[r].id === rowId) return true
                for (var c = 0; c < rows[r].children.length; c++)
                    if (rows[r].children[c].id === rowId) return true
            }
        }
        return false
    }

    function dropOrphanedQueries() {
        if (!_drawn("machines:search")) machineQuery = ""
        if (!_drawn("mullvad:add")) mullvadQuery = ""
    }

    function keepCursorVisible() {
        var nav = panel.navigation
        if (cursorIndex < 0 || cursorIndex >= nav.length || searchMatches(nav[cursorIndex])) return
        for (var down = cursorIndex + 1; down < nav.length; down++)
            if (searchMatches(nav[down])) { cursorIndex = down; return }
        for (var up = cursorIndex - 1; up >= 0; up--)
            if (searchMatches(nav[up])) { cursorIndex = up; return }
        cursorIndex = 0
    }

    function cursorRowId() {
        if (cursorIndex < 0 || cursorIndex >= panel.navigation.length) return ""
        return panel.navigation[cursorIndex].rowId
    }

    function selectedRow() {
        if (cursorIndex <= 0 || cursorIndex >= panel.navigation.length) return null
        var entry = panel.navigation[cursorIndex]
        for (var s = 0; s < panel.sections.length; s++) {
            var section = panel.sections[s]
            if (section.id !== entry.sectionId) continue
            for (var r = 0; r < section.rows.length; r++) {
                if (section.rows[r].id === entry.rowId) return section.rows[r]
                var children = section.rows[r].children
                for (var c = 0; c < children.length; c++)
                    if (children[c].id === entry.rowId) return children[c]
            }
        }
        return null
    }

    // The pair that names a region is already in the id the binary minted for
    // it, so this reads that rather than rebuilding it from the peer's fields.
    function mullvadRegionKey(node) {
        var id = String((node && node.id) || "")
        var prefix = "mullvad-region:"
        return id.indexOf(prefix) === 0 ? id.slice(prefix.length) : ""
    }

    function rowHasAction(row, actionId) {
        var actions = (row && row.actions) || []
        for (var i = 0; i < actions.length; i++)
            if (actions[i].id === actionId) return true
        return false
    }

    function navIndexOf(id) {
        for (var i = 0; i < panel.navigation.length; i++)
            if (panel.navigation[i].rowId === id) return i
        return 0
    }

    // The cursor follows the row's identity, not its slot: a machine that drops
    // off the tailnet between polls would otherwise slide a different one under
    // whatever was selected.
    property string _pinnedRowId: ""
    onCursorIndexChanged: _pinnedRowId = cursorRowId()
    onPanelChanged: {
        dropOrphanedQueries()
        if (renamingRowId !== "" && !_drawn(renamingRowId)) cancelRename()
        if (_pinnedRowId === "") return
        var next = navIndexOf(_pinnedRowId)
        if (next !== cursorIndex) cursorIndex = next
    }

    function activateCursor() {
        if (cursorIndex === 0) {
            service.toggleTailscale()
            return
        }
        dispatch(selectedRow())
    }

    // The one place a resolved row turns back into a service call.
    function dispatch(row) {
        if (!row) return
        switch (row.action) {
        case "toggle":
            service.toggleTailscale()
            break
        case "authorize":
            service.authorizeOperator()
            break
        case "switchAccount":
            service.switchAccount(row.payload.id)
            break
        case "setExitNode":
            if (row.payload.Mullvad === true)
                root.persistRecentMullvad(mullvadRegionKey(row.payload))
            service.setExitNode(row.payload)
            mullvadPickerOpen = false
            break
        case "switchProvider":
            service.switchProvider(row.payload)
            break
        case "selectNetwork":
            service.selectNetwork(row.payload)
            break
        case "togglePicker":
            mullvadPickerOpen = !mullvadPickerOpen
            break
        case "copy":
            openCopyMenuFor(row.id)
            break
        case "update":
            service.applyUpdate()
            break
        case "openUrl":
            service.openUrl(row.payload ? row.payload.url : "")
            break
        }
    }

    function copyOption(row, kind) {
        if (!row) return
        if (kind === "name") service.copyPeerName(row.payload)
        else if (kind === "dns") service.copyPeerDnsName(row.payload)
        else if (kind === "ip") service.copyPeerIp(row.payload)
        else {
            for (var i = 0; i < row.copyOptions.length; i++)
                if (row.copyOptions[i].kind === kind) service.copyToClipboard(row.copyOptions[i].label)
        }
    }

    function sendPeerFile(row) {
        if (!row || !row.payload) return
        // The file chooser takes over from here, so get the popup out of the way.
        service.sendFile(row.payload)
        root.expanded = false
    }

    function headerAction(actionId) {
        if (actionId === "refresh") service.refresh(true)
    }

    function rowAction(row, actionId) {
        if (actionId === "send") sendPeerFile(row)
        else if (actionId === "detail") toggleDetail(row)
        else if (actionId === "rename") beginRename(row)
        else openCopyMenuFor(row.id)
    }

    function renameValueOf(row) {
        var actions = (row && row.actions) || []
        for (var i = 0; i < actions.length; i++)
            if (actions[i].id === "rename") return String(actions[i].value || "")
        return ""
    }

    function beginRename(row) {
        if (!row || !row.payload) return
        renameOriginal = renameValueOf(row)
        renameDraft = String(row.label || "")
        renamingAccountId = String(row.payload.id || "")
        renameFresh = true
        renamingRowId = String(row.id)
    }

    function finishRename() {
        var name = renameDraft.trim()
        if (name !== "" && name !== renameOriginal) service.renameAccount(renamingAccountId, name)
        cancelRename()
    }

    function cancelRename() {
        renamingRowId = ""
        renamingAccountId = ""
        renameDraft = ""
        renameOriginal = ""
        renameFresh = false
        full.forceActiveFocus()
    }

    function toggleDetail(row) {
        if (!row || !row.payload) return
        var id = String(row.payload.id || "")
        full.expandedPeerId = full.expandedPeerId === id ? "" : id
    }

    // ---- row registry -------------------------------------------------------
    // Rows live inside nested Repeaters, so they register themselves here for
    // the two things reached by id rather than by binding: scrolling the cursor
    // into view, and opening a machine's copy menu from the keyboard.

    property var rowItems: ({})

    // `claim` false releases. Delegates are reused by index, so a row can
    // already have been claimed by another delegate before the one that used to
    // hold it gets round to letting go - releasing by id alone would take the
    // newer entry with it, and the copy menu it points at would stop opening.
    function registerRow(id, item, claim) {
        var items = rowItems
        if (claim) items[id] = item
        else if (items[id] === item) delete items[id]
        else return
        rowItems = items
    }

    // The views that build only the rows on screen, each asked to bring the
    // cursor's row into its own view before the panel scrolls to it.
    property var rowLists: []

    function registerList(view, claim) {
        var lists = rowLists.filter(function (other) { return other !== view })
        if (claim) lists.push(view)
        rowLists = lists
    }

    function listStart(section) {
        if (!section) return 0
        var rows = section.rows
        for (var i = 0; i < rows.length; i++)
            if (rows[i].searchScope === "machines" && rows[i].searchKey !== "") return i
        return rows.length
    }

    function listRows(section, start) {
        var out = []
        if (!section) return out
        for (var i = start; i < section.rows.length; i++)
            if (searchMatches(section.rows[i])) out.push(i)
        return out
    }

    function openCopyMenuFor(id) {
        var item = rowItems[id]
        if (item && item.openCopyMenu) item.openCopyMenu()
    }

    function focusRow(id) {
        cursorActive = true
        cursorIndex = navIndexOf(id)
    }

    function scrollCursorIntoView(revealed) {
        if (!revealed) {
            for (var l = 0; l < rowLists.length; l++) {
                if (!rowLists[l].reveal(cursorRowId())) continue
                Qt.callLater(function () { full.scrollCursorIntoView(true) })
                return
            }
        }
        var item = rowItems[cursorRowId()]
        if (!item) return
        Qt.callLater(function () {
            var flick = scroll.contentItem
            if (!flick || !item) return
            var margin = Kirigami.Units.gridUnit
            var point = item.mapToItem(flick.contentItem, 0, 0)
            var top = point.y
            var bottom = top + item.height
            var maxY = Math.max(0, flick.contentHeight - flick.height)
            if (top < flick.contentY + margin) flick.contentY = Math.max(0, top - margin)
            else if (bottom > flick.contentY + flick.height - margin)
                flick.contentY = Math.min(maxY, bottom + margin - flick.height)
        })
    }

    // ---- keyboard -----------------------------------------------------------

    focus: true
    Keys.onPressed: (event) => {
        switch (event.key) {
        case Qt.Key_Down:
        case Qt.Key_J:
            if (!full.cursorActive) full.cursorActive = true
            else full.moveCursor(1)
            event.accepted = true
            return
        case Qt.Key_Up:
        case Qt.Key_K:
            if (!full.cursorActive) full.cursorActive = true
            else full.moveCursor(-1)
            event.accepted = true
            return
        case Qt.Key_Return:
        case Qt.Key_Enter:
        case Qt.Key_Space:
            if (full.cursorActive) full.activateCursor()
            else full.cursorActive = true
            event.accepted = true
            return
        case Qt.Key_Escape:
            if (full.mullvadPickerOpen) full.mullvadPickerOpen = false
            else root.expanded = false
            event.accepted = true
            return
        case Qt.Key_T:
            full.service.toggleTailscale()
            event.accepted = true
            return
        case Qt.Key_R:
            full.service.refresh(true)
            event.accepted = true
            return
        case Qt.Key_E:
            var renamed = full.selectedRow()
            if (!renamed || !rowHasAction(renamed, "rename")) return
            full.beginRename(renamed)
            event.accepted = true
            return
        case Qt.Key_C:
        case Qt.Key_N:
        case Qt.Key_D:
        case Qt.Key_S:
            var row = full.selectedRow()
            if (!row) return
            if (event.key === Qt.Key_S) {
                if (!rowHasAction(row, "send")) return
                full.sendPeerFile(row)
            } else {
                if (row.copyOptions.length === 0) return
                if (event.key === Qt.Key_C) full.copyOption(row, "ip")
                else if (event.key === Qt.Key_N) full.copyOption(row, "name")
                else full.copyOption(row, "dns")
            }
            event.accepted = true
            return
        }
    }

    onVisibleChanged: {
        if (!visible) return
        cursorActive = false
        cursorIndex = 0
        _pinnedRowId = ""
        mullvadPickerOpen = false
        mullvadQuery = ""
        machineQuery = ""
        renamingRowId = ""
        renameDraft = ""
        if (scroll.contentItem) scroll.contentItem.contentY = 0
        service.refresh()
        Qt.callLater(() => full.forceActiveFocus())
    }

    Timer {
        interval: 2800
        running: full.visible && full.panel.header.toggleChecked
        repeat: true
        onTriggered: full.phraseIndex = full.phraseIndex + 1
    }

    // ---- rows ---------------------------------------------------------------

    // One resolved row and, when it is expanded, its children. Everything it
    // shows comes off `modelData`; this component only picks the widgets.
    component RowGroup: ColumnLayout {
        id: rowGroup
        property var modelData: null

        readonly property bool isPicker: !!modelData && modelData.kind === "mullvadPicker"
        readonly property bool isEmpty: !!modelData && modelData.kind === "empty"
        readonly property bool isSearch: !!modelData && modelData.kind === "machineSearch"
        readonly property bool isRenaming: !!modelData && full.renamingRowId !== ""
            && String(modelData.id) === full.renamingRowId

        // The row a query excludes goes with its wrapper,
        // or the list keeps the gap where it stood.
        visible: full.rowVisible(rowGroup.modelData)
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        PlasmaComponents3.Label {
            visible: rowGroup.isEmpty
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            textFormat: Text.PlainText
            text: rowGroup.modelData ? rowGroup.modelData.label : ""
            color: full.dimColor
            font: Kirigami.Theme.smallFont
        }

        PlasmaComponents3.TextField {
            visible: rowGroup.isSearch
            Layout.fillWidth: true
            placeholderText: rowGroup.isSearch ? rowGroup.modelData.searchPlaceholder : ""
            text: full.machineQuery
            onTextChanged: full.machineQuery = text
            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Escape) {
                    if (text !== "") text = ""
                    else full.forceActiveFocus()
                    event.accepted = true
                } else if (event.key === Qt.Key_Down || event.key === Qt.Key_Up) {
                    full.moveCursor(event.key === Qt.Key_Down ? 1 : -1)
                    event.accepted = true
                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                    full.activateCursor()
                    event.accepted = true
                }
            }
        }

        PlasmaComponents3.TextField {
            id: renameField
            visible: rowGroup.isRenaming
            Layout.fillWidth: true
            text: rowGroup.isRenaming ? full.renameDraft : ""
            onTextChanged: if (rowGroup.isRenaming) full.renameDraft = text
            onVisibleChanged: if (visible) Qt.callLater(() => renameField.takeFocus())
            Component.onCompleted: if (visible) Qt.callLater(() => renameField.takeFocus())

            function takeFocus() {
                forceActiveFocus()
                if (full.renameFresh) selectAll()
                full.renameFresh = false
            }
            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Escape) {
                    full.cancelRename()
                    event.accepted = true
                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                    full.finishRename()
                    event.accepted = true
                }
            }
        }

        PanelRowView {
            visible: !rowGroup.isEmpty && !rowGroup.isSearch && !rowGroup.isRenaming
            Layout.fillWidth: true
            row: rowGroup.modelData
            register: full.registerRow
            cursorActive: full.cursorActive
            cursorRowId: full.cursorRowId()
            dimColor: full.dimColor
            onActivated: full.dispatch(rowGroup.modelData)
            onHoveredRow: full.focusRow(rowGroup.modelData.id)
            onActionTriggered: (actionId) => full.rowAction(rowGroup.modelData, actionId)
            onCopyRequested: (kind) => full.copyOption(rowGroup.modelData, kind)
        }

        PlasmaComponents3.TextField {
            visible: rowGroup.isPicker && rowGroup.modelData.expanded
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.gridUnit
            placeholderText: rowGroup.isPicker ? rowGroup.modelData.searchPlaceholder : ""
            text: full.mullvadQuery
            onTextChanged: full.mullvadQuery = text
            onVisibleChanged: if (visible) Qt.callLater(() => forceActiveFocus())
            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Escape) {
                    full.mullvadPickerOpen = false
                    full.forceActiveFocus()
                    event.accepted = true
                } else if (event.key === Qt.Key_Down || event.key === Qt.Key_Up) {
                    full.moveCursor(event.key === Qt.Key_Down ? 1 : -1)
                    event.accepted = true
                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                    full.activateCursor()
                    event.accepted = true
                }
            }
        }

        // One level of nesting is all the model ever emits,
        // so the children render through the same view
        // without the component having to recurse.
        Repeater {
            model: rowGroup.modelData && rowGroup.modelData.expanded
                ? rowGroup.modelData.children.length : 0

            PanelRowView {
                id: childView
                required property int index
                visible: full.rowVisible(childView.row)
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.gridUnit
                row: rowGroup.modelData
                    ? (rowGroup.modelData.children[childView.index] || null) : null
                register: full.registerRow
                cursorActive: full.cursorActive
                cursorRowId: full.cursorRowId()
                dimColor: full.dimColor
                onActivated: full.dispatch(childView.row)
                onHoveredRow: full.focusRow(childView.row.id)
                onCopyRequested: (kind) => full.copyOption(childView.row, kind)
            }
        }
    }

    // ---- layout -------------------------------------------------------------

    QQC2.ScrollView {
        id: scroll
        anchors.fill: parent
        contentWidth: availableWidth

        ColumnLayout {
            width: scroll.availableWidth
            spacing: Kirigami.Units.smallSpacing

            RowSurface {
                Layout.fillWidth: true
                Layout.preferredHeight: heroRow.implicitHeight + Kirigami.Units.largeSpacing
                hasCursor: full.cursorActive && full.cursorIndex === 0 && full.panel.header.toggleVisible
                hovered: heroMouse.containsMouse

                MouseArea {
                    id: heroMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    acceptedButtons: Qt.NoButton
                    onContainsMouseChanged: if (containsMouse) {
                        full.cursorActive = true
                        full.cursorIndex = 0
                    }
                }

                RowLayout {
                    id: heroRow
                    anchors.fill: parent
                    anchors.leftMargin: Kirigami.Units.smallSpacing * 2
                    anchors.rightMargin: Kirigami.Units.smallSpacing * 2
                    spacing: Kirigami.Units.largeSpacing

                    TailGaugeIcon {
                        iconSize: Kirigami.Units.iconSizes.medium
                        color: full.panel.header.dimmed ? full.dimColor : Kirigami.Theme.textColor
                        badgeColor: Kirigami.Theme.negativeTextColor
                        crossed: full.panel.header.crossed
                        warning: full.panel.header.warning
                        providerId: full.panel.header.providerId
                        opacity: full.panel.header.dimmed ? 0.5 : 1.0
                        Layout.alignment: Qt.AlignVCenter
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        PlasmaExtras.Heading {
                            level: 4
                            textFormat: Text.PlainText
                            text: full.panel.header.title
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }

                        PlasmaComponents3.Label {
                            textFormat: Text.PlainText
                            text: full.panel.header.meta
                            color: full.dimColor
                            font: Kirigami.Theme.smallFont
                            elide: Text.ElideRight
                            Layout.fillWidth: true

                            NumberAnimation on opacity {
                                id: heroPhraseFade
                                running: false
                                from: 0.0
                                to: 1.0
                                duration: 260
                                easing.type: Easing.InQuad
                            }

                            Connections {
                                target: full
                                function onPhraseIndexChanged() { heroPhraseFade.restart() }
                            }
                        }
                    }

                    Repeater {
                        model: full.panel.header.actions

                        PlasmaComponents3.ToolButton {
                            required property var modelData
                            icon.name: modelData.icon
                            display: PlasmaComponents3.AbstractButton.IconOnly
                            flat: true
                            Layout.alignment: Qt.AlignVCenter
                            onClicked: full.headerAction(modelData.id)

                            PlasmaComponents3.ToolTip.visible: hovered
                            PlasmaComponents3.ToolTip.text: modelData.label
                        }
                    }

                    PlasmaComponents3.Switch {
                        visible: full.panel.header.toggleVisible
                        checked: full.panel.header.toggleChecked
                        enabled: full.panel.header.toggleEnabled
                        // Busy is shown, never enforced: a command in flight
                        // dims the switch but leaves it clickable.
                        opacity: full.panel.header.busy ? 0.6 : 1.0
                        Layout.alignment: Qt.AlignVCenter
                        onToggled: full.service.toggleTailscale()

                        PlasmaComponents3.ToolTip.visible: hovered
                        PlasmaComponents3.ToolTip.text: full.panel.header.toggleHint
                    }
                }
            }

            PlasmaComponents3.Label {
                visible: full.panel.status.text !== ""
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.smallSpacing * 2
                Layout.rightMargin: Kirigami.Units.smallSpacing * 2
                textFormat: Text.PlainText
                text: full.panel.status.text
                color: full.panel.status.tone === "error" ? Kirigami.Theme.negativeTextColor : full.dimColor
                font: Kirigami.Theme.smallFont
                wrapMode: Text.WordWrap
            }

            // Counted, not fed the array: a Repeater handed a new JS array
            // destroys and rebuilds every delegate it holds, and `panel` is a
            // new object on every keystroke because the machine query is one of
            // its inputs. That took the field being typed into with it. Bound by
            // index, a delegate survives and re-reads its row - which is what
            // the GNOME extension has always done through its panel signature.
            Repeater {
                model: full.panel.sections.length

                ColumnLayout {
                    id: sectionView
                    required property int index
                    readonly property var modelData: full.panel.sections[sectionView.index]
                    readonly property int listStart: full.listStart(modelData)
                    // Indices of the listed rows the query leaves, so the
                    // view's count only moves when that set does.
                    readonly property var listRows: full.listRows(modelData, listStart)

                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing
                    visible: !!modelData && modelData.visible

                    Kirigami.Separator {
                        visible: sectionView.modelData.title !== ""
                        Layout.fillWidth: true
                        Layout.topMargin: Kirigami.Units.smallSpacing
                    }

                    SectionHeader {
                        visible: sectionView.modelData.title !== ""
                        text: sectionView.modelData.title
                        Layout.fillWidth: true
                    }

                    PlasmaComponents3.Label {
                        visible: sectionView.modelData.rows.length === 0 && sectionView.modelData.empty !== ""
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        textFormat: Text.PlainText
                        text: sectionView.modelData.empty
                        color: full.dimColor
                    }

                    Repeater {
                        model: sectionView.modelData ? sectionView.listStart : 0

                        RowGroup {
                            required property int index
                            // A shrinking list can evaluate this before the
                            // delegate goes, so every reader takes null.
                            modelData: sectionView.modelData
                                ? (sectionView.modelData.rows[index] || null) : null
                        }
                    }

                    // The machines, in a view that only builds the rows it
                    // shows: a tailnet of thousands was thousands of rows.
                    ListView {
                        id: rowList
                        visible: count > 0
                        Layout.fillWidth: true
                        Layout.preferredHeight: Math.min(contentHeight, Kirigami.Units.gridUnit * 20)
                        clip: true
                        interactive: contentHeight > height
                        boundsBehavior: Flickable.StopAtBounds
                        spacing: Kirigami.Units.smallSpacing
                        // Grown and shrunk at its end rather than replaced: a
                        // new count as a model resets the view to its top.
                        model: ListModel { id: rowSlots }
                        readonly property int wanted: sectionView.listRows.length
                        onWantedChanged: fitSlots()

                        function fitSlots() {
                            if (rowSlots.count > wanted) {
                                rowSlots.remove(wanted, rowSlots.count - wanted)
                                returnToBounds()
                            }
                            var added = []
                            for (var i = rowSlots.count; i < wanted; i++) added.push({slot: i})
                            if (added.length > 0) rowSlots.append(added)
                        }
                        QQC2.ScrollBar.vertical: QQC2.ScrollBar { policy: QQC2.ScrollBar.AsNeeded }

                        function reveal(id) {
                            var rows = sectionView.modelData ? sectionView.modelData.rows : []
                            for (var i = 0; i < sectionView.listRows.length; i++) {
                                if (rows[sectionView.listRows[i]].id !== id) continue
                                positionViewAtIndex(i, ListView.Contain)
                                return true
                            }
                            return false
                        }
                        Component.onCompleted: {
                            fitSlots()
                            full.registerList(rowList, true)
                        }
                        Component.onDestruction: full.registerList(rowList, false)

                        delegate: RowGroup {
                            required property int index
                            width: rowList.width
                            modelData: sectionView.modelData
                                ? (sectionView.modelData.rows[sectionView.listRows[index]] || null) : null
                        }
                    }
                }
            }

            PlasmaComponents3.Label {
                visible: full.panel.footer !== ""
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.smallSpacing * 2
                Layout.rightMargin: Kirigami.Units.smallSpacing * 2
                Layout.topMargin: Kirigami.Units.smallSpacing
                horizontalAlignment: Text.AlignRight
                textFormat: Text.PlainText
                text: full.panel.footer
                color: full.dimColor
                font: Kirigami.Theme.smallFont
                elide: Text.ElideRight
            }
        }
    }
}

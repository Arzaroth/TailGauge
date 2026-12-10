import QtQuick
import QtQuick.Window

// The Plasma popup itself, drawn offscreen against a recorded panel grown to a
// tailnet whose machines do not fit: the rows past the search field live in a
// list that scrolls on its own, inside the popup that scrolls too.
Window {
    id: root
    width: 480
    height: 720
    visible: true

    property bool expanded: true
    property var recentMullvadRegions: []
    function persistRecentMullvad(key) {}

    property QtObject tailscale: QtObject {
        property var panel: ({bar: {}, header: {actions: [], title: "", meta: ""}, status: {text: ""},
                              sections: [], footer: "", navigation: []})
        property var ui: ({})
        function refresh() {}
    }

    Check { id: check; name: "plasma-view" }
    property var full: null
    property var steps: []

    function grown(panelJson, count) {
        var panel = JSON.parse(panelJson)
        var machines = panel.sections.filter(function (s) { return s.id === "machines" })[0]
        var model = machines.rows.filter(function (r) { return r.searchKey !== "" })[0]
        var rows = machines.rows.filter(function (r) { return r.searchKey === "" })
        var nav = panel.navigation.filter(function (n) { return n.sectionId !== "machines" || n.searchKey === "" })
        for (var i = 0; i < count; i++) {
            var row = JSON.parse(JSON.stringify(model))
            row.id = "peer:" + i
            row.label = "machine-" + i
            row.searchKey = "machine-" + i
            row.copyOptions = []
            row.actions = []
            rows.push(row)
            nav.push({sectionId: "machines", rowId: row.id, action: "copy",
                      searchScope: "machines", searchKey: row.searchKey})
        }
        machines.rows = rows
        panel.navigation = nav
        return panel
    }

    function list() {
        var lists = full.rowLists.filter(function (view) { return view.count > 0 })
        return lists.length > 0 ? lists[0] : null
    }

    function inList(id) {
        var item = full.rowItems[id]
        var view = list()
        if (!item || !view) return false
        var top = item.mapToItem(view, 0, 0).y
        return top >= 0 && top + item.height <= view.height + 1
    }

    Timer {
        id: tick
        interval: 50
        repeat: true
        onTriggered: {
            if (root.steps.length === 0) {
                stop()
                check.done()
                return
            }
            try {
                root.steps.shift()()
            } catch (e) {
                check.fail("threw: " + e + "\n" + (e.stack || ""))
                root.steps = []
            }
        }
    }

    Component.onCompleted: {
        var xhr = new XMLHttpRequest()
        xhr.onreadystatechange = function () {
            if (xhr.readyState !== XMLHttpRequest.DONE) return
            var panelJson = xhr.responseText
            root.tailscale.panel = root.grown(panelJson, 200)
            var component = Qt.createComponent(Qt.resolvedUrl("../../plasma/org.tailgauge.plasmoid/contents/ui/FullRep.qml"))
            if (component.status !== Component.Ready) {
                check.fail("the popup did not load: " + component.errorString())
                check.done()
                return
            }
            // Below the pointer's resting place: a row scrolled under it would
            // take the cursor the way a hover does.
            full = component.createObject(root.contentItem, {y: 40, width: root.width, height: root.height - 40})
            var target = "peer:40"
            steps = [
                function () {
                    check.ok("the machines are in a list of their own", root.list() !== null)
                    check.ok("which builds only the rows on screen",
                             Object.keys(full.rowItems).filter(function (k) { return k.indexOf("peer:") === 0 }).length < 100)
                    full.focusRow("peer:0")
                },
            ]
            for (var i = 0; i < 40; i++)
                steps.push(function () { full.moveCursor(1) }, function () {})
            steps.push(function () {
                check.equal("the cursor walked down the list", full.cursorRowId(), target)
                check.ok("and its row is inside the list's visible area", root.inList(target))
            })
            steps.push(function () {
                var view = root.list()
                root.kept = view.contentY
                check.ok("the list has scrolled", root.kept > 0)
                root.tailscale.panel = root.grown(panelJson, 201)
            }, function () {}, function () {
                check.equal("a machine joining keeps the list where it was", root.list().contentY, root.kept)
                root.tailscale.panel = root.grown(panelJson, 199)
            }, function () {}, function () {
                check.equal("and so does one leaving", root.list().contentY, root.kept)
            })
            tick.start()
        }
        xhr.open("GET", Qt.resolvedUrl("fixtures/panel.json"))
        xhr.send()
    }

    property real kept: 0
}

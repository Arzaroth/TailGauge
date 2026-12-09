import QtQuick
import Harness

// The Plasma service, loaded in a plain QML runtime against a recorded panel.
// Plasma is the one that goes out through a shell, so what this covers on top
// of the Omarchy harness is the quoting: a command line the engine keys a
// source by, with a JSON blob interpolated into it.
Item {
    Check { id: check; name: "plasma" }
    property var service: null

    // Answer the poll in flight, and the one queued behind it, so the next
    // step starts with nothing running.
    function settle(json) {
        while (service._inflight["panel"]) {
            var proc = Registry.find(service._inflight["panel"])
            if (!proc) return
            proc.answer(json, "", 0)
        }
    }

    Component.onCompleted: {
        service = check.load("../../plasma/org.tailgauge.plasmoid/contents/ui/ProviderService.qml", this)
        if (!service) return
        check.run("fixtures/panel.json", function (panelJson) {
            check.equal("no panel yet", service.panel.status.text, "Checking…")
            check.equal("nothing installed yet", service.installed, false)

            var asked = Registry.find("panel")
            check.ok("the service asked for a panel on its own", asked !== null)
            if (!asked) return

            // What crossed the shell: one `sh -c` with everything quoted inside it.
            var line = asked.commandLine
            check.ok("it goes through a shell", line.indexOf("sh -c ") === 0)
            check.ok("the binary is named", line.indexOf("tailgauge") !== -1)
            check.ok("the JSON survived the quoting", line.indexOf("activeProviderId") !== -1)

            asked.answer(panelJson, "", 0)

            check.equal("the panel landed", service.panel.header.title, "workstation")
            check.equal("installed follows the header", service.installed, true)
            check.equal("active follows the header", service.active, true)
            check.equal("selfName follows the header", service.selfName, "workstation")
            check.ok("the sections arrived", service.panel.sections.length === 7)

            // A click flips the local copy on the frame it was clicked.
            settle(panelJson)
            Registry.clear()
            service.down()
            check.equal("the click shows immediately", service.active, false)
            check.ok("and the command was run", Registry.find("ctl") !== null)

            // The quoting, against a value that would end the command if it
            // reached the shell unquoted. Nothing in the fixture can do that,
            // so the value is put where the frontend serialises one.
            // The click's own refresh is still outstanding, and the service
            // will not ask twice at once, so let it finish first.
            settle(panelJson)
            Registry.clear()
            var hostile = "x'; rm -rf ~; echo 'pwned"
            service.activeProviderId = hostile
            service.refresh()
            var quoted = Registry.find("panel")
            check.ok("the hostile provider id was sent", quoted !== null)
            if (quoted) {
                // Undo the shell's own quoting, then read back what sh would
                // have passed: the value has to arrive as one argument, intact.
                var inner = check.unquote(quoted.commandLine.substring("sh -c ".length))
                var ui = JSON.parse(check.unquote(inner.substring(inner.indexOf("{") - 1)))
                // Surviving a shell round trip intact is the property: sh
                // would hand the binary this value as one argument, so
                // nothing in it was ever a command.
                check.equal("it arrives as data, not as commands",
                            ui.activeProviderId, hostile)
                check.ok("the quote it tried to close with was escaped",
                         inner.indexOf("'\\''") !== -1)
            }
            service.activeProviderId = ""

            // A rename hands the name over after --, as one argument whatever
            // it holds, says which row is in flight, and lets go when it ends.
            settle(panelJson)
            Registry.clear()
            service.renameAccount("bbbb", "   ")
            check.equal("a blank name runs nothing", Registry.find("rename-account"), null)
            service.renameAccount("bbbb", " it's; $(touch pwned) ")
            var renaming = Registry.find("rename-account")
            check.ok("the rename went out", renaming !== null)
            if (renaming) {
                var script = check.unquote(renaming.commandLine.substring("sh -c ".length))
                check.ok("the trimmed name follows -- as one quoted argument",
                         script.indexOf("'rename-account' 'bbbb' '--' 'it'\\''s; $(touch pwned)'") !== -1)
                check.equal("the row is in flight", service.renamingAccountId, "bbbb")
                check.equal("and the binary is told so", service._ui().renamingAccountId, "bbbb")
                check.ok("it is work the user asked for", service.busy)
                renaming.answer("", "", 0)
                check.equal("the row lets go when it ends", service.renamingAccountId, "")
            }

            // A second rename asked while one runs waits its turn rather than
            // being dropped, and goes out once the first ends.
            Registry.clear()
            service.renameAccount("aaaa", "Office")
            service.renameAccount("bbbb", "Home")
            var renames = function () {
                return Registry.running.filter(function (p) {
                    return p.commandLine.indexOf("rename-account") !== -1
                })
            }
            check.equal("one rename runs at a time", renames().length, 1)
            var first = Registry.find("rename-account")
            if (first) {
                check.ok("in the order asked", first.commandLine.indexOf("Office") !== -1)
                first.answer("", "", 0)
                check.equal("the second goes out once the first ends", renames().length, 2)
                var second = Registry.find("rename-account")
                check.ok("with its own name", second !== first && second.commandLine.indexOf("Home") !== -1)
                check.equal("and its row is the one in flight", service.renamingAccountId, "bbbb")
                second.answer("", "", 0)
                check.equal("nothing is left waiting", service.renamingAccountId, "")
            }

            // Output that is not a panel is reported, not drawn.
            settle(panelJson)
            Registry.clear()
            service.refresh()
            var broken = Registry.find("panel")
            if (broken) {
                broken.answer("not json at all", "", 0)
                check.ok("unreadable output is reported", service.lastError.length > 0)
                check.equal("and the last good panel stays", service.panel.header.title, "workstation")
            }

            // A refresh queued behind the answer that settles a click asks
            // without the click: the daemon has agreed, so it decides again.
            settle(panelJson)
            Registry.clear()
            service.down()
            var settling = Registry.find("panel")
            service.refresh()
            var agreed = JSON.parse(panelJson)
            agreed.header.toggleChecked = false
            settling.answer(JSON.stringify(agreed), "", 0)
            var queued = Registry.find("panel")
            check.ok("the queued refresh went out", queued !== null && queued !== settling || (queued && queued.running))
            if (queued)
                check.equal("it no longer carries the override", JSON.parse(check.unquote(check.unquote(queued.commandLine.substring("sh -c ".length)).substring(check.unquote(queued.commandLine.substring("sh -c ".length)).indexOf("{") - 1))).active, undefined)

            // A switch while a poll is in flight: that answer was asked for the
            // old provider, so it is not drawn, and the new one is asked for as
            // soon as it lands rather than on the next tick.
            settle(panelJson)
            Registry.clear()
            service.refresh()
            var before = Registry.find("panel")
            service.switchProvider({id: "netbird"})
            before.answer(panelJson, "", 0)
            check.equal("the old provider's answer is not drawn",
                        service.panel.header.title, "TailGauge")
            var after = Registry.find("panel")
            check.ok("the new provider is asked for at once", after !== null && after !== before)
            if (after)
                check.ok("asked with the new provider",
                         after.commandLine.indexOf('"activeProviderId":"netbird"') !== -1)

            // A closed popup asks for the bar alone. One opened mid poll never
            // draws that answer, which has no machines, and asks for the whole
            // panel behind it.
            settle(panelJson)
            Registry.clear()
            service.attentive = false
            service.refresh()
            var lightAsk = Registry.find("panel")
            check.ok("a closed popup asks for a light panel",
                     lightAsk !== null && lightAsk.commandLine.indexOf('"closed":true') !== -1)
            service.attentive = true
            var light = JSON.parse(panelJson)
            light.light = true
            light.header.title = "asked while closed"
            if (lightAsk) lightAsk.answer(JSON.stringify(light), "", 0)
            check.ok("an open popup never draws a light answer",
                     service.panel.header.title !== "asked while closed")
            var fullAsk = Registry.find("panel")
            check.ok("opening asked for the whole panel behind it",
                     fullAsk !== null && fullAsk !== lightAsk
                     && fullAsk.commandLine.indexOf('"closed":false') !== -1)
        })
    }
}

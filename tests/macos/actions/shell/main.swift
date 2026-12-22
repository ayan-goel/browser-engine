import AppKit

let selfTest = true
let app = ReaderApp.shared as! ReaderApp
if ReaderApp.visible {
    MainActor.assumeIsolated { DesktopGuard.begin(attended: CommandLine.arguments.contains("--attended")) }
    app.setActivationPolicy(.regular)
    app.finishLaunching()
}

@MainActor
func decisions(_ host: ActionHost, _ other: ActionHost) {
    let flow = host.flow
    let reader = host.reader
    app.focus(host)
    host.capture("start")
    flow.request("viewer", expecting: "Unsolicited")
    let request = flow.view.buttons.first!
    NSApp.sendAction(request.action!, to: request.target, from: request)
    precondition(flow.view.heading.stringValue == "Choose a simulation")
    let button = host.handoff()
    host.capture("handoff")
    NSApp.sendAction(button.action!, to: button.target, from: button)
    flow.expect("Allow a handoff to Mock Viewer?", ["Deny", "Allow Once"])
    flow.check("allow", "Unsolicited")
    flow.check("handoff", "Unapproved")
    flow.click("Allow Once")
    flow.expect("Handoff confirmed", [])
    flow.check("handoff", "Stale")

    host.showRequests()
    let old = host.handoff()
    let first = reader.currentTab.button
    host.press(#selector(reader.newTab))
    let second = reader.currentTab.button
    precondition(first !== second && reader.tabCount == 2)
    flow.check("handoff", "Stale")
    first.performClick(nil)
    precondition(reader.currentTab.button === first)
    _ = host.handoff()
    old.performClick(nil)
    flow.check("handoff", "Unapproved")
    second.performClick(nil)
    flow.check("handoff", "Stale")
    _ = host.handoff()
    host.press(#selector(reader.closeTab))
    precondition(reader.currentTab.button === first && reader.tabCount == 1)
    flow.check("handoff", "Stale")

    let late = host.handoff()
    host.submit("guide.html")
    precondition(try! reader.page.snapshot().pending == "fixture://reader/guide.html")
    precondition(flow.view.isHidden)
    flow.check("handoff", "Stale")
    host.delivered("fixture://reader/guide.html")
    _ = host.handoff()
    late.performClick(nil)
    flow.check("handoff", "Unapproved")
    host.press(#selector(reader.refresh))
    flow.check("handoff", "Stale")
    host.delivered("fixture://reader/guide.html")

    _ = host.handoff()
    host.submit("color.html")
    reader.page.stopLoading()
    host.delivered("fixture://reader/guide.html")
    flow.check("handoff", "Stale")

    _ = host.handoff()
    host.submit("missing.html")
    precondition(try! reader.page.snapshot().error != nil)
    flow.check("handoff", "Stale")
    host.submit("index.html#top")
    host.delivered("fixture://reader/index.html#top")
    reader.editAddress()
    let editor = reader.location.currentEditor()!
    editor.string = "fixture://draft/ignored"
    let background = host.handoff()
    precondition(editor.string == "fixture://draft/ignored")
    app.focus(other)
    precondition(flow.view.isHidden)
    background.performClick(nil)
    flow.check("handoff", "Background")
    _ = other.handoff()
    other.capture("private")
    app.focus(nil)
    precondition(other.flow.view.isHidden)
    app.focus(other)
    other.flow.check("handoff", "Stale")
    app.focus(host)
    flow.check("handoff", "Stale")
    reader.cancelEditing()
    _ = host.handoff()
    flow.click("Deny")
    flow.check("handoff", "Stale")
    print("B4 ReaderWindow decisions passed.")
}

@MainActor
func transfers(_ host: ActionHost, _ other: ActionHost, _ session: ActionSession) {
    let flow = host.flow
    host.showRequests()
    flow.click("Share")
    flow.expect("Share one sample?", ["Deny", "Allow Once"])
    flow.click("Allow Once")
    flow.expect("Choose a sample", ["Cancel", "note.txt", "list.txt"])
    host.capture("chooser")
    let stale = flow.view.buttons.last!
    app.focus(other)
    app.focus(host)
    stale.performClick(nil)
    flow.check("take", "Stale")
    flow.click("Share")
    flow.click("Allow Once")
    flow.click("list.txt")
    flow.expect("Shared list.txt", [])
    precondition(flow.view.detail.stringValue == "4 bytes")
    flow.check("take", "Stale")

    host.showRequests()
    host.stage()
    host.capture("progress")
    flow.click("Cancel")
    flow.check("finish", "Stale")
    host.showRequests()
    host.stage()
    host.press(#selector(host.reader.refresh))
    flow.check("finish", "Stale")
    host.delivered("fixture://reader/index.html#top")
    host.stage()
    host.complete()
    host.showRequests()
    flow.click("Save")
    flow.click("Allow Once")
    flow.click("LOG.TXT", expecting: "Collision")
    flow.expect("Name already in use", ["Reveal Details"])
    flow.click("Reveal Details")
    flow.expect("log.txt", [])

    app.focus(other)
    other.stage()
    other.complete()
    other.showRequests()
    let closed = other.handoff()
    other.reader.window.close()
    precondition(other.reader.tabCount == 0 && app.foreground == nil)
    closed.performClick(nil)
    other.flow.check("handoff", "Stale")

    // Reuse the same Rust owner so an uncleared private shelf would
    // collide with the new window's destination.
    let fresh = ActionHost(session, privateMode: true)
    app.focus(fresh)
    fresh.stage()
    fresh.flow.click("Cancel")
    fresh.reader.window.close()
    app.focus(host)
    host.reader.window.close()
    precondition(host.reader.tabCount == 0 && app.foreground == nil)
    print("B3 ReaderWindow transfers passed.")
}

fixture_run { fixture in
    MainActor.assumeIsolated {
        let session = ActionSession(fixture!)
        let normal = ActionHost(session)
        let other = ActionHost(session, privateMode: true)
        decisions(normal, other)
        transfers(normal, other, session)
    }
}

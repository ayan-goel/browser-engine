import AppKit

@MainActor
func checkDecisions(_ session: ActionSession) {
    let normal = Workflow(session, privateWindow: false)
    let other = Workflow(session, privateWindow: true)
    normal.select()
    other.request("viewer", expecting: "Background")
    for (request, error) in [
        ("popup", "Unsupported"), ("unknown", "Unsupported"), ("automatic", "Unsolicited"),
    ] {
        normal.request(request, expecting: error)
    }
    precondition(other.view.buttons.isEmpty && normal.view.buttons.isEmpty)
    normal.request("viewer")
    normal.expect("Allow a handoff to Mock Viewer?", ["Deny", "Allow Once"])
    normal.capture("handoff")
    normal.check("handoff", "Unapproved")
    normal.request("upload", expecting: "Busy")
    normal.click("Deny")
    normal.check("handoff", "Stale")

    other.select()
    other.request("viewer")
    other.expect("Allow a handoff to Mock Viewer?", ["Deny", "Allow Once"])
    other.capture("private")
    other.click("Allow Once")
    other.expect("Handoff confirmed", [])
    other.check("handoff", "Stale")
    other.check("allow", "Stale")

    for interruption in ["stop", "navigate", "blur", "close"] {
        other.request("viewer")
        let late = other.view.buttons.last!
        other.interrupt(interruption)
        if interruption == "close" { other.check("reopen", "OK") }
        other.select()
        other.check("allow", "Stale")
        other.request("viewer")
        late.performClick(nil)
        precondition(other.lastStatus == "Stale")
        other.click("Deny")
    }

    normal.select()
    normal.request("viewer")
    other.select()
    precondition(normal.view.isHidden)
    normal.check("allow", "Background")
    normal.select()
    normal.check("allow", "Stale")
    print("B4 offscreen decisions passed.")
}

@MainActor
func checkTransfers(_ session: ActionSession) {
    let normal = Workflow(session, privateWindow: false)
    normal.select()
    normal.request("upload")
    normal.expect("Share one sample?", ["Deny", "Allow Once"])
    normal.capture("upload")
    normal.click("Allow Once")
    normal.expect("Choose a sample", ["Cancel", "note.txt", "list.txt"])
    normal.capture("chooser")
    normal.click("Cancel", expecting: "Cancelled")
    normal.check("note", "Stale")
    normal.request("upload")
    normal.click("Allow Once")
    let other = Workflow(session, privateWindow: true)
    other.select()
    precondition(normal.view.isHidden)
    normal.select()
    normal.check("list", "Stale")
    normal.check("take", "Stale")
    for sample in ["note.txt", "list.txt"] {
        normal.request("upload")
        normal.click("Allow Once")
        normal.click(sample)
        normal.expect("Shared " + sample, [])
        precondition(normal.view.detail.stringValue == (sample == "note.txt" ? "8 bytes" : "4 bytes"))
        normal.check("take", "Stale")
    }

    func destination() {
        normal.request("download")
        normal.expect("Save a simulated download?", ["Deny", "Allow Once"])
        normal.click("Allow Once")
        normal.expect("Choose a destination", ["Cancel", "log.txt", "LOG.TXT"])
    }
    destination()
    normal.capture("destination")
    normal.click("Cancel", expecting: "Cancelled")
    normal.check("save", "Stale")
    destination()
    normal.click("log.txt")
    normal.expect("0 of 6 bytes", ["Cancel"])
    normal.chunk()
    normal.expect("3 of 6 bytes", ["Cancel"])
    normal.capture("progress")
    normal.check("reveal", "Missing")
    let late = normal.view.buttons.first!
    normal.click("Cancel")
    normal.expect("Download canceled", [])
    normal.capture("cancel")
    normal.check("reveal", "Missing")
    normal.check("finish", "Stale")
    destination()
    normal.click("log.txt")
    late.performClick(nil)
    precondition(normal.lastStatus == "Stale")
    normal.chunk()
    normal.chunk()
    normal.expect("6 of 6 bytes", ["Cancel"])
    normal.check("reveal", "Missing")
    normal.finish()
    normal.expect("Download complete", ["Reveal Details"])
    normal.click("Reveal Details")
    normal.expect("log.txt", [])
    precondition(normal.view.detail.stringValue == "6 bytes · Quarantined in memory")
    normal.capture("reveal")
    destination()
    normal.click("LOG.TXT", expecting: "Collision")
    normal.expect("Name already in use", ["Reveal Details"])
    normal.capture("collision")
    normal.check("save", "Stale")
    normal.click("Reveal Details")
    normal.expect("log.txt", [])
    other.select()
    other.check("reveal", "Missing")
    print("B3 offscreen transfers passed.")
}

_ = NSApplication.shared
fixture_run { fixture in
    MainActor.assumeIsolated {
        let session = ActionSession(fixture!)
        checkDecisions(session)
        checkTransfers(session)
    }
}

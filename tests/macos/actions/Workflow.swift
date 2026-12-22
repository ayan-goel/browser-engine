import AppKit

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

// The owner and its windows exist only inside the synchronous Rust callback.
// Selection is synthetic because these windows never become key on screen.
@MainActor
final class ActionSession {
    let fixture: OpaquePointer
    weak var foreground: Workflow?

    init(_ fixture: OpaquePointer) { self.fixture = fixture }
}

@MainActor
final class Workflow {
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 380, height: 168),
                          styleMask: .borderless, backing: .buffered, defer: false)
    let view = DecisionView()
    let privateWindow: Bool
    private let session: ActionSession
    private var requestID: UInt32 = 0
    private var capability = ""
    private(set) var lastStatus = ""

    init(_ session: ActionSession, privateWindow: Bool) {
        self.session = session
        self.privateWindow = privateWindow
        window.isRestorable = false
        window.contentView = view
        view.configure()
        view.isHidden = true
    }

    private func send(_ event: String, id: UInt32) -> Receipt {
        let result = fixture_step(session.fixture, privateWindow, id, event)
        lastStatus = text(result.status)
        return result
    }

    func check(_ event: String, _ expected: String) {
        _ = send(event, id: requestID)
        precondition(lastStatus == expected, "\(event) returned \(lastStatus), expected \(expected)")
    }

    func select() {
        check("select", "OK")
        if session.foreground !== self {
            session.foreground?.view.isHidden = true
            session.foreground = self
        }
    }

    func interrupt(_ event: String) {
        check(event, "OK")
        view.isHidden = true
    }

    func request(_ event: String, expecting status: String = "OK") {
        let result = send(event, id: 0)
        precondition(lastStatus == status)
        guard lastStatus == "OK" else {
            precondition(result.request == 0 && text(result.origin).isEmpty)
            return
        }
        requestID = result.request
        capability = text(result.detail)
        view.origin.stringValue = text(result.origin)
        view.mode.stringValue = text(result.mode) + " window"
        view.isHidden = false
        let choices = [("Deny", "deny"), ("Allow Once", "allow")]
        switch capability {
        case "MockViewerHandoff":
            show("Allow a handoff to Mock Viewer?", "This simulation won’t open another app.", choices)
        case "ChooseUpload":
            show("Share one sample?", "You’ll choose a sample before sharing.", choices)
        case "Download":
            show("Save a simulated download?", "The sample stays in memory.", choices)
        default: preconditionFailure("Unexpected prompt")
        }
    }

    private func show(_ title: String, _ message: String, _ choices: [(String, String)] = []) {
        // A removed button can still send an event. Bind its original
        // request here so a late decision never approves a replacement.
        view.display(title, message, choices) { [weak self, requestID] event in
            self?.respond(event, id: requestID)
        }
    }

    func chunk() { respond("chunk", id: requestID) }
    func finish() { respond("finish", id: requestID) }

    private func respond(_ event: String, id: UInt32) {
        let reply = send(event, id: id)
        let reveal = [("Reveal Details", "reveal")]
        switch lastStatus {
        case "Stale", "Background": return
        case "Collision":
            show("Name already in use", "The original download is unchanged.", reveal)
            return
        case "Cancelled":
            show("Selection canceled", "Nothing was shared or saved.")
            return
        case "OK": break
        default: preconditionFailure("Unexpected response to \(event): \(lastStatus)")
        }
        switch event {
        case "deny": show("Request denied", "No access was granted.")
        case "allow":
            switch capability {
            case "MockViewerHandoff":
                check("handoff", "OK")
                show("Handoff confirmed", "Mock Viewer did not open.")
            case "ChooseUpload":
                show("Choose a sample", "Only the selected sample will be shared.",
                     [("Cancel", "dismiss"), ("note.txt", "note"), ("list.txt", "list")])
            case "Download":
                show("Choose a destination", "Choose a name for the in-memory sample.",
                     [("Cancel", "dismiss-save"), ("log.txt", "save"), ("LOG.TXT", "duplicate")])
            default: preconditionFailure("Unexpected approval")
            }
        case "note", "list":
            let sample = send("take", id: id)
            precondition(lastStatus == "OK")
            show("Shared " + text(sample.detail), "\(sample.count) bytes")
        case "save", "duplicate", "chunk":
            show(text(reply.detail), "Staging in memory", [("Cancel", "cancel")])
        case "cancel": show("Download canceled", "Partial data discarded.")
        case "finish": show("Download complete", "Quarantined in memory", reveal)
        case "reveal": show(text(reply.detail), "\(reply.count) bytes · Quarantined in memory")
        default: preconditionFailure("Unexpected action")
        }
    }
}

import AppKit

/// Only run in the one-document fixture. The same app-wide limit must
/// survive a failure, explicit repeat, Stop, tab close and a new window.
@MainActor
final class SingleChecks: LiveCase {
    init() { super.init() }

    func run(_ path: String) async throws {
        switch path {
        case "/":
            try await load("/")
            try require(hub.fetched == ["style.css", "logo.png"], "missing allowed parts")
            host.refresh()
        case "/status":
            submit(Self.site + path)
            try await until("HTTP failure") { try frame.pending == nil }
            try require(try frame.error == "HTTP error 503.", "first request did not fail as scripted")
            try require(try frame.retry == 0 && host.retryButton == nil, "trial offered Retry")
            host.page.send("retry:1")
        case "/held":
            submit(Self.site + path)
            try await until("held image") { hub.fetched.last == "held.png" }
            host.stopPage()
        default:
            throw LiveFault("unknown single-use control")
        }
        try await Self.settled()
        submit(Self.site + "/")
        try await until("second submission") { try frame.pending == nil }
        try require(try frame.error != nil && frame.retry == 0, "repeat not refused")
        host.newDocument()
        submit(Self.site + "/")
        try await until("second tab") { try frame.pending == nil }
        try require(try frame.error != nil && frame.retry == 0, "another tab started a document")
        host.window.close()
        let next = LiveCase()
        next.submit(Self.site + "/")
        try await next.until("second window") { try next.frame.pending == nil }
        try require(try next.frame.error != nil && next.frame.retry == 0, "another window started a document")
        next.host.window.close()
        try await Self.settled()
        try require(hub.opened == [Self.site + path] && hub.receiptCount == 0, "more than one open")
        print("One document across failure, cancellation or success and every later action")
    }
}

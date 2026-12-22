import WebKit

@MainActor
enum RestartChecks {
    static func run(id: UUID, preparing: Bool) throws {
        // A unique run ID prevents an old profile or cookie from satisfying a
        // fresh restart check. The signed test bundle has its own data store.
        guard Bundle.main.bundleIdentifier == "local.browser-engine.tests" else {
            throw CheckFailure("Restart test requires an isolated bundle.")
        }
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(id.uuidString)
        let profile = try ProfileStore(directory: directory)
        let jar = WKWebsiteDataStore.default().httpCookieStore
        let url = URL(string: "https://restart.invalid/test")!
        let saved = SavedWindow(tabs: [SavedTab(url: url, zoom: 1.5, scroll: 10)], active: 0)
        if preparing {
            try profile.setSetting("restore", value: "1")
            try profile.saveSession([saved], generation: profile.sessionGeneration)
            guard let cookie = HTTPCookie(properties: [
                .name: "session", .domain: "restart.invalid", .path: "/", .value: id.uuidString,
                .expires: Date().addingTimeInterval(600), .secure: "TRUE"
            ]) else { throw CheckFailure("Could not make a synthetic cookie.") }
            var complete = false
            jar.setCookie(cookie) { complete = true }
            try WebsiteChecks.wait({ complete }, "Timed out persisting synthetic session.")
            print("Prepared restart fixture.")
        } else {
            defer { try? FileManager.default.removeItem(at: directory) }
            var restored: [HTTPCookie]?
            jar.getAllCookies { restored = $0 }
            try WebsiteChecks.wait({ restored != nil }, "Timed out restoring cookie store.")
            guard try profile.session() == [saved],
                  let cookie = restored?.first(where: { $0.domain == "restart.invalid" && $0.value == id.uuidString })
            else { throw CheckFailure("Session or cookie missing across process restart.") }
            var complete = false
            jar.delete(cookie) { complete = true }
            try WebsiteChecks.wait({ complete }, "Cookie cleanup timed out.")
            print("Fresh process recovered the eligible profile and WebKit cookie.")
        }
    }
}

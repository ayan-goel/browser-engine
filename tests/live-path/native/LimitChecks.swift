import AppKit

/// Pages exactly at a limit load. One step further loses a picture or the
/// page, never more than that, and asks for nothing extra.
@MainActor
final class LimitChecks: LiveCase {
    init() { super.init() }

    func run() async throws {
        // 64 KiB of HTML and 64 KiB of CSS, the most that each may hold.
        try await parts("/full", Self.title, ["style.css", "logo.png"])
        let table = [0xdf, 0xe6, 0xdc]
        try require(try shows(table), "the largest sheet did not apply")
        // One picture past 1 MiB, then one past what the page has left.
        try await parts("/broad", "Broad", ["broad.png", "logo.png"])
        try require(try shows([0xee, 0xb2, 0x8b]), "the picture after an oversized one is missing")
        try await parts("/brim", "Brim", ["brim.png", "logo.png"])
        try require(try !shows([0xee, 0xb2, 0x8b]), "a picture past the page total")
        // 64 parts, the most that one page may ask for.
        try await parts("/crowd", "Crowd", (0..<64).map { "\($0).png" })
        let page = try pixels(), fetched = hub.fetched
        submit(Self.site + "/crush")
        try await until("a page with 65 pictures") { try frame.pending == nil }
        // The scan refuses the whole list, and a failed worker gives no reason.
        let message = try frame.error ?? "nothing"
        try require(message == "The page could not be drawn.", "65 pictures said \(message)")
        try require(try frame.title == "Crowd" && hub.fetched == fetched, "65 pictures were asked for")
        host.stopPage()
        try await until("the kept page's own pixels") { try pixels() == page }
        try await load("/")
        try require(hub.unclean == 0, "a child ended badly")
        host.window.close()
        try await Self.settled()
        print("Held every page limit and recovered")
    }

    private func parts(_ path: String, _ title: String, _ names: [String]) async throws {
        let before = hub.fetched, opens = hub.opened.count
        try await load(path, title: title)
        try require(hub.fetched == before + names && hub.opened.count == opens + 1, "\(path) requests")
    }

    private func shows(_ wanted: [Int]) throws -> Bool {
        let image = try drawn()
        for y in stride(from: 0, to: image.pixelsHigh, by: 2) {
            for x in stride(from: 0, to: image.pixelsWide, by: 2) where color(image, x, y) == wanted { return true }
        }
        return false
    }
}

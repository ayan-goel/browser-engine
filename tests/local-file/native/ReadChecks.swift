import Darwin
import Foundation

struct CheckFailure: Error, CustomStringConvertible {
    let description: String
    init(_ text: String) { description = text }
}

func require(_ condition: Bool, _ text: String) throws {
    if !condition { throw CheckFailure(text) }
}

/// The host's single read, on files this process creates in its container.
struct ReadChecks {
    let outside: String
    let port: UInt16

    func run() throws {
        // The runner opens these same files and port without a sandbox first.
        guard let attempts = AccessChecks.attempts(outside, port: port),
              AccessChecks.denied(attempts) else { throw CheckFailure("host reached another file or loopback") }
        try refuse(URL(fileURLWithPath: outside + "/page.html"), .unavailable, "unpicked file")

        let root = FileManager.default.temporaryDirectory.appendingPathComponent("read-" + UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer { try? FileManager.default.removeItem(at: root) }
        // A symbolic link in the container's own path would hide the results.
        let folder = root.resolvingSymlinksInPath().path.withCString { realpath($0, nil) }
        guard let folder else { throw CheckFailure("container path") }
        let base = URL(fileURLWithPath: String(cString: folder))
        free(folder)
        func file(_ name: String, _ data: Data) throws -> URL {
            let url = base.appendingPathComponent(name)
            try data.write(to: url)
            return url
        }

        let page = Data("<p>é</p>".utf8)
        let good = try file("page.HTML", page)
        var picked = PickedFile(good)
        try require(try picked.read() == page, "wrong bytes")
        do {
            _ = try picked.read()
            throw CheckFailure("second read succeeded")
        } catch PickedFile.Refusal.spent {}

        let full = Data(repeating: 97, count: PickedFile.limit)
        var largest = PickedFile(try file("full.htm", full))
        try require(try largest.read() == full, "size limit")
        try refuse(try file("over.htm", full + [97]), .large, "one byte over")
        try refuse(try file("empty.html", Data()), .empty, "empty")
        try refuse(try file("bad.html", Data([0x3c, 0xc3, 0x28])), .encoding, "encoding")
        try refuse(try file("cut.html", Data([0x61, 0xe2, 0x82])), .encoding, "cut encoding")
        try refuse(try file("page.txt", page), .kind, "extension")
        try refuse(base.appendingPathComponent("none.html"), .unavailable, "missing")
        try refuse(URL(string: "https://example.com/page.html")!, .kind, "remote address")

        let folderPage = base.appendingPathComponent("folder.html")
        try FileManager.default.createDirectory(at: folderPage, withIntermediateDirectories: false)
        try refuse(folderPage, .kind, "directory")
        let fifo = base.appendingPathComponent("fifo.html")
        try require(mkfifo(fifo.path, 0o600) == 0, "fifo setup")
        try refuse(fifo, .kind, "fifo")
        let link = base.appendingPathComponent("link.html")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: good)
        try refuse(link, .link, "link")
        let through = base.appendingPathComponent("through")
        try FileManager.default.createSymbolicLink(at: through, withDestinationURL: base)
        try refuse(through.appendingPathComponent("page.HTML"), .link, "link in the path")

        let label = PickedFile.label("a\u{202e}lmth.\u{0}\u{2028}b\n.html")
        try require(label == "almth.b.html", "label")
        try require(PickedFile.label(String(repeating: "x", count: 300)).count == 80, "long label")
    }

    private func refuse(_ url: URL, _ expected: PickedFile.Refusal, _ name: String) throws {
        var picked = PickedFile(url)
        do {
            _ = try picked.read()
        } catch let refusal as PickedFile.Refusal {
            return try require(refusal == expected, "\(name) gave \(refusal)")
        }
        throw CheckFailure("\(name) was read")
    }
}

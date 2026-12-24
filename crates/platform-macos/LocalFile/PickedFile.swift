import Darwin
import Foundation

/// One read of one chosen file. The value holds a path only until then.
struct PickedFile {
    enum Refusal: Error, Equatable {
        case kind, link, unavailable, notLocal, empty, large, encoding, spent

        var message: String {
            switch self {
            case .kind: return "Choose one .html or .htm file."
            case .link: return "This path goes through a link. Choose the file itself."
            case .unavailable: return "This file could not be read."
            case .notLocal: return "This file is not on this Mac yet. Download it in Finder, then open it."
            case .empty: return "This file is empty."
            case .large: return "This file is larger than 256 KB, the most a local page can hold."
            case .encoding: return "This file is not UTF-8 text."
            case .spent: return "This file was already read. Open it again to read it again."
            }
        }
    }

    static let limit = 256 * 1024
    /// For the origin label only. Never stored or logged.
    let name: String
    private var url: URL?

    init(_ url: URL) {
        self.url = url
        name = PickedFile.label(url.lastPathComponent)
    }

    /// Read once, then forget the path and release the scoped right.
    mutating func read() throws -> Data {
        guard let url else { throw Refusal.spent }
        self.url = nil
        // The panel already began this access. Balance it even on failure so
        // the app keeps no more of the grant than macOS insists on.
        defer { url.stopAccessingSecurityScopedResource() }
        guard url.isFileURL, ["html", "htm"].contains(url.pathExtension.lowercased()) else {
            throw Refusal.kind
        }
        // INVARIANT: decide from this descriptor, never from the path again.
        // Nonblocking keeps a FIFO from holding the browser.
        let fd = open(url.path, O_RDONLY | O_NOFOLLOW_ANY | O_NONBLOCK | O_CLOEXEC)
        guard fd >= 0 else { throw errno == ELOOP ? Refusal.link : Refusal.unavailable }
        defer { close(fd) }
        return try PickedFile.contents(fd)
    }

    private static func contents(_ fd: Int32) throws -> Data {
        var info = stat()
        guard fstat(fd, &info) == 0 else { throw Refusal.unavailable }
        guard info.st_mode & S_IFMT == S_IFREG else { throw Refusal.kind }
        // Reading such a file would make the system fetch it over a network.
        guard info.st_flags & UInt32(SF_DATALESS) == 0 else { throw Refusal.notLocal }
        guard info.st_size > 0 else { throw Refusal.empty }
        guard info.st_size <= limit else { throw Refusal.large }
        // One spare byte detects growth after the size check.
        var data = Data(count: limit + 1)
        var used = 0
        while used <= limit {
            let count = data.withUnsafeMutableBytes {
                Darwin.read(fd, $0.baseAddress! + used, limit + 1 - used)
            }
            if count < 0 && errno == EINTR { continue }
            guard count >= 0 else { throw Refusal.unavailable }
            if count == 0 { break }
            used += count
        }
        guard used > 0 else { throw Refusal.empty }
        guard used <= limit else { throw Refusal.large }
        data.count = used
        guard String(validatingUTF8: [CChar](data.map { CChar(bitPattern: $0 == 0 ? 1 : $0) }) + [0]) != nil else {
            throw Refusal.encoding
        }
        return data
    }

    /// A file name is untrusted text beside a security label. Drop anything
    /// that could reorder, hide or break the line.
    static func label(_ name: String) -> String {
        let scalars = name.precomposedStringWithCanonicalMapping.unicodeScalars.filter {
            switch $0.properties.generalCategory {
            case .control, .format, .lineSeparator, .paragraphSeparator, .privateUse, .surrogate, .unassigned:
                return false
            default: return true
            }
        }
        let text = String(String.UnicodeScalarView(scalars))
        return text.count > 80 ? text.prefix(40) + "…" + text.suffix(39) : text
    }
}

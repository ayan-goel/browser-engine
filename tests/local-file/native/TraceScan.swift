import Foundation

/// Search this app's whole container for one synthetic marker. A finding
/// names the file and the kind of match. It never quotes any content.
struct TraceScan {
    let marker: String
    /// The check's own folder, excluded only while a page file must exist.
    var except: URL?

    /// Marker files belong to one run, so an earlier one can never match.
    func findings() -> (found: [String], files: Int, unreadable: Int) {
        let home = URL(fileURLWithPath: NSHomeDirectory()).resolvingSymlinksInPath()
        let kinds = [("text", Data(marker.utf8)), ("UTF-16LE", marker.data(using: .utf16LittleEndian)!),
                     ("UTF-16BE", marker.data(using: .utf16BigEndian)!)]
        var found: [String] = [], files = 0, unreadable = 0
        let walk = FileManager.default.enumerator(at: home, includingPropertiesForKeys: [.isRegularFileKey])
        while let url = walk?.nextObject() as? URL {
            if let except, url.lastPathComponent == except.lastPathComponent {
                walk?.skipDescendants()
                continue
            }
            let name = label(url, home)
            if url.lastPathComponent.contains(marker) { found.append("\(name) (name)") }
            guard (try? url.resourceValues(forKeys: [.isRegularFileKey]))?.isRegularFile == true else { continue }
            guard let data = try? Data(contentsOf: url) else {
                // A file that was replaced during the walk is not a finding.
                if FileManager.default.fileExists(atPath: url.path) { unreadable += 1 }
                continue
            }
            files += 1
            for (kind, needle) in kinds where data.range(of: needle) != nil {
                let age = (try? FileManager.default.attributesOfItem(atPath: url.path)[.modificationDate] as? Date)
                    .map { String(format: ", written %.1f s ago", -$0.timeIntervalSinceNow) } ?? ""
                found.append("\(name) (\(kind)\(age))")
            }
        }
        return (found, files, unreadable)
    }

    func requireClean() throws {
        let (found, files, unreadable) = findings()
        try require(found.isEmpty, "trace kept: " + found.joined(separator: "; "))
        try require(unreadable == 0, "\(unreadable) container files could not be read")
        print("No trace in \(files) container files")
    }

    private func label(_ url: URL, _ home: URL) -> String {
        let path = url.resolvingSymlinksInPath().path
        let local = path.hasPrefix(home.path + "/") ? String(path.dropFirst(home.path.count + 1)) : url.lastPathComponent
        return local.replacingOccurrences(of: marker, with: "<marker>")
    }
}

/// Keep looking while pages run. macOS writes preferences late and removes
/// them later still, so one scan at the end can miss a value or meet it by
/// chance.
final class TraceWatch: @unchecked Sendable {
    private let lock = NSLock()
    private var stopped = false
    private var seen: [String: (first: Double, last: Double)] = [:]
    private let done = DispatchSemaphore(value: 0)

    init(marker: String, except: URL) {
        let scan = TraceScan(marker: marker, except: except)
        let start = DispatchTime.now().uptimeNanoseconds
        Thread.detachNewThread { [self] in
            while !lock.withLock({ stopped }) {
                let hits = scan.findings().found
                let time = Double(DispatchTime.now().uptimeNanoseconds - start) / 1e9
                for hit in hits {
                    // Drop the changing age so one file stays one finding.
                    let name = hit.components(separatedBy: ", written").first! + (hit.contains(", written") ? ")" : "")
                    seen[name] = (seen[name]?.first ?? time, time)
                }
                usleep(10_000)
            }
            done.signal()
        }
    }

    func finish() -> [String] {
        lock.withLock { stopped = true }
        done.wait()
        return seen.map { String(format: "%@ from %.2f to %.2f s", $0.key, $0.value.first, $0.value.last) }.sorted()
    }
}

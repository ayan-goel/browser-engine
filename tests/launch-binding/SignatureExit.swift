import Darwin
import Foundation

// Recent Apple Silicon releases can return from run() and terminate the
// child for a signing violation. A signal alone cannot identify its cause.
enum SignatureExit {
    static func matches(_ report: Data, tool: String, pid: Int32, parent: Int32) -> Bool {
        guard let newline = report.firstIndex(of: 10),
              let fields = try? JSONSerialization.jsonObject(with: report.suffix(from: newline + 1))
                  as? [String: Any],
              fields["procName"] as? String == tool,
              fields["codeSigningID"] as? String == role,
              fields["pid"] as? Int32 == pid,
              fields["parentPid"] as? Int32 == parent,
              let exception = fields["exception"] as? [String: Any] else { return false }
        return exception["type"] as? String == "EXC_CRASH" &&
            exception["signal"] as? String == "SIGKILL (Code Signature Invalid)"
    }

    static func confirmed(_ tool: String, pid: Int32, deadline: DispatchTime) -> Bool {
        let files = FileManager.default
        let folder = files.homeDirectoryForCurrentUser.appendingPathComponent("Library/Logs/DiagnosticReports")
        let fd = open(folder.path, O_EVTONLY)
        guard fd >= 0 else { return false }
        let signal = DispatchSemaphore(value: 0)
        let events = DispatchSource.makeFileSystemObjectSource(
            fileDescriptor: fd, eventMask: [.write, .rename, .extend], queue: .global())
        events.setEventHandler { signal.signal() }
        events.setCancelHandler { close(fd) }
        events.activate()
        defer { events.cancel() }

        // Read only this run's uniquely named test report. Never print
        // contents, keep a copy, or use another process's failure as evidence.
        repeat {
            guard let names = try? files.contentsOfDirectory(atPath: folder.path) else { return false }
            for name in names where name.hasPrefix(tool + "-") && name.hasSuffix(".ips") {
                let path = folder.appendingPathComponent(name)
                guard let handle = try? FileHandle(forReadingFrom: path) else { continue }
                defer { try? handle.close() }
                if let data = try? handle.read(upToCount: 1 << 20),
                   matches(data, tool: tool, pid: pid, parent: getpid()) {
                    return DispatchTime.now() < deadline
                }
            }
        } while DispatchTime.now() < deadline && signal.wait(timeout: deadline) == .success
        return false
    }
}

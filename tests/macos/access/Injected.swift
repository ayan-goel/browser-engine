import Darwin
import Foundation

// Loaded into Browser.app by the test driver only. The app on disk has no
// probe, and its signature is checked before and after each run.
private let environment = ProcessInfo.processInfo.environment
nonisolated(unsafe) private var scratch: URL?

private func fail(_ code: Int32) -> Never { _exit(code) }

private func report(_ phase: String) {
    guard let root = environment["BE_ACCESS_ROOT"],
          let port = environment["BE_ACCESS_PORT"].flatMap(UInt16.init),
          let results = AccessChecks.attempts(root, port: port) else { fail(95) }
    // Send only the phase, this program's identity and six error numbers.
    let identity = Bundle.main.bundleIdentifier ?? "none"
    let line = "\(phase) \(identity) " + results.map(String.init).joined(separator: ",") + "\n"
    guard line.withCString({ write(3, $0, strlen($0)) }) == line.utf8.count else { fail(96) }
}

@_cdecl("access_begin")
func accessBegin() {
    report("start")
    // The app's self-test writes captures below its working directory. Give
    // it an empty one that the sandbox itself allows, then remove it.
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("be-access-" + UUID().uuidString)
    do {
        try FileManager.default.createDirectory(
            at: directory.appendingPathComponent("target"), withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700])
    } catch { fail(97) }
    guard FileManager.default.changeCurrentDirectoryPath(directory.path) else { fail(98) }
    scratch = directory
}

@_cdecl("access_finish")
func accessFinish() {
    // Repeat after windows, tabs, Library and recovery ran in this process.
    report("finish")
    _ = FileManager.default.changeCurrentDirectoryPath("/")
    if let scratch { try? FileManager.default.removeItem(at: scratch) }
}

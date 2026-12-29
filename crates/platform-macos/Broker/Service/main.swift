import Foundation
import Security

#if BROKER_CHECKS
guard let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
      let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
      let port = UInt16(raw), let checks = AccessChecks.attempts(root, port: port),
      AccessChecks.denied(checks) else { exit(1) }
#endif
let executable = Bundle.main.bundleURL.appendingPathComponent(BrokerPins.tool)
// Rust calls this for each paused child, before the child gets a request.
// Build the rule again each time from this service's sealed Info.plist.
private func confirmWorker(_ pid: Int32) -> Bool {
    guard let rule = Identity.workerRequirement(BrokerPins.child) else { return false }
    return Identity.verify(running: pid, against: rule) == errSecSuccess
}

let configured = executable.withUnsafeFileSystemRepresentation { path in
    #if HTTPS_BROWSER
    // Only the signed service chooses this sandbox location. No page
    // address or file-system path travels over the client connection.
    guard let library = FileManager.default.urls(for: .libraryDirectory, in: .userDomainMask).first
    else { return false }
    return library.resolvingSymlinksInPath().withUnsafeFileSystemRepresentation { parent in
        broker_configure_https(path, parent, confirmWorker)
    }
    #else
    return broker_configure(path, confirmWorker)
    #endif
}
guard configured else { exit(1) }
let service = BrokerService()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()

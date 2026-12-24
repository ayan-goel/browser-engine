import Foundation
import Security

#if BROKER_CHECKS
guard let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
      let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
      let port = UInt16(raw), let checks = AccessChecks.attempts(root, port: port),
      AccessChecks.denied(checks) else { exit(1) }
#endif
let executable = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Controlled")
// Rust calls this for each paused child, before the child gets a request.
// Build the rule again each time from this service's sealed Info.plist.
let configured = executable.withUnsafeFileSystemRepresentation { path in
    broker_configure(path) { pid in
        guard let rule = Identity.workerRequirement(BrokerPins.child) else { return false }
        return Identity.verify(running: pid, against: rule) == errSecSuccess
    }
}
guard configured else { exit(1) }
let service = BrokerService()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()

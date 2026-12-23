import Foundation

#if BROKER_CHECKS
guard let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
      let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
      let port = UInt16(raw), let checks = AccessChecks.attempts(root, port: port),
      AccessChecks.denied(checks) else { exit(1) }
#endif
let executable = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Controlled")
guard executable.withUnsafeFileSystemRepresentation({ broker_configure($0) }) else { exit(1) }
let service = BrokerService()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()

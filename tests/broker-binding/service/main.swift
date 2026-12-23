import Foundation
import Security

// Reject each mismatch independently before accepting requests. A crash
// or missing callback cannot satisfy either static rejection check.
let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Controlled")
for (role, key) in [(BrokerPins.child, "WrongHash"), (BrokerPins.service, "NestedCDHash")] {
    do {
        _ = try BoundHelper(tool, identifier: role, key: key)
        exit(1)
    } catch BoundHelper.Rejection.preflight(errSecCSReqFailed) {
        continue
    } catch {
        exit(1)
    }
}

// This target links only a fixed fixture owner. No Rust pool or alternative
// launcher is present if a requirement or process operation fails.
let service = BrokerService()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()

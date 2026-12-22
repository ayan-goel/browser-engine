import Foundation
import Security

func checkMismatch(_ mode: String, _ result: BrokerReceipt) {
    // An interruption alone cannot distinguish a bad identity from a crash.
    let app = Bundle.main.bundleURL
    let url = app.appendingPathComponent("Contents/XPCServices/Broker.xpc")
    guard let service = Bundle(url: url) else { exit(1) }
    let status: OSStatus
    switch mode {
    case "client":
        guard let caller = Identity.clientRequirement(from: service) else { exit(1) }
        status = Identity.verify(app, against: caller)
    case "service":
        guard let pin = Identity.nestedRequirement(BrokerPins.service, key: "BrokerCDHash") else { exit(1) }
        status = Identity.verify(url, against: pin)
    default:
        guard let hash = service.object(forInfoDictionaryKey: "NestedCDHash") as? String,
              hash == String(repeating: "0", count: 40) else { exit(1) }
        let expression = "identifier \"\(BrokerPins.child)\" and cdhash H\"\(hash)\""
        status = Identity.verify(url.appendingPathComponent("Contents/MacOS/Controlled"), against: expression)
    }
    require(status == errSecCSReqFailed && result.status == 10 && result.body.isEmpty &&
            result.url.isEmpty, "identity \(mode)")
    print("Rejected \(mode) identity")
}

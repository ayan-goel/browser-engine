import Foundation

enum LiveAddress {
    /// The canonical address of a public HTTPS document, or nil for all that
    /// the bundled reader opens or refuses itself. Rust alone decides.
    static func remote(_ text: String) -> String? {
        var output = Data(count: BrokerLimits.url), used = 0
        let kind = Data(text.utf8).withUnsafeBytes { input in
            output.withUnsafeMutableBytes { bytes in
                live_classify(input.bindMemory(to: UInt8.self).baseAddress, input.count,
                              bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count, &used)
            }
        }
        return kind == AddressRemote ? String(decoding: output.prefix(used), as: UTF8.self) : nil
    }
}

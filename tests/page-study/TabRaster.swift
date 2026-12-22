import Foundation

// The client selects only an in-order operation. Both peers derive the
// fixed v2 envelope from their own signed color fixture, never from a reply.
enum TabRaster: UInt64 {
    case stopped = 34
    case initial
    case loadingExit
    case reload
    case replacement

    static let spare = Identity.launcher + ".replacement"
    var generation: UInt64 { rawValue - Series.paintRecovery }

    func packet(_ kind: String) -> Data? {
        let request = kind == "request"
        let limit = request ? Series.maxRequest : Series.maxReply
        guard var bytes = Series.resource(3, kind, limit),
              bytes.count >= 36, bytes.prefix(4) == Data([66, 69, 2, request ? 1 : 2]) else {
            return nil
        }
        // Distinguish this reader from the measured page and never let an
        // earlier same-URL frame pass as a fresh recovery.
        for (index, value) in [3, generation, generation].enumerated() {
            let offset = 4 + index * 8
            withUnsafeBytes(of: value.littleEndian) { bytes.replaceSubrange(offset..<(offset + 8), with: $0) }
        }
        return bytes
    }
}

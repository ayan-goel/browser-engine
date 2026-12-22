import Foundation

// Only the signed build supplies request bytes. An operation number
// cannot select a path, a program, a reply size or arbitrary content.
@objc protocol RendererProgress {
    func rasterSent(_ operation: UInt64)
}

@objc protocol BundledRenderer {
    func render(_ sequence: UInt64, until deadline: UInt64, caller: FileHandle,
                reply: @escaping (FileHandle?, Int, Int32) -> Void)
}

enum BundledPage {
    static let maxRequest = (1 << 20) + 32
    static let maxReply = (16 << 20) + (64 << 10) + 36

    static func resource(_ sequence: UInt64, _ suffix: String, _ limit: Int) -> Data? {
        guard (1...3).contains(sequence),
              let url = Bundle.main.url(forResource: "page-\(sequence)", withExtension: suffix),
              let file = try? FileHandle(forReadingFrom: url) else { return nil }
        defer { try? file.close() }
        guard let bytes = try? file.read(upToCount: limit + 1),
              !bytes.isEmpty, bytes.count <= limit else { return nil }
        return bytes
    }
}

// Both endpoints select the signed template independently. An old scan or
// frame must fail a byte comparison even when its document body is identical.
struct SealedStep {
    let operation: UInt64
    let document: UInt64
    let phase: UInt64

    init?(_ operation: UInt64) {
        guard (1...6).contains(operation) else { return nil }
        self.operation = operation
        document = operation <= 3 ? 1 : 2
        phase = (operation - 1) % 3 + 1
    }

    func packet(reply: Bool) -> Data? {
        let limit = reply ? BundledPage.maxReply : BundledPage.maxRequest
        guard var bytes = BundledPage.resource(phase, reply ? "reply" : "request", limit),
              bytes.count >= 32 else { return nil }
        for (offset, original, current) in [(4, UInt64(2), UInt64(2)), (12, 1, document),
                                            (20, phase, operation)] {
            let range = offset..<(offset + 8)
            let wanted = withUnsafeBytes(of: original.littleEndian) { Data($0) }
            guard bytes[range] == wanted else { return nil }
            if original != current {
                withUnsafeBytes(of: current.littleEndian) { bytes.replaceSubrange(range, with: $0) }
            }
        }
        return bytes
    }
}

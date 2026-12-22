import Foundation

// Only the signed build supplies request bytes. An operation number
// cannot select a path, a program, a reply size or arbitrary content.
@objc protocol RendererProgress {
    func rasterSent()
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

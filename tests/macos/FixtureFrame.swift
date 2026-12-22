import Foundation

// The host knows the entire drawing independently. No field from a reply
// controls allocation, chooses the expected operation or supplies a link.
enum FixtureFrame {
    private static func packet(_ id: UInt64, tag: UInt8, body: Data) -> Data {
        var bytes = Data([66, 69, 2, tag])
        for number in [1, id, id] {
            withUnsafeBytes(of: number.littleEndian) { bytes.append(contentsOf: $0) }
        }
        withUnsafeBytes(of: UInt32(body.count + 4).littleEndian) { bytes.append(contentsOf: $0) }
        bytes.append(contentsOf: [64, 1, 240, 0])
        bytes.append(body)
        return bytes
    }

    static func request(_ id: UInt64) -> Data {
        let html = Data(("""
            <body style='margin:0;background:#112233;height:240px'>\
            <a href='guide.html' style='display:block;background:#174e56;width:64px;height:32px'></a>
            """).utf8)
        var body = withUnsafeBytes(of: UInt16(html.count).littleEndian) { Data($0) }
        body.append(html)
        return packet(id, tag: 1, body: body)
    }

    private static let drawing: Data = {
        var pixels = Data()
        for y in 0..<240 {
            for x in 0..<320 {
                pixels.append(contentsOf: x < 64 && y < 32 ? [23, 78, 86, 255] : [17, 34, 51, 255])
            }
        }
        // Back to front, an inert full-viewport blocker then the half-open link.
        pixels.append(contentsOf: [0, 0, 0, 0, 64, 1, 240, 0, 0, 0])
        pixels.append(contentsOf: [0, 0, 0, 0, 64, 0, 32, 0, 10, 0])
        pixels.append(contentsOf: "guide.html".utf8)
        return pixels
    }()

    static func accepts(_ bytes: Data, for id: UInt64) -> Bool {
        id != 0 && bytes.count == drawing.count + 36 && bytes == packet(id, tag: 2, body: drawing)
    }

    static func checkRejections() throws {
        let good = packet(3, tag: 2, body: drawing)
        let hits = 36 + 320 * 240 * 4
        // Preserve the first pixel while corrupting each independent field.
        for offset in [0, 2, 3, 4, 12, 20, 28, 32, 34, 40, hits - 1, hits + 8,
                       hits + 10, hits + 14, hits + 16, hits + 18, hits + 20] {
            var changed = good
            changed[offset] ^= 1
            guard !accepts(changed, for: 3) else {
                throw ReaderChecks.Failure("Child frame check failed (corrupt field)")
            }
        }
        guard !accepts(good.dropLast(), for: 3), !accepts(good + Data([0]), for: 3),
              !accepts(good, for: 4), !accepts(packet(0, tag: 2, body: drawing), for: 0) else {
            throw ReaderChecks.Failure("Child frame check failed (size or identity)")
        }
    }
}

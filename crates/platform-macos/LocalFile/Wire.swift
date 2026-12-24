import Foundation

/// Mirrors crates/script/src/local/wire.rs, little-endian on both sides.
struct LocalRequest: Equatable {
    enum Action: UInt8 { case open = 1, view, click, type, erase, turn }
    struct View: Equatable {
        /// Device pixels, with a scale of device pixels per CSS pixel.
        var width = 1, height = 1, scale = 1
        /// CSS pixels.
        var scroll = 0
        var pixels: Int { width * height * 4 }
    }

    static let size = 40
    static let maxAxis = 2048
    static let maxTyped = 64
    static let maxOffset = 1 << 20

    var action: Action
    var body = Data()
    var x = 0, y = 0

    func encode(document: UInt32, operation: UInt32, view: View, clock: UInt32) -> Data {
        var data = Data("BLP1".utf8)
        func put<T: FixedWidthInteger>(_ value: T) {
            withUnsafeBytes(of: value.littleEndian) { data.append(contentsOf: $0) }
        }
        put(document)
        put(operation)
        put(action.rawValue)
        put(UInt8(view.scale))
        put(UInt16(0))
        put(UInt32(body.count))
        put(UInt16(view.width))
        put(UInt16(view.height))
        put(UInt32(view.scroll))
        put(UInt16(x))
        put(UInt16(y))
        put(clock)
        put(UInt32(0))
        return data + body
    }
}

struct LocalReply: Equatable {
    static let size = 32
    let painted, editing: Bool
    let errors, content: Int
    /// Milliseconds until the next page timer, or nil without one.
    let wait: UInt32?

    static func isReady(_ data: Data, document: UInt32) -> Bool {
        var expected = Data("BLR1".utf8)
        withUnsafeBytes(of: document.littleEndian) { expected.append(contentsOf: $0) }
        expected.append(Data(count: 20))
        expected.append(Data(repeating: 0xff, count: 4))
        return data == expected
    }

    /// INVARIANT: every size comes from the host's own request. A worker can
    /// choose whether to send a frame but never how large it is.
    init?(_ data: Data, document: UInt32, operation: UInt32, view: LocalRequest.View) {
        guard data.count == LocalReply.size else { return nil }
        let bytes = [UInt8](data)
        func word(_ at: Int) -> UInt32 {
            (0..<4).reduce(0) { $0 | UInt32(bytes[at + $1]) << (8 * UInt32($1)) }
        }
        func half(_ at: Int) -> Int { Int(bytes[at]) | Int(bytes[at + 1]) << 8 }
        painted = bytes[12] & 1 != 0
        editing = bytes[12] & 2 != 0
        errors = half(14)
        content = Int(word(24))
        wait = word(28) == .max ? nil : word(28)
        guard Array(bytes[..<4]) == Array("BLR1".utf8), word(4) == document, word(8) == operation,
              bytes[12] <= 3, bytes[13] == 0, word(16) == (painted ? view.pixels : 0),
              half(20) == view.width, half(22) == view.height,
              content <= LocalRequest.maxOffset else { return nil }
    }
}

import Foundation

// Compile the existing fixture oracle without linking the browser or its tests.
enum ReaderChecks {
    struct Failure: Error {
        let message: String
        init(_ message: String) { self.message = message }
    }
}

// Only a sequence number crosses to the service. No request can specify a
// program, path, module, document, pipe, launch flag or environment variable.
@objc protocol Study {
    func start(reply: @escaping (Int32) -> Void)
    func measure(_ id: UInt64, reply: @escaping (Data, Int32, UInt64, UInt64) -> Void)
}

enum Series {
    static let warmups: UInt64 = 3
    static let cancel = warmups + 21
    static let recovery = cancel + 1

    static let belowLimit = recovery + 1
    static let atLimit = belowLimit + 1
    static let overLimit = atLimit + 1

    // An unreferenced image changes the pipe load without changing any
    // expected pixels or giving the client control of document contents.
    static func request(_ id: UInt64) -> Data {
        var packet = FixtureFrame.request(id)
        guard id >= belowLimit else { return packet }
        let size = (1 << 20) + Int(id) - Int(atLimit)
        let name = Data("unused.png".utf8)
        let count = size + 32 - packet.count - 7 - name.count
        withUnsafeBytes(of: UInt32(size).littleEndian) { packet.replaceSubrange(28..<32, with: $0) }
        packet.append(2)
        withUnsafeBytes(of: UInt16(name.count).littleEndian) { packet.append(contentsOf: $0) }
        withUnsafeBytes(of: UInt32(count).littleEndian) { packet.append(contentsOf: $0) }
        packet.append(name)
        packet.append(Data(repeating: 0x3c, count: count))
        precondition(packet.count == 32 + size)
        return packet
    }

    static var now: UInt64 { clock_gettime_nsec_np(CLOCK_MONOTONIC) }
}

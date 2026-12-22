import Foundation

// Compile the existing fixture oracle without linking the browser or its tests.
enum ReaderChecks {
    struct Failure: Error {
        let message: String
        init(_ message: String) { self.message = message }
    }
}

// Only the three signed page fixtures may cross as packets. The launcher
// always selects the executable, mode and operation independently.
typealias WireReply = (FileHandle?, Int, Int32, UInt64, UInt64) -> Void

@objc protocol Study {
    #if PAGE_STUDY
    #if PAGE_PRESSURE
    func stopScans(reply: @escaping PageUsageReply)
    #endif
    func pageUsage(reply: @escaping PageUsageReply)
    func reloadTab(_ id: UInt64, reply: @escaping WireReply)
    func retireIdleLauncher()
    #endif
    func start(reply: @escaping (Int32) -> Void)
    func measure(_ id: UInt64, reply: @escaping WireReply)
    func render(_ id: UInt64, source: FileHandle?, count: Int, reply: @escaping WireReply)
}

enum Series {
    // Reserve a distinct non-PID so a generic spawn failure cannot satisfy
    // the controlled raster signing mismatch.
    static let identityRefusal: Int32 = -1
    static let packetRefusal: Int32 = -2
    static let maxRequest = 32 + (1 << 20)
    static let maxReply = 36 + (16 << 20) + (64 << 10)
    static let warmups: UInt64 = 3
    static let cancel = warmups + 21
    static let recovery = cancel + 1

    static let belowLimit = recovery + 1
    static let atLimit = belowLimit + 1
    static let lastPage = atLimit + 3
    static let overLimit = lastPage + 1
    static let paintStop = overLimit + 1
    static let paintRecovery = paintStop + 1

    // Operations on the second tab belong to a single document. Bind the
    // mode to the sequence here, independently of the request's header.
    static func page(_ id: UInt64) -> (sequence: UInt64, mode: UInt32)? {
        guard id > atLimit && id <= lastPage else { return nil }
        let sequence = id - atLimit
        return (sequence, sequence == 1 ? 3 : sequence == 2 ? 4 : 2)
    }

    static func resource(_ sequence: UInt64, _ kind: String, _ limit: Int) -> Data? {
        guard let url = Bundle.main.url(forResource: "page-\(sequence)", withExtension: kind),
              let file = try? FileHandle(forReadingFrom: url) else { return nil }
        defer { try? file.close() }
        guard let bytes = try? file.read(upToCount: limit + 1), bytes.count <= limit else {
            return nil
        }
        return bytes
    }

    static func accepts(_ bytes: Data, for id: UInt64) -> Bool {
        guard let step = page(id) else { return FixtureFrame.accepts(bytes, for: id) }
        guard let expected = resource(step.sequence, "reply", maxReply)
        else { return false }
        return bytes == expected
    }

    // An unreferenced image changes the pipe load without changing any
    // expected pixels or giving the client control of document contents.
    static func request(_ id: UInt64) -> Data {
        var packet = FixtureFrame.request(id)
        guard (belowLimit...overLimit).contains(id) else { return packet }
        let size = (1 << 20) + (id == belowLimit ? -1 : id == atLimit ? 0 : 1)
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

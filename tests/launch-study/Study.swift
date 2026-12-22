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
    // Reserve a distinct non-PID so a generic spawn failure cannot satisfy
    // the controlled raster signing mismatch.
    static let identityRefusal: Int32 = -1
    static let warmups: UInt64 = 3
    static let cancel = warmups + 21
    static let recovery = cancel + 1

    static var now: UInt64 { clock_gettime_nsec_np(CLOCK_MONOTONIC) }
}

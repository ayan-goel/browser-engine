import Foundation

// Match the existing fixture's error type without linking the reader.
enum ReaderChecks {
    struct Failure: Error {
        let message: String
        init(_ message: String) { self.message = message }
    }
}

let serviceRole = Identity.client + ".renderer"
let operation: UInt64 = 3

enum Outcome: Int32 {
    case frame = 1
    case spent = 2
    case failed = 3
}

// Neither the operation nor the document can come from the caller.
@objc protocol RasterStudy {
    func render(reply: @escaping (String, Int32, Data) -> Void)
}

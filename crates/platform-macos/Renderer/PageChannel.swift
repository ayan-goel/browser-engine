import Foundation

@objc protocol PageRenderer {
    func render(tab: UInt64, document: UInt64, operation: UInt64, mode: UInt32,
                request: FileHandle, count: Int, until deadline: UInt64, caller: FileHandle,
                reply: @escaping (Int32, Int32, FileHandle?, Int) -> Void)
    #if LAUNCH_COUNTS
    // Workers started, confirmed gone and alive at most, in a test build.
    func launchCounts(reply: @escaping (UInt32, UInt32, UInt32) -> Void)
    #endif
}

@objc protocol PageProgress {
    func inputSent(_ operation: UInt64)
}

enum PageReceipt: Int32 {
    case complete = 1, stopped, failed, refused, untrusted, unconfirmed
}

enum PageChannel {
    static let duration: UInt64 = 12_000_000_000
    static let requestSizes = 45...((14 << 20) + 32)

    static func admits(_ deadline: UInt64) -> Bool {
        let now = MessagePipe.now
        return now < deadline && deadline - now <= duration
    }
}

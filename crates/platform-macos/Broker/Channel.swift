import Foundation

enum BrokerPins {
    static let service = Identity.client + ".broker"
    static let child = service + ".child"
    // Only the recipe that packages the real child names it. A wrong choice
    // starts nothing, because the sealed hash covers one exact program.
    #if LIVE_SOCKETS
    static let tool = "Contents/MacOS/Network"
    #else
    static let tool = "Contents/MacOS/Controlled"
    #endif

    static func caller() -> String? {
        Identity.clientRequirement(from: .main)
    }
}

typealias BrokerReply = (UInt64, UInt64, UInt64, UInt32, UInt16, UInt16, UInt8, Int, Int, FileHandle?) -> Void

@objc protocol BrokerChannel {
    func exchange(_ tab: UInt64, document: UInt64, operation: UInt64, role: UInt8,
                  length: Int, input: FileHandle, until deadline: UInt64, caller: FileHandle,
                  reply: @escaping BrokerReply)
    func cancel(_ tab: UInt64, document: UInt64, until deadline: UInt64,
                reply: @escaping (UInt64, UInt64, Bool) -> Void)
    #if LAUNCH_COUNTS
    // Workers started, confirmed gone and alive at most, in a test build.
    func launchCounts(reply: @escaping (UInt32, UInt32, UInt32) -> Void)
    #endif
}

#if BROKER_CHECKS
@objc protocol BrokerNotice {
    func partial(_ document: UInt64)
}
#endif

enum BrokerLimits {
    static let url = 8192
    // The same numbers as resources::page. Rust checks every body again.
    static let packet = 12 << 20
    static let document = 2 << 20
    static let sheet = 2 << 20
    static let script = 4 << 20
    static let parts: ClosedRange<UInt64> = 2...129
    static let name = 2048
    static let exchange: UInt64 = 35_000_000_000

    static func valid(_ deadline: UInt64) -> Bool {
        let now = BrokerPipe.now
        return deadline > now && deadline - now <= exchange
    }

    static func request(_ tab: UInt64, _ document: UInt64, _ operation: UInt64,
                        _ role: UInt8, _ length: Int) -> Bool {
        guard tab > 0, document > 0 else { return false }
        if role == 0 { return operation == 1 && (1...url).contains(length) }
        return (1...5).contains(role) && parts.contains(operation) && (1...name).contains(length)
    }

    static func validReply(role: UInt8, status: UInt32, http: UInt16, media: UInt16,
                           blocks: UInt8, url: Int, body: Int) -> Bool {
        if status != 0 {
            guard status <= 10, blocks == 0, url == 0, body == 0, media == 0,
                  status != 2 || role == 0 else { return false }
            if status != 6 { return http == 0 }
            return (201...599).contains(http) && ![301, 302, 303, 307, 308].contains(http)
        }
        guard http == 0, (1...self.url).contains(url), body >= 0 else { return false }
        switch role {
        case 0:
            // Only the document may carry these permissions, for a site search
            // and for the page's inline scripts.
            return media == 1 && (blocks & ~0x63) == 0 && body <= document
        case 1: return media == 2 && blocks == 0 && body <= sheet
        case 2: return (3...7).contains(media) && blocks == 0 && body <= packet
        case 3, 4: return media == 8 && blocks == 0 && body <= script
        case 5: return (9...10).contains(media) && blocks == 0 && body <= script
        default: return false
        }
    }
}

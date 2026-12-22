import Foundation

typealias BrokerReply = (UInt64, UInt64, UInt64, Int32, Int, Int, FileHandle?) -> Void

#if !PAGE_STUDY
@objc protocol BrokerProgress {
    func partialReply(_ document: UInt64, serial: UInt64)
}
#endif

@objc protocol BrokerStudy {
    #if PAGE_STUDY
    func pageUsage(until deadline: UInt64, reply: @escaping PageUsageReply)
    #else
    func close(until deadline: UInt64, reply: @escaping (Bool) -> Void)
    #endif
    func start(until deadline: UInt64, reply: @escaping (Int32) -> Void)
    func exchange(_ tab: UInt64, _ document: UInt64, _ serial: UInt64, _ operation: Int32,
                  until deadline: UInt64, caller: FileHandle, reply: @escaping BrokerReply)
}

enum Action: Int32 {
    case page = 1, sheet = 2, missing = 3, foreign = 4, cancelRead = 5
    case stop = 6, badCertificate = 7, excess = 8
    case png = 9, jpeg = 10, gif = 11
    #if !PAGE_STUDY
    case held = 12
    #endif
}

enum Status: Int32 {
    case failed = 0, html = 1, css = 2, denied = 3, stale = 4, cancelled = 5
    case certificate = 6, limit = 7
    case png = 8, jpeg = 9, gif = 10
    case missing = 404, refused = -1, identity = -2, cleanup = -3, expired = -4, stopped = -5
}

enum Pins {
    static let client = "local.browser-engine.broker-study"
    static let service = client + ".service"
    static let tool = service + ".controlled"

    // Pin the signed build attribute to avoid a circular app/service hash.
    // The temporary ad hoc bundle must stay trusted and unchanged.
    static func caller(_ bundle: Bundle) -> String? {
        #if PAGE_STUDY
        return Identity.clientRequirement(from: bundle)
        #else
        guard let raw = bundle.object(forInfoDictionaryKey: "ClientBuild") as? String,
              let build = UUID(uuidString: raw) else { return nil }
        return "identifier \"\(client)\" and info[StudyBuild] = \"\(build.uuidString)\""
        #endif
    }
}

enum BrokerDeadline {
    static func valid(_ deadline: UInt64, now: UInt64 = MessagePipe.now) -> Bool {
        deadline > now && deadline - now <= 5_000_000_000
    }
}

enum BrokerPayload {
    static func read(_ code: Int32, _ url: Int, _ body: Int, _ source: FileHandle?,
                     _ deadline: UInt64) -> (Data, Data)? {
        guard MessagePipe.now < deadline, let status = Status(rawValue: code) else { return nil }
        switch status {
        case .html, .css, .png, .jpeg, .gif:
            // INVARIANT: Check each field before adding them. A smaller
            // address cannot buy extra bytes for an oversized response.
            guard (1...64).contains(url), (0...2048).contains(body),
                  let bytes = MessagePipe.read(source, count: url + body, limit: 2112,
                                               deadline: deadline) else { return nil }
            return (bytes.prefix(url), Data(bytes.dropFirst(url)))
        default:
            guard url == 0, body == 0, source == nil else { return nil }
            return (Data(), Data())
        }
    }
}

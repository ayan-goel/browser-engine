import Foundation

@objc protocol BrokerStudy {
    func start(reply: @escaping (Int32) -> Void)
    func exchange(_ tab: UInt64, _ document: UInt64, _ serial: UInt64, _ operation: Int32,
                  reply: @escaping (UInt64, UInt64, UInt64, Int32, Data, Data) -> Void)
}

enum Action: Int32 {
    case page = 1, sheet = 2, missing = 3, foreign = 4, cancelRead = 5
    case stop = 6, badCertificate = 7, excess = 8
}

enum Status: Int32 {
    case failed = 0, html = 1, css = 2, denied = 3, stale = 4, cancelled = 5
    case certificate = 6, limit = 7, missing = 404, refused = -1, identity = -2
}

enum Pins {
    static let client = "local.browser-engine.broker-study"
    static let service = client + ".service"
    static let tool = service + ".controlled"

    // Pin the signed build attribute to avoid a circular app/service hash.
    // The temporary ad hoc bundle must stay trusted and unchanged.
    static func caller(_ bundle: Bundle) -> String? {
        guard let raw = bundle.object(forInfoDictionaryKey: "ClientBuild") as? String,
              let build = UUID(uuidString: raw) else { return nil }
        return "identifier \"\(client)\" and info[StudyBuild] = \"\(build.uuidString)\""
    }
}

import Foundation
import Security

/// The service receives two pipe ends and a run number. It never sees page
/// text, a path or a frame, so no method here may grow such an argument.
@objc protocol LocalPages {
    /// Reply once, after the worker was reaped or never started.
    func run(_ document: UInt32, input: FileHandle, output: FileHandle,
             reply: @escaping (Int32) -> Void)
    func stop(_ document: UInt32)
}

/// Statuses the service adds to the worker's own exit codes.
enum LocalStatus {
    static let refused: Int32 = -1
    static let untrusted: Int32 = -2
    static let killed: Int32 = -9
}

enum LocalIdentity {
    /// Accept only fixed character sets before building an expression, since
    /// XPC raises an exception for a malformed requirement.
    static func requirement(identifier: String?, hash: String?) -> String? {
        guard let identifier, !identifier.isEmpty,
              identifier.utf8.allSatisfy({ (97...122).contains($0) || $0 == 45 || $0 == 46 }),
              let hash, hash.utf8.count == 40,
              hash.utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) })
        else { return nil }
        return "identifier \"\(identifier)\" and cdhash H\"\(hash)\""
    }

    static func client(of service: Bundle) -> String? {
        // The app's hash covers this service, so it cannot appear inside it.
        // A build number signed into both sides binds them instead.
        guard let name = service.object(forInfoDictionaryKey: "ClientIdentifier") as? String,
              name.utf8.allSatisfy({ (97...122).contains($0) || $0 == 45 || $0 == 46 }),
              let text = service.object(forInfoDictionaryKey: "ClientBuild") as? String,
              let build = UUID(uuidString: text) else { return nil }
        return "identifier \"\(name)\" and info[LocalFileBuild] = \"\(build.uuidString)\""
    }

    static func matches(_ url: URL, _ expression: String) -> Bool {
        var code: SecStaticCode?
        var requirement: SecRequirement?
        guard SecStaticCodeCreateWithPath(url as CFURL, [], &code) == errSecSuccess, let code,
              SecRequirementCreateWithString(expression as CFString, [], &requirement) == errSecSuccess,
              let requirement else { return false }
        // Never consult an online trust service for a local build.
        let strict = SecCSFlags(rawValue: kSecCSStrictValidate | kSecCSCheckAllArchitectures)
        return SecStaticCodeCheckValidity(code, strict.union(.noNetworkAccess), requirement) == errSecSuccess
    }
}

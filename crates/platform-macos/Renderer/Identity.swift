import Foundation
import Security

enum Identity {
    #if PACKAGED_RENDERER
    static let client = "local.browser-engine.rust"
    #else
    private static let client = "local.browser-engine.launch-study"
    #endif
    static let launcher = client + ".launcher"
    static let raster = launcher + ".raster"

    static func clientRequirement(from service: Bundle) -> String? {
        // Sealing the service changes the enclosing app's CDHash. Bind the
        // client to this build's signed UUID without a circular hash or a
        // sandbox exception. Ad hoc signatures cannot prove a publisher.
        guard let value = service.object(forInfoDictionaryKey: "ClientBuild") as? String,
              let build = UUID(uuidString: value) else { return nil }
        return "identifier \"\(client)\" and info[StudyBuild] = \"\(build.uuidString)\""
    }

    static func nestedRequirement(_ identifier: String, key: String = "NestedCDHash") -> String? {
        // XPC raises an exception for malformed requirements. Interpolate
        // only fixed role names and a single 20-byte CDHash from the parent.
        guard let hash = Bundle.main.object(forInfoDictionaryKey: key) as? String,
              hash.utf8.count == 40,
              hash.utf8.allSatisfy({ "0123456789abcdef".utf8.contains($0) }) else { return nil }
        return "identifier \"\(identifier)\" and cdhash H\"\(hash)\""
    }

    static func verify(_ url: URL, against expression: String) -> OSStatus {
        var code: SecStaticCode?
        var requirement: SecRequirement?
        guard SecStaticCodeCreateWithPath(url as CFURL, [], &code) == errSecSuccess,
              let code,
              SecRequirementCreateWithString(expression as CFString, [], &requirement) == errSecSuccess,
              let requirement else { return errSecParam }
        // This synthetic build never consults online trust services.
        let strict = SecCSFlags(rawValue: kSecCSStrictValidate | kSecCSCheckNestedCode)
        return SecStaticCodeCheckValidity(code, strict.union(.noNetworkAccess), requirement)
    }
}

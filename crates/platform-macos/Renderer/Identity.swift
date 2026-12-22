import Foundation
import Security

enum Identity {
    #if LOCAL_DEVELOPMENT && PAGE_COMPOSITION
    static let client = "local.browser-engine.rust.signedpages"
    #elseif LOCAL_DEVELOPMENT
    static let client = "local.browser-engine.rust.signedcheck"
    #elseif PACKAGED_RENDERER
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
        let pair = "identifier \"\(client)\" and info[StudyBuild] = \"\(build.uuidString)\""
        #if LOCAL_DEVELOPMENT
        guard let signer = developmentSigner(service) else { return nil }
        return pair + " and " + signer
        #else
        return pair
        #endif
    }

    #if LOCAL_DEVELOPMENT
    private static func developmentSigner(_ service: Bundle) -> String? {
        // An Info.plist field is never an executable requirement. Validate
        // the two signed values, then construct a fixed Apple chain check.
        guard let leaf = service.object(forInfoDictionaryKey: "DevelopmentLeaf") as? String,
              leaf.utf8.count == 40,
              leaf.utf8.allSatisfy({ "0123456789ABCDEF".utf8.contains($0) }),
              let team = service.object(forInfoDictionaryKey: "DevelopmentTeam") as? String,
              team.utf8.count == 10,
              team.utf8.allSatisfy({ "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ".utf8.contains($0) })
        else { return nil }
        let rule = "anchor apple generic and certificate leaf = H\"\(leaf)\"" +
            " and certificate leaf[subject.OU] = \"\(team)\"" +
            " and certificate 1[field.1.2.840.113635.100.6.2.1] exists"
        var requirement: SecRequirement?
        guard SecRequirementCreateWithString(rule as CFString, [], &requirement) == errSecSuccess
        else { return nil }
        return rule
    }
    #endif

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

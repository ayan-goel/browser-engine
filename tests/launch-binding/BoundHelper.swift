import Foundation
import LightweightCodeRequirements
import Security

struct BoundHelper {
    enum Rejection: Error {
        case invalidPin, preflight(OSStatus), missingConstraint
    }

    private let url: URL
    private let requirement: LaunchCodeRequirement

    init(_ url: URL, identifier: String, key: String) throws {
        // INVARIANT: The role is fixed by the caller. Identity accepts only a
        // 40-digit lowercase hash from the parent's sealed Info.plist.
        guard let expression = Identity.nestedRequirement(identifier, key: key),
              var hex = Bundle.main.object(forInfoDictionaryKey: key) as? String,
              hex.count == 40 else {
            throw Rejection.invalidPin
        }
        var hash = Data()
        while !hex.isEmpty {
            guard let byte = UInt8(hex.prefix(2), radix: 16) else { throw Rejection.invalidPin }
            hash.append(byte)
            hex.removeFirst(2)
        }
        requirement = try LaunchCodeRequirement.allOf {
            SigningIdentifier(identifier)
            CodeDirectoryHash(hash)
        }
        let status = Identity.verify(url, against: expression)
        guard status == errSecSuccess else { throw Rejection.preflight(status) }
        self.url = url
    }

    func run(_ process: Process) throws {
        // The name can resolve to different code after preflight. Give the OS
        // the original pin at launch and propagate any refusal without retry.
        process.executableURL = url
        process.launchRequirement = requirement
        guard process.launchRequirement != nil else { throw Rejection.missingConstraint }
        try process.run()
    }
}

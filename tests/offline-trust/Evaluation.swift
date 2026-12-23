import Foundation
import Security

enum Failure: Error {
    case setup, fetch, result, path, control
}

enum Flag: String {
    case absent, invalid, yes, no
}

func flag(_ value: Any?) -> Flag {
    guard let value else { return .absent }
    guard CFGetTypeID(value as CFTypeRef) == CFBooleanGetTypeID(), let boolean = value as? Bool
    else { return .invalid }
    return boolean ? .yes : .no
}

func matches(_ bytes: [Data]) -> Bool {
    bytes == chain.map { Data($0) }
}

func offline<T>(
    set: () -> OSStatus, get: () -> (OSStatus, Bool), run: () throws -> T
) throws -> T {
    // INVARIANT: No evaluation or implicit result query before successful
    // disable and readback. Any failure aborts the whole run.
    guard set() == errSecSuccess else { throw Failure.fetch }
    let (status, allowed) = get()
    guard status == errSecSuccess, !allowed else { throw Failure.fetch }
    return try run()
}

func evaluate(_ label: String, _ name: String, _ seconds: Int) throws -> OSStatus {
    let certs = try chain.map { bytes in
        guard let cert = SecCertificateCreateWithData(nil, Data(bytes) as CFData)
        else { throw Failure.setup }
        return cert
    }
    // The trust-level switch covers missing issuers. The revocation
    // policy independently prohibits network use and requires a response.
    let flags =
        kSecRevocationUseAnyAvailableMethod | kSecRevocationNetworkAccessDisabled
        | kSecRevocationRequirePositiveResponse
    let ssl = SecPolicyCreateSSL(true, name as CFString)
    guard let revocation = SecPolicyCreateRevocation(CFOptionFlags(flags))
    else { throw Failure.setup }

    var created: SecTrust?
    let date = Date(timeIntervalSince1970: TimeInterval(seconds))
    guard certs.count == 3,
        SecTrustCreateWithCertificates(certs as CFArray, [ssl, revocation] as CFArray, &created)
            == errSecSuccess,
        let trust = created,
        SecTrustSetAnchorCertificates(trust, [certs[2]] as CFArray) == errSecSuccess,
        SecTrustSetAnchorCertificatesOnly(trust, true) == errSecSuccess,
        SecTrustSetVerifyDate(trust, date as CFDate) == errSecSuccess
    else { throw Failure.setup }

    return try offline(
        set: { SecTrustSetNetworkFetchAllowed(trust, false) },
        get: {
            var allowed = DarwinBoolean(true)
            let status = SecTrustGetNetworkFetchAllowed(trust, &allowed)
            return (status, allowed.boolValue)
        },
        run: { try observe(trust, label, date) }
    )
}

private func observe(_ trust: SecTrust, _ label: String, _ date: Date) throws -> OSStatus {
    guard SecTrustGetVerifyTime(trust) == date.timeIntervalSinceReferenceDate
    else { throw Failure.setup }
    var error: CFError?
    let accepted = SecTrustEvaluateWithError(trust, &error)
    guard let evaluated = SecTrustCopyCertificateChain(trust) as? [SecCertificate],
        matches(evaluated.map { SecCertificateCopyData($0) as Data })
    else { throw Failure.path }

    guard let result = SecTrustCopyResult(trust) as? [String: Any],
        result[kSecTrustEvaluationDate as String] as? Date == date,
        let outcome = result[kSecTrustResultValue as String] as? UInt32
    else { throw Failure.result }
    let ct = flag(result[kSecTrustCertificateTransparency as String])
    let checked = flag(result[kSecTrustRevocationChecked as String])
    let until = result[kSecTrustRevocationValidUntilDate as String]

    // This reproduction expects refusal and no positive evidence. Even
    // an ordinary success would need a new review. Never accept overrides.
    let status = error.map { CFErrorGetCode($0) } ?? 0
    print(
        "\(label) exact=true status=\(status) result=\(outcome)"
            + " ct=\(ct.rawValue) revocation=\(checked.rawValue) untilPresent=\(until != nil)"
    )
    guard !accepted, let error, CFErrorGetDomain(error) as String == NSOSStatusErrorDomain,
        let failure = OSStatus(exactly: status), failure != errSecSuccess,
        outcome == SecTrustResultType.recoverableTrustFailure.rawValue,
        ct == .absent, checked == .absent, until == nil
    else { throw Failure.result }
    return failure
}

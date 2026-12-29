import Foundation
import Security

func controls() throws {
    let incomplete = errSecIncompleteCertRevocationCheck
    let generic = errSecVerifyActionFailed
    // Exhaust the two observed codes, an unrelated error and success at
    // each position. No mixed pair or change to the expiry case may pass.
    let candidates = [generic, incomplete, errSecParam, errSecSuccess]
    for a in candidates {
        for b in candidates {
            for c in candidates {
                let observed = [a, b, c]
                let expected = observed == [generic, generic, incomplete]
                    || observed == [incomplete, incomplete, incomplete]
                guard observedRefusals(a, b, c) == expected else { throw Failure.control }
            }
        }
    }

    // Simulate both OS errors and a successful call that left fetching on.
    for (setter, getter, allowed) in [
        (errSecParam, errSecSuccess, false),
        (errSecSuccess, errSecParam, false),
        (errSecSuccess, errSecSuccess, true),
    ] {
        var reached = false
        do {
            try offline(set: { setter }, get: { (getter, allowed) }, run: { reached = true })
            throw Failure.control
        } catch Failure.fetch {
            guard !reached else { throw Failure.control }
        }
    }

    guard chain.count == 3 else { throw Failure.control }
    let verified = chain[0].withUnsafeBufferPointer { leaf in
        chain[1].withUnsafeBufferPointer { issuer in
            chain[2].withUnsafeBufferPointer { root in
                adapter_controls(leaf.baseAddress, leaf.count, issuer.baseAddress, issuer.count,
                                 root.baseAddress, root.count)
            }
        }
    }
    guard verified else { throw Failure.control }

    let expected = chain.map { Data($0) }
    for changed in [
        Array(expected.dropLast()), Array(expected.dropFirst()),
        [expected[0], expected[0], expected[2]], expected + [expected[2]],
        [expected[0], expected[2], expected[1]],
    ] {
        guard !matches(changed) else { throw Failure.control }
    }
    // NSNumber(1) can bridge to Bool in Swift. Require a real CFBoolean.
    guard matches(expected), flag(nil) == .absent, flag(false) == .no,
        flag(true) == .yes, flag(NSNumber(value: 1)) == .invalid
    else { throw Failure.control }
}

// The public API selects one dominant error. Keep the observations paired
// so an isolated change to the wrong-name control still fails the study.
func observedRefusals(_ historical: OSStatus, _ mismatch: OSStatus, _ late: OSStatus) -> Bool {
    let incomplete = errSecIncompleteCertRevocationCheck
    return late == incomplete && historical == mismatch
        && (historical == errSecVerifyActionFailed || historical == incomplete)
}

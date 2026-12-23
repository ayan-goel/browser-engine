import Foundation
import Security

func controls() throws {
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

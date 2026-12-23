import Foundation

// Exercise the same comparison with tiny inputs. Keep both edges of
// the requested slice under test, including a permitted trailing byte.
let reference = Data(repeating: 7, count: 36) + Data([1, 2, 3, 4, 8])
let frame = Data([1, 2, 3, 4])
for (source, bytes, expected): (Data, Data, FixtureIssue?) in [
    (reference, frame, nil),
    (Data(reference.dropLast()), frame, nil),
    (Data(reference.dropLast(2)), frame, .shortReference),
    (reference, Data([7, 2, 3, 4]), .pixels),
    (reference, Data([1, 2, 3, 8]), .pixels),
    (reference, Data([1, 2, 3]), .pixels),
    (reference, Data([1, 2, 3, 4, 8]), .pixels)
] {
    precondition(FixtureIssue.compare(source, bytes, expectedCount: 4) == expected)
}
print("Service frame comparisons passed")

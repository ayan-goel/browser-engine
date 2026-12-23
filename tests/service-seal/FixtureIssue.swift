import Foundation

// Emit only a closed category. A thrown Foundation error can include
// local paths and the service's text may describe a requested resource.
enum FixtureIssue: String, Error {
    case commitCount, address, title, offset, reference, shortReference, pixels
    case unavailable, timeout, renderer, pageFailure

    static func compare(_ reference: Data, _ frame: Data, expectedCount: Int) -> Self? {
        // The ordinary reply has a 36-byte header and can carry link
        // records after the RGBA payload. Neither belongs in the image.
        let end = 36 + expectedCount
        guard reference.count >= end else { return .shortReference }
        return frame == reference.subdata(in: 36..<end) ? nil : .pixels
    }
}

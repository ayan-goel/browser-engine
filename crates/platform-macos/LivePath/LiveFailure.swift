import Foundation

/// A failed load in the browser's words. Nothing here comes from a site.
struct LiveFailure {
    let message: String
    /// Origin and path, never a query. Absent for text that never parsed.
    let destination: String?
    /// Zero when a repeat cannot help or would look like an override.
    let retry: UInt64

    init(_ effect: PageEffect) {
        let reason = Int(effect.record.reason)
        message = Self.text(reason, status: effect.record.http_status)
        destination = effect.text.isEmpty ? nil : String(decoding: effect.text, as: UTF8.self)
        #if LIVE_TRIAL || SINGLE_PAGE_CHECKS
        // The one-document session cannot honor a retry offer.
        retry = 0
        #else
        retry = effect.record.retry
        #endif
    }

    /// The session itself could not go on.
    static let lost = LiveFailure(ReasonUnavailable)

    private init(_ reason: Int) {
        message = Self.text(reason, status: 0)
        destination = nil
        retry = 0
    }

    private static func text(_ reason: Int, status: UInt16) -> String {
        switch reason {
        case ReasonAddress: return "This address cannot be opened."
        case ReasonDNS: return "The site's address could not be found."
        case ReasonConnection: return "The connection failed."
        case ReasonCertificate: return "Certificate verification failed."
        case ReasonStatus: return "HTTP error \(status)."
        case ReasonUnsupported: return "The site's answer was refused."
        case ReasonTooLarge: return "The page is too large."
        case ReasonRenderer: return "The page could not be drawn."
        case ReasonTimeout: return "The site took too long to answer."
        default: return "A browser service stopped. Reopen the browser to load pages."
        }
    }
}

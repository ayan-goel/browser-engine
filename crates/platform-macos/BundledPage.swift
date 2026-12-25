import AppKit

/// The pages that ship inside the browser, in reading order. The engine lays
/// them out by this number, never by an address.
enum BundledPage: UInt32, CaseIterable {
    case index = 1, guide, color

    init?(_ address: String) {
        let page = address.prefix { $0 != "#" && $0 != "?" }
        guard let match = Self.allCases.first(where: { $0.url == page }) else { return nil }
        self = match
    }

    var url: String { "fixture://reader/" + key }

    var key: String {
        switch self {
        case .index: return "index.html"
        case .guide: return "guide.html"
        case .color: return "color.html"
        }
    }

    var title: String {
        switch self {
        case .index: return "Reading the web"
        case .guide: return "Where the line breaks"
        case .color: return "The color of a pixel"
        }
    }
}

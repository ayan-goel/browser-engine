import AppKit

/// What the window says and shows about a live page beside the page itself.
extension LiveTab {
    /// A picture of the live page from the frames it holds, or nil for a
    /// bundled page. It asks the session for nothing.
    func sketch(top: CGFloat) -> Sketch? {
        shown.map {
            Sketch(bands: $0.pictures, page: NSSize(width: $0.view.columns, height: $0.view.css($0.height)),
                   top: top, paper: $0.backdrop)
        }
    }

    /// Said beside the address whenever the page is softer than the display.
    var detail: String? {
        guard let shown else { return nil }
        if shown.lowered { return "Lower detail for this page" }
        return shown.view.tenths < shown.view.wanted ? "Lower detail at this size" : nil
    }
}

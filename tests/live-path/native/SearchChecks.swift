import AppKit

@MainActor
enum SearchChecks {
    static func run() throws {
        for width in [490.0, 326.0] {
            let origin = width > 400 ? "https://index.example.org" : "https://" + String(repeating: "x", count: 60) + ".example.org"
            let editor = LiveSearch(origin: origin, width: width)
            let window = editor.panel
            guard let body = window.contentView else { throw LiveFault("missing editor") }
            window.appearance = NSAppearance(named: width > 400 ? .aqua : .darkAqua)
            body.layoutSubtreeIfNeeded()
            try LiveCase.require(!window.isVisible && !window.isRestorable, "editor state")
            try LiveCase.require(!editor.send.isEnabled && editor.field.stringValue.isEmpty, "empty search")
            for (text, allowed) in [("    ", false), (String(repeating: "é", count: 257), false),
                                    ("rust book", true)] {
                editor.field.stringValue = text
                editor.controlTextDidChange(Notification(name: NSControl.textDidChangeNotification))
                try LiveCase.require(editor.send.isEnabled == allowed, "field limit")
            }
            // A test cannot submit real data. Exercise the same visible
            // editor while it has no parent sheet or broker session.
            guard let image = body.bitmapImageRepForCachingDisplay(in: body.bounds) else {
                throw LiveFault("editor surface")
            }
            body.cacheDisplay(in: body.bounds, to: image)
            guard let png = image.representation(using: .png, properties: [:]) else {
                throw LiveFault("editor capture")
            }
            let name = width > 400 ? "search-light" : "search-dark"
            print("capture \(name) \(png.base64EncodedString())")
            try LiveCase.require(!window.isVisible && LiveHub.shared.opened.isEmpty, "editor made a request")
        }
    }
}

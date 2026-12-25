import AppKit

/// Draws the native window buttons as they look in the active window, without
/// putting a window on screen. The selectors are AppKit's own and private, so
/// this file belongs to the capture build alone and never to the app.
final class ActiveWindow: NSWindow {
    override var isKeyWindow: Bool { true }
    override var isMainWindow: Bool { true }
    @objc(hasKeyAppearance) func keyLook() -> Bool { true }
    @objc(hasMainAppearance) func mainLook() -> Bool { true }
    @objc(_hasActiveAppearance) func activeLook() -> Bool { true }
    @objc(_hasActiveControls) func activeControls() -> Bool { true }

    /// Borrow this class for one capture. The returned call restores the window.
    static func adopt(_ window: NSWindow) -> () -> Void {
        guard let original = object_getClass(window) else { return {} }
        object_setClass(window, ActiveWindow.self)
        for kind in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] {
            window.standardWindowButton(kind)?.needsDisplay = true
        }
        return { object_setClass(window, original) }
    }
}

import AppKit

// Exercise AppKit's actual menu dispatch without ordering a window, posting
// system events or taking desktop focus from the person running the checks.
final class ShellTestApplication: NSApplication {
    weak var testWindow: NSWindow?
    override var keyWindow: NSWindow? { testWindow }
    override var mainWindow: NSWindow? { testWindow }
}

@MainActor
enum ShortcutChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() throws {
        guard let app = NSApp as? ShellTestApplication else {
            throw Failure("Missing offscreen application")
        }
        let first = ReaderWindow()
        let host = ReaderWindow()
        defer {
            app.testWindow = nil
            first.window.close()
            host.window.close()
        }
        app.testWindow = host.window
        try press("t", 17)
        try press("l", 37)
        try press("+", 24, shift: true)
        guard host.location.currentEditor() != nil, try host.page.snapshot().zoom == 1.1,
              host.tabCount == 2, first.tabCount == 1 else {
            throw Failure("Shortcut missed the key window or the focused field consumed zoom")
        }
        try press("w", 13)
        guard host.tabCount == 1 else { throw Failure("Close missed the selected tab") }
        try press("T", 17, shift: true)
        guard host.tabCount == 2, try host.page.snapshot().zoom == 1.1 else {
            throw Failure("Shifted reopen shortcut did not restore the closed tab")
        }
        try press("{", 33, shift: true)
        guard try host.page.snapshot().zoom == 1 else { throw Failure("Previous tab failed") }
        try press("a", 0)
        guard host.text.selectedText?.contains("Reading the web") == true else {
            throw Failure("Select All missed the page")
        }
        try press("f", 3)
        guard let editor = host.find.field.currentEditor() as? NSTextView else {
            throw Failure("Find shortcut did not focus its editor")
        }
        editor.insertText("navigation", replacementRange: editor.selectedRange())
        let match = host.text.selection
        try press("g", 5)
        guard match != nil, match != host.text.selection else { throw Failure("Find Next failed") }
        try press("G", 5, shift: true)
        guard host.text.selection == match else { throw Failure("Find Previous failed") }
        editor.doCommand(by: #selector(NSResponder.cancelOperation(_:)))
        guard host.find.isHidden, host.window.firstResponder === host.page else {
            throw Failure("Escape did not return focus to the page")
        }
        try press("f", 3)
        try press("r", 15)
        guard host.find.isHidden, host.window.firstResponder === host.page else {
            throw Failure("Reload left focus on a hidden find control")
        }
        try press("n", 45)
        guard let normal = app.testWindow?.delegate as? ReaderWindow, !normal.privateMode,
              normal !== host else { throw Failure("New window failed") }
        try press("N", 45, shift: true)
        guard let other = app.testWindow?.delegate as? ReaderWindow, other.privateMode else {
            throw Failure("New private window failed")
        }
        try press("w", 13)
        guard other.tabCount == 0 else { throw Failure("Close left a private window open") }
        normal.window.close()
        print("Shortcut checks passed.")
    }

    private static func press(_ key: String, _ code: UInt16, shift: Bool = false) throws {
        guard let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: shift ? [.command, .shift] : .command,
            timestamp: 0, windowNumber: NSApp.keyWindow?.windowNumber ?? 0,
            context: nil, characters: key, charactersIgnoringModifiers: key,
            isARepeat: false, keyCode: code
        ), NSApp.mainMenu?.performKeyEquivalent(with: event) == true else {
            throw Failure("Menu rejected Command + \(key)")
        }
    }
}

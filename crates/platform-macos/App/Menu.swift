import AppKit
import WebKit

extension BrowserApp {
    func makeMenu() -> NSMenu {
        let bar = NSMenu()
        func section(_ title: String) -> NSMenu {
            let menu = NSMenu(title: title)
            bar.addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = menu
            return menu
        }
        func item(_ menu: NSMenu, _ title: String, _ action: Selector, _ key: String = "",
                  _ modifiers: NSEvent.ModifierFlags = .command) {
            let command = menu.addItem(withTitle: title, action: action, keyEquivalent: key)
            command.target = self
            command.keyEquivalentModifierMask = modifiers
        }

        let app = section("Browser")
        item(app, "Settings…", #selector(settings), ",")
        app.addItem(.separator())
        app.addItem(withTitle: "Quit Browser", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")

        let file = section("File")
        item(file, "New Tab", #selector(newTab), "t")
        item(file, "New Window", #selector(newWindow), "n")
        item(file, "New Private Window", #selector(newPrivate), "n", [.command, .shift])
        item(file, "Open Offline Reader", #selector(openReader))
        item(file, "Reopen Tab", #selector(reopen), "t", [.command, .shift])
        item(file, "Close", #selector(close), "w")

        let edit = section("Edit")
        for (label, action, key) in [
            ("Undo", "undo:", "z"), ("Cut", "cut:", "x"), ("Copy", "copy:", "c"),
            ("Paste", "paste:", "v"), ("Select All", "selectAll:", "a"),
        ] {
            edit.addItem(withTitle: label, action: NSSelectorFromString(action), keyEquivalent: key)
        }
        item(edit, "Find…", #selector(find), "f")
        let view = section("View")
        item(view, "Enter Address", #selector(address), "l")
        item(view, "Back", #selector(back), "[")
        item(view, "Forward", #selector(forward), "]")
        item(view, "Reload", #selector(reload), "r")
        item(view, "Stop", #selector(stop), "\u{1b}", [])
        item(view, "Zoom In", #selector(larger), "+")
        item(view, "Zoom Out", #selector(smaller), "-")
        item(view, "Actual Size", #selector(resetZoom), "0")
        item(view, "Next Tab", #selector(next), "\t", .control)
        item(view, "Previous Tab", #selector(previous), "\t", [.control, .shift])

        let collection = section("Library")
        item(collection, "Bookmark Page…", #selector(bookmark), "d")
        item(collection, "Bookmarks", #selector(bookmarks), "b", [.command, .shift])
        item(collection, "History", #selector(history), "y")
        item(collection, "Downloads", #selector(downloadsPanel), "j")
        item(collection, "Clear Browsing Data…", #selector(clearData))
        return bar
    }

    @objc private func newTab() {
        if let active { active.newTab() } else { openWindow() }
    }
    @objc private func newWindow() { openWindow() }
    @objc private func newPrivate() { openWindow(privateMode: true) }
    @objc private func openReader() {
        if reader == nil { reader = ReaderWindow() }
        reader?.window.makeKeyAndOrderFront(nil)
    }
    @objc private func close() {
        if let active { active.closeTab() } else { NSApp.keyWindow?.performClose(nil) }
    }
    @objc private func reopen() { active?.reopen() }
    @objc private func address() { active?.focusAddress() }
    @objc private func next() { active?.cycle(1) }
    @objc private func previous() { active?.cycle(-1) }
    @objc private func larger() { active?.zoom(0.1) }
    @objc private func smaller() { active?.zoom(-0.1) }
    @objc private func resetZoom() { active?.zoom(0) }
    @objc private func find() { active?.toggleFind() }
    @objc private func stop() { active?.escape() }
    @objc private func back() {
        if let active { active.current?.back() } else { readerCommand("back") }
    }
    @objc private func forward() {
        if let active { active.current?.forward() } else { readerCommand("forward") }
    }
    @objc private func reload() {
        if let active { active.current?.reload() } else { readerCommand("reload") }
    }
    private func readerCommand(_ command: String) {
        if let reader, reader.window.isKeyWindow { reader.page.send(command) }
    }

    @objc private func downloadsPanel() {
        if let active { downloads(for: active)?.show() }
    }
}

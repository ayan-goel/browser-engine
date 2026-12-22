import AppKit

extension ReaderWindow: NSMenuItemValidation {
    @objc func goBack() { page.send("back") }
    @objc func goForward() { page.send("forward") }
    @objc func goHome() { page.send("home") }
    @objc func refresh() { page.send("reload") }
    @objc func larger() { page.send("zoom-in") }
    @objc func smaller() { page.send("zoom-out") }
    @objc func actualSize() { page.send("zoom-reset") }
    @objc func previousTab() { selectRelative(-1) }
    @objc func nextTab() { selectRelative(1) }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        switch item.action {
        case #selector(goBack): return back.isEnabled
        case #selector(goForward): return forward.isEnabled
        case #selector(reopenTab): return canReopen
        case #selector(previousTab), #selector(nextTab): return tabCount > 1
        default: return tabCount > 0
        }
    }

    func menu() -> NSMenu {
        // Leave targets nil so the key window's responder chain owns its shortcuts.
        // Keeping a target here would direct later windows to the first reader.
        let bar = NSMenu()
        let app = bar.section("Browser")
        app.command("Quit Browser", #selector(NSApplication.terminate(_:)), "q")
        let file = bar.section("File")
        file.command("New Window", #selector(ReaderApp.newWindow), "n")
        file.command("New Private Window", #selector(ReaderApp.newPrivateWindow), "n", shift: true)
        file.command("New Tab", #selector(newTab), "t")
        file.command("Reopen Closed Tab", #selector(reopenTab), "t", shift: true)
        file.command("Close Tab", #selector(closeTab), "w")
        file.command("Close Window", #selector(NSWindow.performClose(_:)), "w", shift: true)
        let edit = bar.section("Edit")
        edit.command("Cut", #selector(NSText.cut(_:)), "x")
        edit.command("Copy", #selector(NSText.copy(_:)), "c")
        edit.command("Paste", #selector(NSText.paste(_:)), "v")
        edit.command("Select All", #selector(NSText.selectAll(_:)), "a")
        let document = bar.section("Document")
        document.command("Open Location", #selector(editAddress), "l")
        document.command("Back", #selector(goBack), "[")
        document.command("Forward", #selector(goForward), "]")
        document.command("Reload", #selector(refresh), "r")
        document.command("Home", #selector(goHome), "")
        document.addItem(.separator())
        document.command("Zoom In", #selector(larger), "+")
        document.command("Zoom Out", #selector(smaller), "-")
        document.command("Actual Size", #selector(actualSize), "0")
        let windows = bar.section("Window")
        windows.command("Previous Tab", #selector(previousTab), "{")
        windows.command("Next Tab", #selector(nextTab), "}")
        NSApp.windowsMenu = windows
        return bar
    }
}

private extension NSMenu {
    func section(_ title: String) -> NSMenu {
        let menu = NSMenu(title: title)
        addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = menu
        return menu
    }

    func command(_ title: String, _ selector: Selector, _ key: String, shift: Bool = false) {
        let item = addItem(withTitle: title, action: selector, keyEquivalent: key)
        if shift { item.keyEquivalentModifierMask = [.command, .shift] }
    }
}

import AppKit

extension ReaderWindow: NSMenuItemValidation {
    @objc func goBack() { page.send("back") }
    @objc func goForward() { page.send("forward") }
    @objc func goHome() {
        // Home can replace the current entry without changing its address.
        leaveStart()
        resetFind()
        page.send("home")
    }

    @objc func refresh() {
        resetFind()
        text.invalidateDocument()
        page.send("reload")
    }
    @objc func stopPage() { page.stopLoading() }
    @objc func larger() { page.send("zoom-in") }
    @objc func smaller() { page.send("zoom-out") }
    @objc func actualSize() { page.send("zoom-reset") }
    @objc func previousTab() { selectRelative(-1) }
    @objc func nextTab() { selectRelative(1) }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        switch item.action {
        case #selector(showFind), #selector(findNext), #selector(findPrevious), #selector(refresh),
             #selector(selectAll(_:)):
            // These act on a document, and the start page has none to offer.
            return tabCount > 0 && !currentTab.showsStart
        case #selector(showLibrary), #selector(showHistory), #selector(showSavedTabs),
             #selector(bookmarkPage), #selector(showSettings):
            return library != nil && tabCount > 0 && librarySheet == nil
                && (item.action != #selector(bookmarkPage) || !currentTab.showsStart)
        case #selector(goBack): return back.isEnabled
        case #selector(goForward): return forward.isEnabled
        case #selector(reopenTab): return canReopen
        case #selector(stopPage): return tabCount > 0 && (try? page.snapshot().pending) != nil
        case #selector(toggleRail):
            item.title = rail.isHidden ? "Show Tabs" : "Hide Tabs"
            return tabCount > 0
        case #selector(toggleRulers):
            item.title = Rulers.shown ? "Hide Rulers" : "Show Rulers"
            return tabCount > 0
        case #selector(previousTab), #selector(nextTab): return tabCount > 1
        default: return tabCount > 0
        }
    }

    #if !PAGE_STUDY
    func menu() -> NSMenu {
        // Leave targets nil so the key window's responder chain owns its shortcuts.
        // Keeping a target here would direct later windows to the first reader.
        let bar = NSMenu()
        let app = bar.section("Browser")
        app.command("Settings…", #selector(showSettings), ",")
        app.addItem(.separator())
        app.command("Hide Browser", #selector(NSApplication.hide(_:)), "h")
        app.addItem(.separator())
        app.command("Quit Browser", #selector(NSApplication.terminate(_:)), "q")
        let file = bar.section("File")
        file.command("New Window", #selector(ReaderApp.newWindow), "n")
        file.command("New Private Window", #selector(ReaderApp.newPrivateWindow), "n", shift: true)
        file.addItem(.separator())
        file.command("New Tab", #selector(newTab), "t")
        #if LOCAL_FILE
        file.command("Open File…", #selector(ReaderApp.openFile(_:)), "o")
        #endif
        file.command("Reopen Closed Tab", #selector(reopenTab), "t", shift: true)
        file.addItem(.separator())
        file.command("Close Tab", #selector(closeTab), "w")
        file.command("Close Window", #selector(NSWindow.performClose(_:)), "w", shift: true)
        let edit = bar.section("Edit")
        edit.command("Cut", #selector(NSText.cut(_:)), "x")
        edit.command("Copy", #selector(NSText.copy(_:)), "c")
        edit.command("Paste", #selector(NSText.paste(_:)), "v")
        edit.command("Select All", #selector(NSText.selectAll(_:)), "a")
        edit.addItem(.separator())
        edit.command("Find on Page", #selector(showFind), "f")
        edit.command("Find Next", #selector(findNext), "g")
        edit.command("Find Previous", #selector(findPrevious), "g", shift: true)
        let document = bar.section("Document")
        document.command("Open Location", #selector(editAddress), "l")
        document.command("Back", #selector(goBack), "[")
        document.command("Forward", #selector(goForward), "]")
        document.command("Reload", #selector(refresh), "r")
        document.command("Stop", #selector(stopPage), ".")
        document.command("Home", #selector(goHome), "")
        let view = bar.section("View")
        view.command("Hide Tabs", #selector(toggleRail), "")
        view.command("Show Rulers", #selector(toggleRulers), "r", option: true)
        view.addItem(.separator())
        view.command("Zoom In", #selector(larger), "+")
        view.command("Zoom Out", #selector(smaller), "-")
        view.command("Actual Size", #selector(actualSize), "0")
        let library = bar.section("Library")
        library.command("Show Library", #selector(showLibrary), "L", shift: true)
        library.command("History", #selector(showHistory), "y")
        library.command("Saved Tabs", #selector(showSavedTabs), "")
        library.addItem(.separator())
        library.command("Bookmark This Page…", #selector(bookmarkPage), "d")
        let windows = bar.section("Window")
        windows.command("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m")
        windows.addItem(.separator())
        windows.command("Previous Tab", #selector(previousTab), "{")
        windows.command("Next Tab", #selector(nextTab), "}")
        NSApp.windowsMenu = windows
        return bar
    }
    #endif
}

extension NSMenu {
    func section(_ title: String) -> NSMenu {
        let menu = NSMenu(title: title)
        addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = menu
        return menu
    }

    func command(_ title: String, _ selector: Selector, _ key: String, shift: Bool = false,
                 option: Bool = false, symbol: String? = nil) {
        // AppKit matches the shifted character as well as its modifier mask.
        let equivalent = shift ? key.uppercased() : key
        let item = addItem(withTitle: title, action: selector, keyEquivalent: equivalent)
        if let symbol { item.image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil) }
        if shift { item.keyEquivalentModifierMask = [.command, .shift] }
        if option { item.keyEquivalentModifierMask = [.command, .option] }
    }
}

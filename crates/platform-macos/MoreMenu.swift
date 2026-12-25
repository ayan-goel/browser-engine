import AppKit

extension ReaderWindow {
    /// The page actions that a compact window has no room for. Each entry uses
    /// the same action and validation as the menu bar.
    func moreMenu() -> NSMenu {
        let menu = NSMenu(title: "More")
        menu.command("Find on Page", #selector(showFind), "f", symbol: "magnifyingglass")
        menu.command("Zoom In", #selector(larger), "+", symbol: "plus.magnifyingglass")
        menu.command("Zoom Out", #selector(smaller), "-", symbol: "minus.magnifyingglass")
        menu.command("Actual Size", #selector(actualSize), "0", symbol: "1.magnifyingglass")
        menu.command("Show Rulers", #selector(toggleRulers), "r", option: true, symbol: "ruler")
        menu.addItem(.separator())
        menu.command("Home", #selector(goHome), "", symbol: "house")
        menu.command("Reopen Closed Tab", #selector(reopenTab), "t", shift: true, symbol: "arrow.uturn.backward")
        if library != nil {
            menu.addItem(.separator())
            menu.command("Bookmark This Page…", #selector(bookmarkPage), "d", symbol: "bookmark")
            menu.command("Show Library", #selector(showLibrary), "L", shift: true, symbol: "books.vertical")
            menu.command("Settings…", #selector(showSettings), ",", symbol: "slider.horizontal.3")
        }
        // Bind the entries to this window. The menu can outlive a focus change.
        for item in menu.items where item.action != nil { item.target = self }
        return menu
    }

    @objc func showMore(_ sender: NSButton) {
        moreMenu().popUp(positioning: nil, at: NSPoint(x: 0, y: sender.bounds.maxY), in: sender)
    }
}

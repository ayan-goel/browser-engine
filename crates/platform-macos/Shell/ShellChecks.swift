import AppKit
import WebKit

@MainActor
enum ShellChecks {
    struct Failure: Error, CustomStringConvertible {
        let description: String
        init(_ message: String) { description = message }
    }

    static func run() throws {
        let normal = BrowserWindow(store: .nonPersistent(), isPrivate: false)
        let other = BrowserWindow(store: .nonPersistent(), isPrivate: true)
        defer {
            normal.window.close()
            other.window.close()
        }
        normal.newTab()
        other.newTab()
        normal.window.contentView?.layoutSubtreeIfNeeded()
        guard let first = normal.current, first.isActive, other.current !== first,
              normal.tabs.count == 1, other.isPrivate, normal.chrome.start.superview != nil,
              !normal.chrome.address.bounds.isEmpty, !normal.chrome.strip.bounds.isEmpty else {
            throw Failure("New-tab page and toolbar must be visible in independent windows")
        }
        try ShellCapture.run(normal)
        normal.zoom(0.1)
        normal.newTab()
        guard let second = normal.current, !first.isActive, second.isActive,
              first.webView.pageZoom > 1, second.webView.pageZoom == 1 else {
            throw Failure("Tab creation changed the original page or its zoom")
        }
        normal.focusAddress()
        guard normal.chrome.address.currentEditor() != nil else {
            throw Failure("Address field could not take focus")
        }

        normal.chrome.address.stringValue = "unsent example"
        normal.controlTextDidChange(Notification(name: NSControl.textDidChangeNotification,
                                                object: normal.chrome.address))
        let title = normal.window.title
        first.onChange?()
        second.onChange?()
        guard normal.chrome.address.stringValue == "unsent example", normal.window.title == title,
              normal.current === second else { throw Failure("Page updates displaced an edit") }
        normal.cycle(-1)
        guard normal.current === first, first.isActive, !second.isActive,
              normal.chrome.address.stringValue == first.url?.absoluteString else {
            throw Failure("Previous-tab shortcut displayed the wrong context")
        }
        normal.zoom(0)
        normal.cycle(-1)
        guard normal.current === second, first.webView.pageZoom == 1,
              normal.chrome.address.stringValue == "unsent example" else {
            throw Failure("Reverse wrap lost the address edit")
        }
        normal.escape()
        guard normal.chrome.address.currentEditor() == nil, normal.chrome.address.stringValue.isEmpty else {
            throw Failure("Escape did not return to the committed address")
        }
        normal.toggleFind()
        normal.escape()
        guard normal.chrome.find.isHidden else { throw Failure("Escape did not dismiss Find") }
        normal.toggleFind()
        guard !normal.chrome.find.isHidden else { throw Failure("Find did not open") }
        normal.controlTextDidEndEditing(Notification(name: NSControl.textDidEndEditingNotification,
                                                    object: normal.chrome.address))
        guard normal.chrome.address.stringValue.isEmpty else {
            throw Failure("Inactive address field masked the committed location")
        }
        normal.closeTab()
        guard normal.current === first, normal.chrome.find.isHidden, normal.tabs.count == 1 else {
            throw Failure("Closing a tab leaked find state")
        }
        normal.reopen()
        guard normal.tabs.count == 1 else { throw Failure("Reopened an ineligible page") }

        normal.newTab()
        normal.newTab()
        let selected = normal.current
        normal.closeTab(at: 0)
        guard normal.current === selected, normal.selectedIndex == 1,
              normal.tabs.count == 2, first.closed else {
            throw Failure("Closing a background tab disturbed the active one")
        }
        try checkClearing(normal)

        other.newTab()
        other.closeTab()
        other.reopen()
        guard other.tabs.count == 1 else { throw Failure("Restored private information") }
        var closed = false
        other.onClose = { closed = true }
        other.closeTab()
        guard closed, other.current == nil else { throw Failure("Last tab kept window alive") }
        print("Browser window checks passed")
    }

    private static func checkClearing(_ host: BrowserWindow) throws {
        guard let tab = host.current else { throw Failure("Missing selected tab") }
        let url = URL(string: "https://sample.invalid/")!
        host.canRestore = { $0 == url }
        // Model the shell's callbacks without ever making a request to the sample URL.
        tab.url = url
        tab.committedRead = true
        guard host.restorableURL(tab) == url else { throw Failure("Eligible control was rejected") }
        host.clearReopen()
        var visits = 0
        host.onCommit = { _, _ in visits += 1 }
        tab.onCommit?(url, "Old")
        guard host.restorableURL(tab) == nil, visits == 0 else {
            throw Failure("Cleared history survived a stale callback")
        }
        tab.stop()
        tab.onCommit?(url, "Fresh")
        guard host.restorableURL(tab) == url, visits == 1 else {
            throw Failure("Clearing history disabled future visits")
        }
    }
}

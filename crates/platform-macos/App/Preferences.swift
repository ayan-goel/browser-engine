import AppKit
import WebKit

extension BrowserApp {
    @objc func settings() {
        guard let profile, active?.isPrivate == false else { return }
        let panel = NSAlert()
        panel.messageText = "Browser settings"
        panel.informativeText = "Enter an HTTPS search endpoint. The browser appends a q parameter. Leave it empty to disable search."
        let search = NSTextField(string: provider?.absoluteString ?? "")
        search.placeholderString = "https://example.org/search"
        let restore = NSButton(checkboxWithTitle: "Restore eligible tabs on launch", target: nil, action: nil)
        restore.state = (try? profile.setting("restore")) == "1" ? .on : .off
        let stack = NSStackView(views: [search, restore])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.frame = NSRect(x: 0, y: 0, width: 340, height: 65)
        search.widthAnchor.constraint(equalToConstant: 340).isActive = true
        panel.accessoryView = stack
        panel.addButton(withTitle: "Save")
        panel.addButton(withTitle: "Cancel")
        guard panel.runModal() == .alertFirstButtonReturn else { return }
        do {
            let endpoint = search.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
            let url = URL(string: endpoint)
            if !endpoint.isEmpty {
                guard let url, url.scheme == "https", WebPolicy.permits(url), url.fragment == nil else {
                    throw WebPolicy.Failure.invalid
                }
            }
            try profile.setSetting("search", value: url?.absoluteString)
            try profile.setSetting("restore", value: restore.state == .on ? "1" : nil)
            configureSampling(enabled: restore.state == .on)
            updateProvider(url)
            scheduleSave()
        } catch { NSApp.presentError(error) }
    }

    func configureSampling(enabled: Bool) {
        sampleTimer?.invalidate()
        sampleTimer = nil
        positions.clear()
        guard enabled else { return }
        positions.onChange = { [weak self] in self?.scheduleSave() }
        // Bound the work to active normal tabs and avoid a page-to-host bridge.
        // A forced exit can lose the most recent second of scrolling.
        sampleTimer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                self.positions.refresh(self.windows)
            }
        }
    }

    private func updateProvider(_ url: URL?) {
        provider = url
        windows.forEach { $0.provider = url }
    }

    @objc func bookmark() {
        guard let profile, let host = active, !host.isPrivate,
              let tab = host.current, let url = tab.url else { return }
        let panel = NSAlert()
        panel.messageText = "Save this bookmark?"
        panel.informativeText = url.absoluteString
        let title = NSTextField(string: tab.title)
        title.frame = NSRect(x: 0, y: 0, width: 340, height: 24)
        panel.accessoryView = title
        panel.addButton(withTitle: "Save")
        panel.addButton(withTitle: "Cancel")
        guard panel.runModal() == .alertFirstButtonReturn else { return }
        do { try profile.bookmark(url, title: title.stringValue) }
        catch { NSApp.presentError(error) }
    }

    @objc func history() { showLibrary(false) }
    @objc func bookmarks() { showLibrary(true) }

    private func showLibrary(_ bookmarks: Bool) {
        guard let profile, let host = active, !host.isPrivate else { return }
        if library == nil { library = LibraryWindow(store: profile) }
        library?.onOpen = { [weak host, weak self] url in
            guard let self else { return }
            let target = host ?? self.openWindow()
            target.newTab(url)
            target.window.makeKeyAndOrderFront(nil)
        }
        library?.onHistoryDeletion = { [weak self] in self?.historyDeleted() }
        library?.show(bookmarks: bookmarks)
    }

    @objc func clearData() {
        guard let profile, active?.isPrivate == false else { return }
        let prompt = NSAlert()
        prompt.messageText = "Clear normal browsing data?"
        prompt.informativeText = "History includes recovery entries. Website data includes cookies. Downloaded files and bookmarks stay on disk."
        let options = ["History", "Website data", "Finished download records", "Settings"]
            .map { NSButton(checkboxWithTitle: $0, target: nil, action: nil) }
        let stack = NSStackView(views: options)
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.frame = NSRect(x: 0, y: 0, width: 300, height: 110)
        prompt.accessoryView = stack
        prompt.addButton(withTitle: "Cancel")
        prompt.addButton(withTitle: "Clear Selected")
        guard prompt.runModal() == .alertSecondButtonReturn else { return }
        do {
            if options[0].state == .on {
                try profile.clearHistory()
                historyDeleted()
                library?.reload()
            }
            if options[1].state == .on {
                let store = WKWebsiteDataStore.default()
                store.removeData(ofTypes: WKWebsiteDataStore.allWebsiteDataTypes(), modifiedSince: .distantPast) {}
            }
            if options[2].state == .on { transfers.clearFinished() }
            if options[3].state == .on {
                try profile.clearPreferences()
                configureSampling(enabled: false)
                updateProvider(nil)
            }
        } catch { NSApp.presentError(error) }
    }
}

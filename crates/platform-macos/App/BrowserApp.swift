import AppKit
import WebKit

@MainActor
final class BrowserApp: NSObject, NSApplicationDelegate {
    var profile: ProfileStore?
    var windows: [BrowserWindow] = []
    var provider: URL?
    private var ephemeral: WKWebsiteDataStore?
    private var privateTransfers: Transfers?
    let transfers = Transfers(isPrivate: false)
    var library: LibraryWindow?
    var reader: ReaderWindow?
    let positions = ScrollPositions()
    var sampleTimer: Timer?
    private var restoreWork: DispatchWorkItem?
    private var restoring = false

    var active: BrowserWindow? {
        windows.first { $0.window === NSApp.keyWindow }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.mainMenu = makeMenu()
        do {
            let folder = try FileManager.default.url(
                for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true
            ).appendingPathComponent("Browser")
            let store = try ProfileStore(directory: folder)
            profile = store
            configureSampling(enabled: try store.setting("restore") == "1")
            provider = try store.setting("search").flatMap(URL.init(string:))
            let previous = try store.session()
            let crashed = try store.setting("running") == "1"
            try store.setSetting("running", value: "1")
            restoring = true
            if !previous.isEmpty && (!crashed || review(previous)) {
                for saved in previous { openWindow(saved: saved) }
            } else if crashed {
                try store.clearSession()
            }
            restoring = false
        } catch {
            profile = nil
            restoring = false
            let warning = NSAlert(error: error)
            warning.messageText = "Normal profile unavailable. Only private browsing is available."
            warning.runModal()
        }
        if windows.isEmpty { openWindow(privateMode: profile == nil) }
        NSApp.activate()
    }

    @discardableResult
    func openWindow(privateMode: Bool = false, saved: SavedWindow? = nil) -> BrowserWindow {
        let hidden = privateMode || profile == nil
        if hidden && ephemeral == nil {
            ephemeral = .nonPersistent()
            privateTransfers = Transfers(isPrivate: true)
        }
        let data: WKWebsiteDataStore
        if hidden, let ephemeral { data = ephemeral }
        else if !hidden { data = .default() }
        else { preconditionFailure("Missing isolated data store") }

        let host = BrowserWindow(store: data, isPrivate: hidden)
        windows.append(host)
        host.provider = provider
        host.onDownload = { [weak self, weak host] transfer in
            guard let host, let self else { transfer.cancel(nil); return }
            self.downloads(for: host)?.accept(transfer, from: host.window)
        }
        host.onClose = { [weak self, weak host] in
            guard let self, let host else { return }
            self.windows.removeAll { $0 === host }
            // The final private window is the session boundary. Releasing its
            // store and jobs prevents reopen from recovering private state.
            if hidden && !self.windows.contains(where: \.isPrivate) {
                self.privateTransfers?.shutdown()
                self.privateTransfers = nil
                self.ephemeral = nil
            }
            if !hidden { self.scheduleSave() }
        }
        if !hidden {
            host.canRestore = { ProfileStore.restorable($0) && WebPolicy.permits($0) }
            host.onCommit = { [weak self] url, title in
                do { try self?.profile?.record(url, title: title) }
                catch { NSApp.presentError(error) }
            }
            host.onChange = { [weak self] in
                guard let self, self.sampleTimer != nil else { return }
                self.positions.refresh(self.windows)
                self.scheduleSave()
            }
        }
        if let saved, !hidden {
            host.restore(saved.tabs.map(\.url), active: saved.active)
            for (tab, savedTab) in zip(host.tabs, saved.tabs) {
                tab.webView.pageZoom = min(5, max(0.25, savedTab.zoom))
                positions.restore(tab, saved: savedTab)
            }
        } else {
            host.newTab()
        }
        host.window.makeKeyAndOrderFront(nil)
        return host
    }

    func downloads(for host: BrowserWindow) -> Transfers? {
        host.isPrivate ? privateTransfers : transfers
    }

    func historyDeleted() {
        restoreWork?.cancel()
        positions.clear()
        windows.filter { !$0.isPrivate }.forEach { $0.clearReopen() }
    }

    func scheduleSave() {
        guard !restoring, let profile else { return }
        restoreWork?.cancel()
        let generation = profile.sessionGeneration
        // Coalesce title/loading notifications. Deletion invalidates the
        // generation, including saves already queued on the main thread.
        let work = DispatchWorkItem { [weak self] in self?.save(generation: generation) }
        restoreWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35, execute: work)
    }

    func save(generation: UInt64) {
        guard let profile else { return }
        let snapshots: [SavedWindow] = windows.compactMap { host in
            guard !host.isPrivate else { return nil }
            var activeIndex = 0
            var items: [SavedTab] = []
            for tab in host.tabs {
                guard let url = host.restorableURL(tab) else { continue }
                if tab === host.current { activeIndex = items.count }
                items.append(SavedTab(url: url, zoom: tab.webView.pageZoom,
                                      scroll: positions.value(tab, url: url)))
            }
            return items.isEmpty ? nil : SavedWindow(tabs: items, active: activeIndex)
        }
        do { try profile.saveSession(snapshots, generation: generation) }
        catch { NSApp.presentError(error) }
    }

    private func review(_ saved: [SavedWindow]) -> Bool {
        let prompt = NSAlert()
        prompt.messageText = "Restore pages after an unexpected exit?"
        prompt.informativeText = saved.flatMap(\.tabs).map(\.url.absoluteString).joined(separator: "\n")
        prompt.addButton(withTitle: "Start Fresh")
        prompt.addButton(withTitle: "Restore")
        return prompt.runModal() == .alertSecondButtonReturn
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag { openWindow() }
        return true
    }

    func applicationWillTerminate(_ notification: Notification) {
        restoreWork?.cancel()
        if let profile {
            save(generation: profile.sessionGeneration)
            do { try profile.setSetting("running", value: nil) }
            catch { NSLog("Could not mark session as closed.") }
        }
        sampleTimer?.invalidate()
        transfers.shutdown()
        privateTransfers?.shutdown()
    }
}

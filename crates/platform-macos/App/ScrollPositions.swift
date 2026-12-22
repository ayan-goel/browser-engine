import WebKit

@MainActor
final class ScrollPositions {
    private final class Entry {
        weak var tab: WebTab?
        let url: URL
        var generation: UInt64?
        var pending: Bool
        var offset: Double
        var busy = false

        init(_ tab: WebTab, url: URL, offset: Double = 0) {
            self.tab = tab
            self.url = url
            self.offset = offset
            pending = offset > 0
        }
    }

    private var entries: [ObjectIdentifier: Entry] = [:]
    var onChange: (() -> Void)?

    // Keep persisted coordinates within the exact integer range of single-
    // precision drawing surfaces. WebKit clamps further to the current viewport.
    private static let limit = 16_777_216.0

    func restore(_ tab: WebTab, saved: SavedTab) {
        guard !tab.closed, tab.webView.configuration.websiteDataStore.isPersistent,
              ProfileStore.restorable(saved.url), saved.scroll.isFinite, saved.scroll > 0 else { return }
        let entry = Entry(tab, url: saved.url, offset: min(Self.limit, saved.scroll))
        if tab.loading { entry.generation = tab.generation + 1 }
        else if tab.url != nil { entry.generation = tab.generation }
        entries[ObjectIdentifier(tab)] = entry
    }

    func value(_ tab: WebTab, url: URL) -> Double {
        guard !tab.closed, let entry = entries[ObjectIdentifier(tab)],
              entry.tab === tab, entry.url == url else { return 0 }
        // An unopened background tab has no navigation generation yet. Once
        // bound, never persist the offset under an unrelated same-URL load.
        if entry.pending && tab.url == nil && entry.generation == nil { return entry.offset }
        let expected = tab.loading ? tab.generation + 1 : tab.generation
        return entry.generation == expected ? entry.offset : 0
    }

    func clear() {
        // Removing entry identities revokes asynchronous samples issued before
        // deletion, even if the same address is subsequently loaded again.
        entries.removeAll()
    }

    func refresh(_ windows: [BrowserWindow]) {
        entries = entries.filter { $0.value.tab?.closed == false }
        for host in windows where !host.isPrivate {
            guard let tab = host.current, tab.isActive, !tab.closed,
                  tab.webView.configuration.websiteDataStore.isPersistent else { continue }
            let key = ObjectIdentifier(tab)
            if entries[key]?.tab !== tab { entries[key] = nil }
            if tab.loading {
                if let entry = entries[key], entry.pending {
                    // Completion retires this navigation once. A second load,
                    // including one at the same address, loses restore authority.
                    if entry.generation == nil { entry.generation = tab.generation + 1 }
                    if entry.generation != tab.generation + 1
                        || (tab.pending != nil && tab.pending != entry.url) { entries[key] = nil }
                }
                continue
            }
            if tab.error != nil { entries[key] = nil; continue }
            guard !tab.webView.isLoading, let url = tab.url,
                  url == tab.webView.url, host.restorableURL(tab) == url else { continue }
            if entries[key]?.url != url || entries[key]?.generation != tab.generation {
                let entry = Entry(tab, url: url)
                entry.generation = tab.generation
                entries[key] = entry
            }
            if let entry = entries[key], !entry.busy { sample(tab, host, entry) }
        }
    }

    private func sample(_ tab: WebTab, _ host: BrowserWindow, _ entry: Entry) {
        let key = ObjectIdentifier(tab)
        let target = entry.pending ? entry.offset : -1
        entry.pending = false
        entry.busy = true
        // Only a numeric position crosses out of the isolated client world.
        // Bind arguments separately and recheck the destination inside WebKit
        // so an intervening document cannot receive another URL's scroll.
        let body = """
            if (location.href !== address) return null;
            if (position >= 0) window.scrollTo({top: position, behavior: 'instant'});
            return window.scrollY;
            """
        tab.webView.callAsyncJavaScript(
            body, arguments: ["address": entry.url.absoluteString, "position": target],
            in: nil, in: .defaultClient
        ) { [weak self, weak host, weak tab, weak entry] result in
            guard let self, let host, let tab, let entry, self.entries[key] === entry else { return }
            entry.busy = false
            guard !tab.closed, !tab.loading, tab.generation == entry.generation,
                  tab.url == entry.url, tab.webView.url == entry.url,
                  host.restorableURL(tab) == entry.url,
                  case .success(let raw) = result, let y = raw as? Double, y.isFinite else { return }
            let offset = min(Self.limit, max(0, y))
            if offset != entry.offset {
                entry.offset = offset
                self.onChange?()
            }
        }
    }
}

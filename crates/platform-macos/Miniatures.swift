import AppKit

/// Keeps one picture for each tab of one ordinary window. A private window
/// has none, because a picture of a page is a record of it.
@MainActor
final class Miniatures {
    nonisolated static let width: CGFloat = 116
    nonisolated static let tallest: CGFloat = 240
    /// Sixteen pictures of long pages fit. Older ones then give way.
    static let budget = 16 << 20

    private weak var owner: ReaderWindow?
    /// Tabs whose layout changed while an earlier picture was being painted.
    private var waiting: [ObjectIdentifier: ReaderTab] = [:]
    private var painting: Set<ObjectIdentifier> = []
    private(set) var painted = 0
    var idle: Bool { painting.isEmpty && waiting.isEmpty }

    init(owner: ReaderWindow) { self.owner = owner }

    /// Compare the layout, never the pixels. A scroll keeps its picture unless
    /// it leaves the painted band of a long page.
    func refresh(_ tab: ReaderTab) {
        guard let owner, !owner.privateMode, !tab.showsStart, let frame = try? tab.page.snapshot(),
              frame.pending == nil, tab.page.bounds.width > 0 else { return }
        let layout = tab.page.bounds.width / frame.zoom
        let shown = Self.start(frame, view: tab.page.bounds.height, layout: layout)
        let key = MiniatureKey(url: String(frame.url.prefix { $0 != "#" }), document: tab.document, width: layout, height: frame.scene.height, drawn: tab.page.drawn)
        let reach = Self.tallest * layout / Self.width
        if let old = tab.button.sketch, tab.pictured == key,
           shown >= old.top, shown + min(reach, frame.scene.height - shown) <= old.top + 2 * reach + 1 { return }
        let id = ObjectIdentifier(tab)
        guard !painting.contains(id) else {
            if let old = tab.pictured, old.url != key.url || old.document != key.document { tab.button.stale = true }
            waiting[id] = tab
            return
        }
        // Paint half a view above the reader's place and twice the height
        // that fits, so ordinary scrolling reuses the same picture.
        let top = shown == 0 ? 0 : max(0, shown - reach / 2)
        guard let sketch = Sketch.copy(tab.page, width: Int(Self.width) * 2, height: Int(Self.tallest) * 4, top: top) else {
            // Too large to copy. The tab keeps its title alone.
            tab.button.sketch = nil
            tab.pictured = key
            return
        }
        if let old = tab.pictured { tab.button.stale = old.url != key.url || old.document != key.document }
        tab.pictured = key
        painting.insert(id)
        sketch.paint { [weak self, weak tab] sketch in
            guard let self else { return }
            painting.remove(id)
            painted += 1
            let again = waiting.removeValue(forKey: id)
            guard let tab, self.owner?.holds(tab) == true else { return }
            // A commit during painting replaces the key, never this picture.
            if tab.pictured == key {
                tab.button.sketch = sketch.image == nil ? nil : sketch
                tab.button.stale = false
            }
            trim(except: tab)
            self.owner?.rail.update()
            if again != nil { refresh(tab) }
        }
    }

    func forget(_ tab: ReaderTab) {
        waiting[ObjectIdentifier(tab)] = nil
        tab.button.sketch = nil
        tab.pictured = nil
    }

    var bytes: Int { owner?.rail.rows.reduce(0) { $0 + ($1.sketch?.bytes ?? 0) } ?? 0 }

    private func trim(except tab: ReaderTab) {
        guard let owner else { return }
        for row in owner.rail.rows where bytes > Self.budget && row !== tab.button && row.state != .on {
            row.sketch = nil
        }
    }

    /// The first CSS row that the column shows. Short pages show whole. In a
    /// long page the place on screen sits a quarter of the way down.
    static func start(_ frame: ReaderSnapshot, view: CGFloat, layout: CGFloat) -> CGFloat {
        let reach = tallest * layout / width
        guard frame.scene.height > reach else { return 0 }
        return min(max(0, frame.scroll - reach / 4), frame.scene.height - reach)
    }
}

struct MiniatureKey: Equatable {
    let url: String
    let document: Int
    let width: CGFloat
    let height: Double
    /// Changes when more of a page drawn elsewhere has arrived.
    let drawn: Int
}

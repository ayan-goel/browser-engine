import AppKit

@MainActor
final class ReaderTab {
    var draft: String?
    private(set) var visitedFragment = false
    /// The new tab page covers this tab's home document until it is left.
    var showsStart: Bool { didSet { retitle() } }
    let page: ReaderPage
    let button: TabRow
    /// Counts commits, so a picture never outlives the document it shows.
    private(set) var document = 0
    var pictured: MiniatureKey?
    /// Characters above the paragraph that the person picked on the new tab
    /// page. Used once, by the commit it was meant for.
    var destination: (url: String, characters: Int)?
    private weak var owner: ReaderWindow?
    private var committed: String?
    private var place: (url: String, read: Int)?
    private var visited = false

    init(page: ReaderPage, owner: ReaderWindow, start: Bool = false) {
        self.page = page
        self.owner = owner
        showsStart = start
        page.clipsToBounds = true
        page.setAccessibilityLabel("Document")
        button = TabRow("Offline Reader", owner, #selector(owner.selectButton(_:)))
        let initial = try? page.snapshot()
        if let initial { describe(initial) }
        retitle()
        committed = initial?.url
        button.move = { [weak page] row in
            guard let page, let frame = try? page.snapshot() else { return }
            page.send("scroll", (row - frame.scroll) * frame.zoom)
        }
        page.onPresent = { [weak self] frame in self?.present(frame) }
        page.onFailure = { [weak self, weak owner] error in
            guard let self, let owner, owner.page === self.page else { return }
            owner.showIssue(error.localizedDescription)
        }
    }

    private func present(_ frame: ReaderSnapshot) {
        guard let owner else { return }
        let opened = committed != nil
        // Generation also advances on scroll and resize. Only a successful
        // address transition counts, including Back and Forward.
        let moved = frame.error == nil && committed != frame.url
        if frame.replacedDocument { document += 1 }
        if moved {
            // The old page's place belongs to the visit that is ending. A move
            // within one document does not end it.
            if !same(committed, frame.url) {
                leave()
                visited = opened
            }
            if opened { owner.library?.visit(frame.url) }
            committed = frame.url
        }
        // Back can hide a fragment in forward history. Conservatively keep the
        // reader ineligible even after branching away from that history.
        if frame.url.contains("#") { visitedFragment = true }
        // Only a later commit leaves the start page. The first frame is the
        // home document beneath it, and a failure keeps it in place.
        let left = showsStart && opened && frame.error == nil && (moved || frame.replacedDocument)
        if left {
            showsStart = false
            if owner.page === page { owner.adaptChrome() }
        }
        remember(frame)
        // A scroll presents a frame too and must not lay out the column again.
        if describe(frame) || left { owner.updateTabs() }
        track(frame)
        if owner.page === page { owner.present(frame) }
        owner.miniatures.refresh(self)
        if left { arrive() }
    }

    // MARK: Place

    /// Scroll to the paragraph picked on the new tab page. Its text finds it
    /// again, since this window has another width than the picture.
    func arrive() {
        guard let target = destination else { return }
        destination = nil
        guard target.characters > 0, let frame = try? page.snapshot(), frame.url == target.url else { return }
        var above = 0
        for run in frame.scene.runs {
            if above >= target.characters {
                page.send("scroll", (run.y - 24 - frame.scroll) * frame.zoom)
                return
            }
            above += run.text.reduce(0) { $0 + ($1.isWhitespace ? 0 : $1.unicodeScalars.count) }
        }
    }

    private func same(_ first: String?, _ second: String) -> Bool {
        first?.prefix { $0 != "#" } == second.prefix { $0 != "#" }
    }

    /// The home document under a new tab was never a visit, so it has no
    /// place. A loading line narrows the view and must not move one.
    private func remember(_ frame: ReaderSnapshot) {
        guard visited, !showsStart, frame.error == nil, frame.pending == nil, frame.scene.height > 0, page.bounds.height > 0 else { return }
        let end = frame.scroll + page.bounds.height / frame.zoom
        // The blank margin under the last line holds nothing left to read.
        let last = frame.scene.runs.reduce(0) { max($0, $1.y + $1.height) }
        place = (frame.url, end >= last ? 1000 : min(1000, Int((end / frame.scene.height * 1000).rounded())))
    }

    /// Save how far this page was read, once, as the person leaves it. A
    /// private window has no library, and the library checks for consent.
    func leave() {
        guard let place else { return }
        self.place = nil
        owner?.library?.leave(place.url, at: place.read)
    }

    /// The tab is in view again without a new frame.
    func resume() { if let frame = try? page.snapshot() { remember(frame) } }

    private func track(_ frame: ReaderSnapshot) {
        guard page.bounds.width > 0 else { return }
        button.view = frame.scroll...(frame.scroll + page.bounds.height / frame.zoom)
        button.first = Miniatures.start(frame, view: page.bounds.height, layout: page.bounds.width / frame.zoom)
    }

    // MARK: Name

    /// Only a committed frame names a tab. A draft or a pending address never does.
    @discardableResult
    private func describe(_ frame: ReaderSnapshot) -> Bool {
        title = frame.title.isEmpty ? "Offline Reader" : frame.title
        let changed = button.title != name || button.address != frame.url || button.waiting != (frame.pending != nil)
        guard changed else { return false }
        button.address = frame.url
        button.waiting = frame.pending != nil
        retitle()
        return true
    }

    private var title = "Offline Reader"
    var name: String { showsStart ? "New Tab" : title }

    private func retitle() {
        button.start = showsStart
        button.title = name
        button.describe("Tab, " + name)
    }
}

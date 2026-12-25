import AppKit

/// Paints the browser's own background behind the native window controls,
/// which stay under AppKit's management.
final class ReaderSurface: NSView {
    weak var owner: ReaderWindow?

    override func draw(_ dirtyRect: NSRect) {
        // Offscreen captures omit the NSWindow backdrop behind native controls.
        (owner?.privateMode == true ? Tone.privateBar : Tone.bar).setFill()
        dirtyRect.fill()
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        owner?.adaptChrome()
    }
}

/// Catches a click beside the open tabs. It paints only their edge, because
/// dimming the page would hide what the person is choosing between.
private final class Outside: Plate {
    var dismiss: () -> Void = {}
    override func mouseDown(with event: NSEvent) { dismiss() }
    override func draw(_ dirtyRect: NSRect) {
        Tone.line.setFill()
        NSRect(x: TabRail.width, y: 0, width: 1, height: bounds.height).fill()
    }
}

@MainActor
final class ChromeLayout {
    static let header: CGFloat = 44
    let root = ReaderSurface()
    let chrome = NSStackView()
    fileprivate let outside = Outside()
    fileprivate var leading: NSLayoutConstraint?
    fileprivate var pageTop: NSLayoutConstraint?
    fileprivate var pageLeading: NSLayoutConstraint?
    fileprivate(set) var compact = false
    fileprivate(set) var drawerOpen = false
    /// Chosen in this window only. Nothing about the layout reaches disk.
    fileprivate var railHidden = false
}

extension NSWindow {
    /// The frame shared by every browser window.
    func prepareChrome() {
        isReleasedWhenClosed = false
        // AppKit must not merge privacy contexts or restore a previous session.
        tabbingMode = .disallowed
        isRestorable = false
        contentMinSize = NSSize(width: 440, height: 300)
        // The tabs and address row continue under a hidden title bar. An empty
        // unified toolbar centers the native window buttons in the first row.
        titlebarAppearsTransparent = true
        titleVisibility = .hidden
        titlebarSeparatorStyle = .none
        toolbar = NSToolbar()
        toolbarStyle = .unifiedCompact
        center()
    }
}

extension NSWindow {
    /// The middle of the native buttons, from the top of the window. AppKit
    /// places them, so the first row follows and never moves them.
    var buttonCenter: CGFloat {
        guard let button = standardWindowButton(.closeButton), !button.isHidden, let frame = contentView?.superview,
              !styleMask.contains(.fullScreen) else { return 22 }
        let box = button.convert(button.bounds, to: frame)
        let center = frame.isFlipped ? box.midY : frame.bounds.height - box.midY
        return (12...32).contains(center) ? center : 22
    }
}

extension ReaderWindow {
    var compactChrome: Bool { layout.compact }
    var drawerOpen: Bool { layout.drawerOpen }
    /// A wide window can show the tabs again. A narrow one has no room.
    var fitsRail: Bool { layout.root.frame.width >= 640 }

    func prepareWindow() {
        window.delegate = self
        window.prepareChrome()
        // INVARIANT: A private window looks the same in both appearances, and
        // never like an ordinary one.
        if privateMode { window.appearance = NSAppearance(named: .darkAqua) }
    }

    /// Stack trusted rows above a clipped page, beside or below the tabs.
    func assemble(_ rows: [NSView], notice: NSView, viewport: NSView) {
        let root = layout.root
        root.owner = self
        // INVARIANT: Page paint must never cover trusted controls, even during offscreen capture.
        viewport.clipsToBounds = true
        layout.chrome.orientation = .vertical
        layout.chrome.alignment = .width
        layout.chrome.spacing = 0
        rows.forEach(layout.chrome.addArrangedSubview)
        for view in [layout.chrome, notice, rulers, viewport] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        let leading = layout.chrome.leadingAnchor.constraint(equalTo: root.leadingAnchor)
        let pageTop = viewport.topAnchor.constraint(equalTo: notice.bottomAnchor)
        let pageLeading = viewport.leadingAnchor.constraint(equalTo: layout.chrome.leadingAnchor)
        layout.leading = leading
        layout.pageTop = pageTop
        layout.pageLeading = pageLeading
        NSLayoutConstraint.activate([
            leading, pageTop, pageLeading,
            notice.leadingAnchor.constraint(equalTo: layout.chrome.leadingAnchor),
            rulers.leadingAnchor.constraint(equalTo: layout.chrome.leadingAnchor),
            layout.chrome.topAnchor.constraint(equalTo: root.topAnchor),
            notice.topAnchor.constraint(equalTo: layout.chrome.bottomAnchor),
            rulers.topAnchor.constraint(equalTo: notice.bottomAnchor),
            rulers.bottomAnchor.constraint(equalTo: root.bottomAnchor),
            viewport.bottomAnchor.constraint(equalTo: root.bottomAnchor)
        ])
        root.addSubview(matches)
        layout.outside.dismiss = { [weak self] in self?.closeDrawer() }
        layout.outside.isHidden = true
        root.addSubview(layout.outside)
        root.addSubview(rail, positioned: .below, relativeTo: layout.chrome)
        window.contentView = root
        adaptChrome()
        root.layoutSubtreeIfNeeded()
    }

    /// Choose the arrangement for the current size and preference. Every
    /// caller changes one input first, so no arrangement depends on the last.
    func adaptChrome() {
        guard rail.superview != nil else { return }
        let size = layout.root.frame.size
        let compact = !fitsRail || layout.railHidden
        if !compact { layout.drawerOpen = false }
        if compact != layout.compact {
            layout.compact = compact
            // The drawer covers the page. The fixed column comes first in the
            // reading order, before the address and document beside it.
            layout.root.addSubview(rail, positioned: compact ? .above : .below,
                                   relativeTo: compact ? layout.outside : layout.chrome)
        }
        layout.leading?.constant = compact ? 0 : TabRail.width
        let measuring = Rulers.shown && tabCount > 0 && !currentTab.showsStart
        rulers.isHidden = !measuring
        layout.pageTop?.constant = measuring ? Rulers.top : 0
        layout.pageLeading?.constant = measuring ? Rulers.side : 0
        rail.isHidden = compact && !layout.drawerOpen
        rail.frame = NSRect(x: 0, y: 0, width: TabRail.width, height: size.height)
        rail.toggle.isHidden = !compact
        rail.toggle.center = window.buttonCenter
        rail.setAccessibilityModal(layout.drawerOpen)
        layout.outside.isHidden = !layout.drawerOpen
        layout.outside.frame = NSRect(origin: .zero, size: size)
        adaptControls()
    }

    /// Hide or show the column where it fits, otherwise open or close it over the page.
    @objc func toggleRail() {
        guard fitsRail else {
            if layout.drawerOpen { closeDrawer() } else { openDrawer() }
            return
        }
        if layout.drawerOpen { closeDrawer(); return }
        layout.railHidden.toggle()
        adaptChrome()
    }

    @objc func openDrawer() {
        guard layout.compact, !layout.drawerOpen, tabCount > 0 else { return }
        layout.drawerOpen = true
        adaptChrome()
        rail.reveal(currentTab.button)
        window.makeFirstResponder(currentTab.button)
        guard window.isVisible, !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion else { return }
        rail.setFrameOrigin(NSPoint(x: -rail.frame.width, y: 0))
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0.16
            context.timingFunction = CAMediaTimingFunction(name: .easeOut)
            rail.animator().setFrameOrigin(.zero)
        }
    }

    func closeDrawer() {
        guard layout.drawerOpen else { return }
        layout.drawerOpen = false
        adaptChrome()
        if tabCount > 0 { focusContent() }
    }

    // MARK: Full screen

    @objc func window(_ window: NSWindow, willUseFullScreenPresentationOptions options: NSApplication.PresentationOptions)
        -> NSApplication.PresentationOptions {
        // The empty toolbar only positions the window buttons. Without this it
        // becomes a blank strip over the address in full screen.
        [.fullScreen, .autoHideMenuBar, .autoHideToolbar, .autoHideDock]
    }
}

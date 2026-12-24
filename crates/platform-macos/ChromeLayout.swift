import AppKit

/// Paints the browser's own background behind the native window controls,
/// which stay under AppKit's management.
final class ReaderSurface: NSView {
    weak var owner: ReaderWindow?

    override func draw(_ dirtyRect: NSRect) {
        // Offscreen captures omit the NSWindow backdrop behind native controls.
        Tone.bar.setFill()
        dirtyRect.fill()
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        owner?.adaptChrome()
    }
}

/// Dims the page while the compact rail is open. A click returns to it.
private final class Scrim: Plate {
    var dismiss: () -> Void = {}
    override func mouseDown(with event: NSEvent) { dismiss() }
}

@MainActor
final class ChromeLayout {
    static let header: CGFloat = 52
    let root = ReaderSurface()
    let chrome = NSStackView()
    fileprivate let scrim: Plate = Scrim(Tone.fixed(0x0c1c19).withAlphaComponent(0.55))
    fileprivate var leading: NSLayoutConstraint?
    fileprivate(set) var compact = false
    fileprivate(set) var drawerOpen = false
    /// Chosen in this window only. Nothing about the layout reaches disk.
    fileprivate var railHidden = false
}

extension NSWindow {
    /// The frame shared by every Field Notes window.
    func prepareChrome() {
        isReleasedWhenClosed = false
        // AppKit must not merge privacy contexts or restore a previous session.
        tabbingMode = .disallowed
        isRestorable = false
        contentMinSize = NSSize(width: 440, height: 300)
        // The rail and address row continue under a hidden title bar. An empty
        // unified toolbar centers the native window buttons in the first row.
        titlebarAppearsTransparent = true
        titleVisibility = .hidden
        titlebarSeparatorStyle = .none
        toolbar = NSToolbar()
        toolbarStyle = .unified
        center()
    }
}

extension ReaderWindow {
    var compactChrome: Bool { layout.compact }
    var drawerOpen: Bool { layout.drawerOpen }
    /// A wide window can show the rail again. A small one has no room for it.
    var fitsRail: Bool { layout.root.frame.width >= 900 && layout.root.frame.height >= 480 }

    func prepareWindow() {
        window.delegate = self
        window.prepareChrome()
    }

    /// Stack trusted rows above a clipped page, beside or below the rail.
    func assemble(_ rows: [NSView], notice: NSView, viewport: NSView) {
        let root = layout.root
        root.owner = self
        // INVARIANT: Page paint must never cover trusted controls, even during offscreen capture.
        viewport.clipsToBounds = true
        layout.chrome.orientation = .vertical
        layout.chrome.alignment = .width
        layout.chrome.spacing = 0
        rows.forEach(layout.chrome.addArrangedSubview)
        for view in [layout.chrome, notice, viewport] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
            view.leadingAnchor.constraint(equalTo: layout.chrome.leadingAnchor).isActive = true
        }
        let leading = layout.chrome.leadingAnchor.constraint(equalTo: root.leadingAnchor)
        layout.leading = leading
        NSLayoutConstraint.activate([
            leading,
            layout.chrome.topAnchor.constraint(equalTo: root.topAnchor),
            notice.topAnchor.constraint(equalTo: layout.chrome.bottomAnchor),
            viewport.topAnchor.constraint(equalTo: notice.bottomAnchor),
            viewport.bottomAnchor.constraint(equalTo: root.bottomAnchor)
        ])
        (layout.scrim as? Scrim)?.dismiss = { [weak self] in self?.closeDrawer() }
        layout.scrim.isHidden = true
        root.addSubview(layout.scrim)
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
            // The drawer covers the page. The fixed rail comes first in the
            // reading order, before the address and document beside it.
            layout.root.addSubview(rail, positioned: compact ? .above : .below,
                                   relativeTo: compact ? layout.scrim : layout.chrome)
        }
        layout.leading?.constant = compact ? 0 : TabRail.width
        rail.isHidden = compact && !layout.drawerOpen
        rail.frame = NSRect(x: 0, y: 0, width: compact ? TabRail.drawerWidth : TabRail.width, height: size.height)
        rail.toggle.symbol = compact ? "xmark" : "sidebar.left"
        rail.toggle.describe(compact ? "Close Tabs" : "Hide Tabs")
        rail.toggle.toolTip = compact ? "Close Tabs" : "Hide Tabs"
        rail.setAccessibilityModal(layout.drawerOpen)
        layout.scrim.isHidden = !layout.drawerOpen
        layout.scrim.frame = NSRect(origin: .zero, size: size)
        adaptControls()
    }

    /// Hide or show the rail where it fits, otherwise open or close it as a drawer.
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

import AppKit

extension NavigationChecks {
    static func retryControls() async throws {
        let host = ReaderWindow()
        defer { host.window.close() }
        host.window.setContentSize(NSSize(width: 440, height: 530))
        let page = host.page
        for address in [guide, color] {
            page.open(address)
            await page.settle()
        }
        page.nextReply = .certificate
        host.goBack()
        await page.settle()
        try page.expectCounts(3, 2)
        guard host.visibleIssue == "Certificate verification failed.", host.failedDestination == guide,
              host.retryButton == nil, host.location.stringValue == color else {
            throw Failure("Certificate refusal offered an override or changed the current URL")
        }

        page.stopLoading()
        guard try page.snapshot().failedAddress == nil, host.failedDestination == nil else {
            throw Failure("Retained failure after stopping a non-retryable read")
        }
        try page.expectCounts(3, 2)
        page.nextReply = .transport
        host.goBack()
        await page.settle()
        try page.expectCounts(4, 2)
        guard host.visibleIssue == "The connection failed.", host.failedDestination == guide,
              let button = host.retryButton, button.window === host.window,
              !button.isHiddenOrHasHiddenAncestor, button.isEnabled,
              button.bounds.width < 110, host.location.bounds.width >= 145 else {
            throw Failure("No retry for the failed Back")
        }
        try captureRetry(host)
        // A control from an inactive tab must never act on the selected
        // one, even when the two tab-local ticket numbers could coincide.
        host.newTab()
        button.performClick(nil)
        try page.expectCounts(4, 2)
        host.closeTab()
        guard let current = host.retryButton else { throw Failure("Lost retry after tab switch") }
        current.performClick(nil)
        await page.settle()
        try page.expectCounts(5, 3)
        guard host.location.stringValue == guide, host.visibleIssue == nil,
              host.retryButton == nil, host.failedDestination == nil,
              host.forward.isEnabled else { throw Failure("Retry changed history") }
        current.performClick(nil)
        try page.expectCounts(5, 3)
        host.goForward()
        await page.settle()
        guard try page.snapshot().url == color else { throw Failure("Retry lost forward entry") }
        page.open("https://user@invalid.test/path")
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.failedDestination == nil, host.retryButton == nil,
              host.visibleIssue?.contains("user") == false else {
            throw Failure("Refused draft appeared in trusted failure details")
        }
        print("Trusted retry checks passed.")
    }

    private static func captureRetry(_ host: ReaderWindow) throws {
        guard let view = host.window.contentView,
              let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw Failure("Cannot capture retry controls")
        }
        view.cacheDisplay(in: view.bounds, to: bitmap)
        guard let bytes = bitmap.representation(using: .png, properties: [:]) else {
            throw Failure("Invalid retry capture")
        }
        try bytes.write(to: URL(fileURLWithPath: "target/retry.png"), options: .atomic)
    }
}

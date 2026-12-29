import AppKit

extension ReaderSnapshot {
    /// The same committed page with a live load's state in the trusted rows.
    /// Address, title, history and content stay those of the commit.
    func overlaid(pending: String?, failure: LiveFailure?, replaced: Bool = false) -> ReaderSnapshot {
        guard pending != nil || failure != nil || replaced else { return self }
        return ReaderSnapshot(
            generation: generation, replacedDocument: replaced || replacedDocument, url: url, title: title,
            canBack: canBack, canForward: canForward, scroll: scroll, zoom: zoom, focus: focus,
            error: failure?.message ?? error, pending: pending ?? self.pending,
            failedAddress: failure == nil ? failedAddress : failure?.destination,
            retry: failure?.retry ?? retry, scene: scene, canKeepClosed: canKeepClosed)
    }

    static func remote(_ shown: LivePage, _ bundled: ReaderSnapshot?,
                       _ history: (back: Bool, forward: Bool), _ width: Double,
                       _ pending: String?, _ failure: LiveFailure?, _ replaced: Bool) -> ReaderSnapshot {
        return ReaderSnapshot(
            generation: bundled?.generation ?? 0, replacedDocument: replaced, url: shown.address,
            title: shown.title, canBack: history.back, canForward: history.forward,
            scroll: shown.view.css(shown.scroll), zoom: width / shown.view.columns, focus: nil,
            error: failure?.message ?? bundled?.error, pending: pending ?? bundled?.pending,
            failedAddress: failure == nil ? bundled?.failedAddress : failure?.destination,
            retry: failure?.retry ?? bundled?.retry ?? 0,
            scene: .init(height: shown.view.css(shown.height), links: [], items: [], runs: []))
    }
}

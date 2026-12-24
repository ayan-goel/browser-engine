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
}

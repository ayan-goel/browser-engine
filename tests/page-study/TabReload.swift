import AppKit

// The reader keeps the compiled color document's real scene and history.
// Only a checked isolated raster can supply the image for a successful reload.
@MainActor
final class TabReload {
    nonisolated static let color = "fixture://reader/color.html"
    private(set) var pending: ReaderJobHandle?
    private(set) var image: CGImage?
    var drawn: CGImage?
    private var owner: ReaderJobHandle?

    func retirePending() { pending = nil }

    func begin(_ job: ReaderJobHandle) {
        owner = nil
        pending = job
    }

    func finish(_ job: ReaderJobHandle, pixels: Data?, bridge: ReaderBridge) throws -> ReaderSnapshot? {
        // INVARIANT: Rust must still own this exact ticket. Deliver an
        // unprepared job on premature exit to retain the previous commit.
        guard let frame = try bridge.deliver(job) else { return nil }
        guard job === pending, frame.url == Self.color, frame.pending == nil else {
            throw ReaderChecks.Failure("Unexpected reader ticket")
        }
        pending = nil
        if let pixels {
            guard frame.replacedDocument, frame.error == nil,
                  let fresh = ReaderBridge.image(bytes: pixels, width: 1024, height: 1800) else {
                throw ReaderChecks.Failure("Missing signed replacement")
            }
            image = fresh
            owner = job
        } else {
            require(!frame.replacedDocument && frame.error == "Page loading failed.", "wrong exit result")
        }
        return frame
    }

    func interrupted(_ job: ReaderJobHandle, page: ReaderPage) throws -> Bool {
        // Scrolling changes the snapshot generation. A replacement even at
        // the same URL must revoke the old connection's right to report loss.
        guard page.studyReload === self, owner === job, try page.snapshot().pending == nil else {
            return false
        }
        owner = nil
        page.send("renderer-failed")
        return true
    }
}

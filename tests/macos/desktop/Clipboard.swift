import AppKit

// Refuse multiple items, non-text representations and large values. The
// temporary snapshot stays in this process and is never sent to a shell.
@MainActor
struct Clipboard {
    private let board: NSPasteboard
    private let original: Int
    private var entries: [(NSPasteboard.PasteboardType, Data)] = []

    init?(_ board: NSPasteboard) {
        self.board = board
        original = board.changeCount
        let allowed = ["public.utf8-plain-text", "public.utf16-plain-text",
                       "public.utf16-external-plain-text", "NSStringPboardType"]
        guard let items = board.pasteboardItems, items.count <= 1 else { return nil }
        if let item = items.first {
            guard !item.types.isEmpty, item.types.allSatisfy({ allowed.contains($0.rawValue) }) else {
                return nil
            }
            for type in item.types {
                guard let data = item.data(forType: type), data.count <= 1 << 20 else { return nil }
                entries.append((type, data))
            }
        }
        guard unchanged else { return nil }
    }

    var unchanged: Bool { board.changeCount == original }

    func restore(after copy: Int) throws {
        // Another app may have copied since our shortcut. Never replace
        // that newer content, even when it happens to contain the same text.
        guard original != copy, board.changeCount == copy else { return }
        let item = NSPasteboardItem()
        for (type, bytes) in entries {
            guard item.setData(bytes, forType: type) else {
                throw ReaderChecks.Failure("Cannot prepare clipboard restoration")
            }
        }
        guard board.changeCount == copy else { return }
        board.clearContents()
        if !entries.isEmpty, !board.writeObjects([item]) {
            throw ReaderChecks.Failure("Clipboard restoration failed")
        }
    }

    static func rehearse() throws {
        let board = NSPasteboard.withUniqueName()
        defer { board.releaseGlobally() }
        let original = "Original tea 茶\n\n"
        board.clearContents()
        guard board.setString(original, forType: .string), let saved = Clipboard(board) else {
            throw ReaderChecks.Failure("Missing private pasteboard snapshot")
        }
        board.clearContents()
        board.setString("Fixture", forType: .string)
        try saved.restore(after: board.changeCount)
        guard board.string(forType: .string) == original else {
            throw ReaderChecks.Failure("Did not restore private pasteboard")
        }
        board.clearContents()
        board.setString("Fixture", forType: .string)
        let copy = board.changeCount
        board.clearContents()
        board.setString("Newer", forType: .string)
        try saved.restore(after: copy)
        guard board.string(forType: .string) == "Newer" else {
            throw ReaderChecks.Failure("Overwrote a later copy")
        }
        board.clearContents()
        board.setData(Data([0]), forType: .png)
        guard Clipboard(board) == nil else { throw ReaderChecks.Failure("Accepted an image") }
        print("Private clipboard restoration and stale copy checks passed.")
    }
}

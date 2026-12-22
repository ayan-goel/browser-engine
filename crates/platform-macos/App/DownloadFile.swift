import Foundation

struct DownloadFile {
    let staging: URL
    let destination: URL

    static func suggestion(_ value: String) -> String {
        // Page-supplied names must not hide extensions, create paths or select
        // hidden files. The user can always supply a new name in the save panel.
        let name = value.trimmingCharacters(in: .whitespacesAndNewlines)
        let forbidden = CharacterSet.controlCharacters.union(CharacterSet(charactersIn: "/\\:"))
        guard !name.isEmpty, !name.hasPrefix("."), name.utf8.count <= 240,
              name.rangeOfCharacter(from: forbidden) == nil else { return "Download" }
        return name
    }

    init(destination: URL) throws {
        self.destination = destination
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
        staging = folder.appendingPathComponent(destination.lastPathComponent)
    }

    func finish() throws {
        // Move the WebKit file with its metadata intact. If the chosen name is
        // taken while downloading, fail without replacing the existing item.
        try FileManager.default.moveItem(at: staging, to: destination)
        discard()
    }

    func discard() {
        // Only this uniquely allocated scratch directory belongs to the transfer.
        try? FileManager.default.removeItem(at: staging.deletingLastPathComponent())
    }
}

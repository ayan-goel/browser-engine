import Foundation

// The launcher leaves an empty name after the first tab. The
// second tab must be unable to observe it from any guest instance.
final class Marker {
    private var owned: URL?

    func create() -> Bool {
        let home = FileManager.default.homeDirectoryForCurrentUser
        guard home.path.hasSuffix("/Library/Containers/local.browser-engine.launch-study.launcher/Data"),
              let raw = Bundle.main.object(forInfoDictionaryKey: "ClientBuild") as? String,
              let build = UUID(uuidString: raw), owned == nil else { return false }
        let path = home.appendingPathComponent("be-marker-" + build.uuidString)
        do {
            try Data().write(to: path, options: .withoutOverwriting)
            owned = path
            return true
        } catch {
            return false
        }
    }

    func remove() -> Bool {
        guard let path = owned else { return false }
        do {
            try FileManager.default.removeItem(at: path)
            owned = nil
            return true
        } catch {
            return false
        }
    }
}

import AppKit
import UniformTypeIdentifiers

/// INVARIANT: this file holds the only file chooser in the browser, and only
/// a menu command reaches it. Replies from a page carry pixels and numbers.
@MainActor
final class LocalFiles {
    static let shared = LocalFiles()

    private let service = LocalService()
    private(set) var window: LocalWindow?
    private var choosing = false
    /// Checks replace the panel, since only a person can answer the real one.
    var choose: (@escaping (URL?) -> Void) -> Void = LocalFiles.panel
    var present: (NSWindow) -> Void = { $0.makeKeyAndOrderFront(nil) }

    var isAvailable: Bool { LocalService.isPresent && !choosing }

    func open(from sender: Any?) {
        // Require the command in the app's own menu bar. A synthesized action
        // from any other object opens nothing.
        guard let item = sender as? NSMenuItem, item.action == #selector(ReaderApp.openFile(_:)),
              let menu = item.menu, menu.supermenu != nil, menu.supermenu === NSApp.mainMenu,
              isAvailable else { return }
        choosing = true
        choose { [self] url in
            choosing = false
            LocalFiles.forgetPanelFolder()
            guard let url else { return }
            Task { await show(PickedFile(url)) }
        }
    }

    private func show(_ picked: PickedFile) async {
        window?.window.close()
        let shown = LocalWindow(name: picked.name)
        window = shown
        shown.onClose = { [weak self, weak shown] in
            if self?.window === shown { self?.window = nil }
        }
        present(shown.window)
        // A slow volume must not block the shell during the one read.
        let result = await Task.detached { () -> Result<Data, Error> in
            var picked = picked
            return Result { try picked.read() }
        }.value
        guard window === shown else { return }
        switch result {
        case .success(let text): shown.open(text, service: service)
        case .failure(let error):
            shown.refuse((error as? PickedFile.Refusal ?? .unavailable).message)
        }
    }

    private static func panel(_ done: @escaping (URL?) -> Void) {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        // An alias would silently become a different file.
        panel.resolvesAliases = false
        panel.canDownloadUbiquitousContents = false
        panel.allowedContentTypes = [.html]
        panel.message = "Scripts in this file will run without network access or any other file."
        panel.begin { response in
            done(response == .OK && panel.urls.count == 1 ? panel.urls[0] : nil)
        }
    }

    /// AppKit remembers the panel's last folder in this app's preferences.
    private static func forgetPanelFolder() {
        // Look only at this app's own domain. The combined dictionary also
        // lists the person's global settings, which are not ours to touch.
        let defaults = UserDefaults.standard
        guard let name = Bundle.main.bundleIdentifier, let own = defaults.persistentDomain(forName: name)
        else { return }
        for key in own.keys where key.hasPrefix("NSNav") || key.hasPrefix("NSOSPLast") {
            defaults.removeObject(forKey: key)
        }
    }
}

extension ReaderApp: NSMenuItemValidation {
    @MainActor @objc func openFile(_ sender: Any?) { LocalFiles.shared.open(from: sender) }

    @MainActor func validateMenuItem(_ item: NSMenuItem) -> Bool {
        item.action == #selector(openFile(_:)) ? LocalFiles.shared.isAvailable : true
    }
}

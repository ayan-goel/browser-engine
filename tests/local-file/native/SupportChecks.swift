import AppKit

extension LocalFileChecks {
    /// Look for the page's own marker anywhere this app can write.
    func leavesNoTrace() throws {
        let home = URL(fileURLWithPath: NSHomeDirectory())
        let needle = Data(marker.utf8), wide = marker.data(using: .utf16LittleEndian)!
        UserDefaults.standard.synchronize()
        var seen = 0
        let walk = FileManager.default.enumerator(at: home, includingPropertiesForKeys: [.isRegularFileKey])
        while let url = walk?.nextObject() as? URL {
            try require(!url.path.contains(marker), "file name kept")
            guard (try? url.resourceValues(forKeys: [.isRegularFileKey]))?.isRegularFile == true,
                  let data = try? Data(contentsOf: url) else { continue }
            seen += 1
            try require(data.range(of: needle) == nil && data.range(of: wide) == nil, "page text or name kept")
        }
        let own = UserDefaults.standard.persistentDomain(forName: Bundle.main.bundleIdentifier!) ?? [:]
        for (key, value) in own {
            try require(!key.hasPrefix("NSNav") && !"\(value)".contains(marker), "preference kept")
        }
        try require(NSDocumentController.shared.recentDocumentURLs.isEmpty, "recent document kept")
        print("No trace in \(seen) container files")
    }

    func capture(_ name: String) throws {
        guard let view = files.window?.window.contentView,
              let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw CheckFailure("capture")
        }
        view.layoutSubtreeIfNeeded()
        view.cacheDisplay(in: view.bounds, to: bitmap)
        guard let png = bitmap.representation(using: .png, properties: [:]) else { throw CheckFailure("png") }
        print("capture \(name) \(png.base64EncodedString())")
    }

    /// A run can end just before its next operation reaches the pipe. That
    /// once raised an exception that ended the whole browser.
    func closedPipe() async throws {
        guard let pipe = WorkerPipe(document: 1) else { throw CheckFailure("pipe") }
        pipe.close()
        for attempt in 0..<2 {
            do {
                if attempt == 0 { try await pipe.awaitReady() }
                else { _ = try await pipe.exchange(LocalRequest(action: .view), view: .init(), clock: 0) }
                throw CheckFailure("closed pipe accepted work")
            } catch WorkerPipe.Failure.closed {}
        }
    }
}

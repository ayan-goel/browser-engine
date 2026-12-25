import AppKit

extension LocalFileChecks {
    /// Look for the page's own marker anywhere this app can write.
    func leavesNoTrace(_ watch: TraceWatch) throws {
        let found = watch.finish()
        try require(found.isEmpty, "trace during the run: " + found.joined(separator: "; "))
        try TraceScan(marker: marker).requireClean()
        let own = UserDefaults.standard.persistentDomain(forName: Bundle.main.bundleIdentifier!) ?? [:]
        for (key, value) in own {
            try require(!key.hasPrefix("NSNav") && !key.hasPrefix("NSOSP") && !"\(value)".contains(marker),
                        "preference kept")
        }
        try require(NSDocumentController.shared.recentDocumentURLs.isEmpty, "recent document kept")
        // The runner scans again from a new process once this one has gone.
        print("marker \(marker)")
    }

    /// Save what a real panel saves, while it would still be open. The marker
    /// makes the running watch and both later scans prove that none of it
    /// reaches the disk, even for the moment before a removal.
    func plantPanelRecords() {
        let defaults = UserDefaults.standard, folder = "/" + marker
        defaults.set(folder, forKey: "NSNavLastRootDirectory")
        defaults.set(URL(fileURLWithPath: folder), forKey: "NSOSPLastRootDirectory")
        defaults.setValue(folder, forKey: "NSNavLastCurrentDirectory")
        defaults.set(Data(folder.utf8), forKey: "NSOSPLastRootDirectoryBookmark")
    }

    func panelRecords() throws {
        try require(files.isAvailable, "panel filter missing")
        // An interrupted run can leave the synthetic record written below.
        PanelRecords.forget()
        plantPanelRecords()
        let defaults = UserDefaults.standard, name = Bundle.main.bundleIdentifier!
        func kept() -> [String] { (defaults.persistentDomain(forName: name) ?? [:]).keys.sorted() }
        try require(!kept().contains(where: PanelRecords.isRecord), "a panel record was stored")
        // Only panel keys are refused. Another preference must still work.
        defaults.set("kept", forKey: "LocalFileCheck")
        try require(defaults.string(forKey: "LocalFileCheck") == "kept", "ordinary preference refused")
        defaults.removeObject(forKey: "LocalFileCheck")
        // A record from another route or an older build is still removed.
        CFPreferencesSetAppValue("NSNavLastRootDirectory" as CFString, "/synthetic" as CFString, name as CFString)
        try require(kept().contains("NSNavLastRootDirectory"), "second route not exercised")
        PanelRecords.forget()
        try require(!kept().contains(where: PanelRecords.isRecord), "an older panel record was kept")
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

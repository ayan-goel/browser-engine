import AppKit

/// Drive the shipping menu command, service, worker and window.
@MainActor
final class LocalFileChecks {
    let files = LocalFiles.shared
    let marker = "Marker" + UUID().uuidString.prefix(8)
    private var root = FileManager.default.temporaryDirectory
    private var asked = 0
    private var next: URL?

    func run() async throws {
        try prepare()
        defer { try? FileManager.default.removeItem(at: root) }
        let watch = TraceWatch(marker: marker, except: root)
        try await closedPipe()
        try panelRecords()
        try await pickerNeedsTheMenu()
        try await interaction()
        try await timers()
        try await hostilePages()
        try await stopAndRecovery()
        try await replacementAndClose()
        try await appearance()
        try leavesNoTrace(watch)
    }

    /// A broken service seal must turn the whole feature off.
    func staysOff() throws {
        try require(!LocalService.isPresent, "a broken service was accepted")
        installMenu()
        guard let command, let delegate = NSApp.delegate as? ReaderApp else { throw CheckFailure("no menu command") }
        try require(!delegate.validateMenuItem(command), "the command stayed enabled")
        _ = NSApp.sendAction(command.action!, to: nil, from: command)
        try require(asked == 0 && files.window == nil, "a broken service opened a file")
    }

    /// The service itself must refuse a worker that its pin does not name.
    func helperRefused() async throws {
        try prepare()
        defer { try? FileManager.default.removeItem(at: root) }
        try await open("<p>x</p>")
        try await settle("refusal") { if case .failed = $0 { return true } else { return false } }
        try require(files.window?.run?.frame == nil, "a changed helper drew a page")
        try require(visibleReason()?.contains("missing or was changed") == true, "wrong reason")
    }

    /// Report the raw status of a stand-in for the worker.
    func probe() async throws {
        var status: Int32?
        // Hold the service for the whole run. Its callbacks keep no owner.
        let service = LocalService()
        guard await service.start(ended: { status = $0 }) != nil else {
            throw CheckFailure("probe did not start")
        }
        try await until("probe") { status != nil && !service.isRunning }
        try require(status == 44, "probe returned \(status ?? 0)")
    }

    private func prepare() throws {
        guard let path = realpath(root.path, nil) else { throw CheckFailure("container") }
        let temporary = URL(fileURLWithPath: String(cString: path))
        free(path)
        // An interrupted run cannot remove its synthetic pages. Take away
        // only the folders that this check itself names.
        for name in (try? FileManager.default.contentsOfDirectory(atPath: temporary.path)) ?? []
        where (name.hasPrefix("open-") || name.hasPrefix("read-")) && UUID(uuidString: String(name.dropFirst(5))) != nil {
            try? FileManager.default.removeItem(at: temporary.appendingPathComponent(name))
        }
        root = temporary.appendingPathComponent("open-" + UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        installMenu()
        try require(LocalService.isPresent, "service is missing")
    }

    private func installMenu() {
        let reader = ReaderWindow()
        NSApp.mainMenu = reader.menu()
        reader.window.close()
        files.present = { _ in }
        files.choose = { [self] done in
            asked += 1
            plantPanelRecords()
            done(next)
        }
    }

    private var command: NSMenuItem? {
        NSApp.mainMenu?.item(withTitle: "File")?.submenu?.items
            .first { $0.action == #selector(ReaderApp.openFile(_:)) }
    }

    func open(_ source: String, name: String = "page.html") async throws {
        let url = root.appendingPathComponent(name)
        try Data(source.utf8).write(to: url)
        next = url
        guard let command else { throw CheckFailure("no menu command") }
        let before = files.window
        try require(NSApp.sendAction(command.action!, to: nil, from: command), "command had no target")
        try await until("window") { self.files.window != nil && self.files.window !== before }
        try await until("read") { self.files.window?.run != nil }
        // The one read is over. A page must work with its file gone.
        try FileManager.default.removeItem(at: url)
    }

    func until(_ name: String, seconds: Double = 12, _ done: () -> Bool) async throws {
        let end = Date(timeIntervalSinceNow: seconds)
        while !done() {
            guard Date() < end else { throw CheckFailure("timed out waiting for \(name)") }
            try await Task.sleep(nanoseconds: 5_000_000)
        }
    }

    func settle(_ name: String, _ done: @escaping (LocalRun.State) -> Bool) async throws {
        try await until(name) { self.files.window?.run.map { done($0.state) } ?? false }
    }

    func live() async throws {
        try await settle("page") {
            if case .failed(let reason) = $0 { print("Unexpected failure: \(reason)") }
            return $0 == .live
        }
    }

    func click(_ x: CGFloat, _ y: CGFloat) throws {
        guard let window = files.window else { throw CheckFailure("no window") }
        let point = window.surface.convert(NSPoint(x: x, y: y), to: nil)
        guard let event = NSEvent.mouseEvent(
            with: .leftMouseDown, location: point, modifierFlags: [], timestamp: 0,
            windowNumber: window.window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)
        else { throw CheckFailure("event") }
        window.surface.mouseDown(with: event)
    }

    private func press(_ text: String, _ code: UInt16) throws {
        guard let window = files.window, let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
            windowNumber: window.window.windowNumber, context: nil, characters: text,
            charactersIgnoringModifiers: text, isARepeat: false, keyCode: code)
        else { throw CheckFailure("key") }
        window.surface.keyDown(with: event)
    }

    private func pickerNeedsTheMenu() async throws {
        let loose = NSMenuItem(title: "Open File…", action: #selector(ReaderApp.openFile(_:)), keyEquivalent: "")
        for sender in [nil, self, loose, NSButton()] as [Any?] { files.open(from: sender) }
        try require(asked == 0, "chooser opened without the menu")
        next = nil
        guard let command else { throw CheckFailure("no menu command") }
        files.open(from: command)
        try require(asked == 1 && files.window == nil, "cancelled chooser opened a window")
        // Every control and reference a page might use to ask for a file.
        try await open("""
            <body style="margin:0"><input type=file id=f><button id=b>Pick</button>
            <a href="file:///etc/passwd">Go</a><p id=out>clean</p><script>
            for (const name of ['showOpenFilePicker','open','fetch','XMLHttpRequest','navigator'])
                if (name in globalThis) document.getElementById('out').textContent = name;
            const f = document.getElementById('f');
            document.getElementById('b').addEventListener('click', () => {
                f.dispatchEvent(new Event('click', { bubbles: true }));
                f.dispatchEvent(new KeyboardEvent('keydown', { key: 'o', metaKey: true }));
            });</script>
            """)
        try await live()
        for x in stride(from: 4.0, to: 400, by: 24) {
            for y in stride(from: 4.0, to: 60, by: 14) {
                try click(x, y)
                try await until("click") { self.files.window?.run?.frame != nil }
            }
        }
        try press("o", 31)
        try await Task.sleep(nanoseconds: 200_000_000)
        try require(asked == 2, "a page reached the chooser")
        try require(files.window?.run?.state == .live, "page ended")
    }

    private func interaction() async throws {
        try await open("""
            <title>\(marker)</title><style>h1 { font-size:28px; margin:16px 0 } .on { background:#d8f0dc }
            </style><body style="margin:24px"><h1>Reading list</h1><p>\(marker)</p>
            <input id=in size=30> <button id=add>Add</button><p id=count>0 saved</p><div id=list></div>
            <p id=clock>0 s</p><script>
            const id = key => document.getElementById(key);
            let saved = 0, seconds = 0;
            id('add').addEventListener('click', () => {
                const row = document.createElement('p');
                row.textContent = id('in').value;
                row.className = 'on';
                id('list').appendChild(row);
                id('count').textContent = ++saved + ' saved';
            });
            setInterval(() => { id('clock').textContent = ++seconds + ' s'; }, 1000);
            </script>
            """, name: marker + ".html")
        try await live()
        guard let window = files.window, let run = window.run else { throw CheckFailure("no run") }
        try require(window.header.origin.stringValue == "file:// \(marker).html", "origin label")
        let first = run.frame?.pixels
        // The middle of the 22 px field, below the heading and one line.
        try click(60, 117)
        try await until("focus") { run.editing }
        for character in "Café notes" { try press(String(character), 0) }
        try press("\u{7f}", 51)
        try press("s", 1)
        try await until("typing") { run.frame?.pixels != first }
        try await Task.sleep(nanoseconds: 300_000_000)
        let typed = run.frame?.pixels
        // Find the button by looking, as its position depends on font widths.
        for x in stride(from: 260.0, to: 460, by: 20) where run.frame?.pixels == typed || run.editing {
            try click(x, 117)
            try await Task.sleep(nanoseconds: 60_000_000)
        }
        try await until("button") { run.frame?.pixels != typed }
        try require(run.errors == 0, "script errors")
    }

    private func timers() async throws {
        // No input reaches this page, so only its own timer can change it.
        try await open("""
            <p id=out>0</p><script>let n = 0; const id = setInterval(() => {
            document.getElementById('out').textContent = ++n; if (n === 3) clearInterval(id); }, 200);</script>
            """)
        try await live()
        guard let run = files.window?.run else { throw CheckFailure("no run") }
        let start = DispatchTime.now()
        var frames = [run.frame?.pixels]
        try await until("three ticks", seconds: 5) {
            if frames.last != run.frame?.pixels { frames.append(run.frame?.pixels) }
            return frames.count == 4
        }
        // Real time drives the queue. Three ticks cannot arrive at once.
        let spent = Double(DispatchTime.now().uptimeNanoseconds - start.uptimeNanoseconds) / 1e6
        try require(spent >= 350, "timers ran early, in \(spent) ms")
        try await Task.sleep(nanoseconds: 400_000_000)
        try require(run.frame?.pixels == frames.last, "a cleared timer kept running")
    }

    private func hostilePages() async throws {
        for (script, reason) in [
            ("for (;;) {}", "too long"),
            ("const a = 'a'.repeat(8e6); a.indexOf('a'.repeat(4e6) + 'b')", "too long"),
            ("const f = () => 1 + f(); f()", "too deeply"),
            ("new ArrayBuffer(1 << 26)", "memory"),
            ("const again = () => Promise.resolve().then(again); again()", "1,000 jobs"),
            ("for (let i = 0; i < 1001; i++) setTimeout(() => {}, 1)", "1,000 timers"),
        ] {
            try await open("<p>x</p><script>\(script)</script>")
            try await settle(reason) { if case .failed = $0 { return true } else { return false } }
            guard let window = files.window else { throw CheckFailure("no window") }
            try require(visibleReason()?.contains(reason) == true, "\(reason) gave \(visibleReason() ?? "nothing")")
            try require(window.run?.frame == nil && !window.header.again.isHidden && window.header.stop.isHidden,
                        "failure controls")
        }
    }

    private func stopAndRecovery() async throws {
        // The click enters one native search that never polls the VM, so only
        // a kill can end it before the worker's own two seconds.
        try await open("""
            <body style="margin:0"><button id=b>Hang</button><script>
            const a = 'a'.repeat(8e6), b = 'a'.repeat(4e6) + 'b';
            document.getElementById('b').addEventListener('click', () => a.indexOf(b));</script>
            """)
        try await live()
        guard let window = files.window, let run = window.run, let shown = run.frame?.pixels else {
            throw CheckFailure("no page")
        }
        try click(10, 10)
        try await Task.sleep(nanoseconds: 100_000_000)
        let start = DispatchTime.now()
        window.header.stop.performClick(nil)
        try await settle("stop") { $0 == .stopped }
        let spent = Double(DispatchTime.now().uptimeNanoseconds - start.uptimeNanoseconds) / 1e6
        try require(spent < 1000, "stop took \(spent) ms")
        print(String(format: "Stop reaped a hung worker in %.0f ms", spent))
        try require(run.frame?.pixels == shown, "stop changed the page")
        // The file is gone, so recovery can only use the text in memory.
        window.header.again.performClick(nil)
        try require(window.surface.view == run.frame?.view, "fresh run measured the notice")
        try await live()
        try require(run.frame?.pixels == shown, "fresh run differs")
    }

    private func replacementAndClose() async throws {
        try await open("<p>first</p><script>setInterval(() => {}, 5)</script>")
        try await live()
        let old = files.window
        try await open("<p>second</p>")
        try await live()
        try require(old !== files.window && old?.run == nil, "old window kept its page")
        files.window?.window.close()
        try await until("close") { self.files.window == nil }
        // Quick reopening must still leave exactly one live run.
        try await open("<p>third</p>")
        try await live()
        files.window?.window.close()
        try await Task.sleep(nanoseconds: 300_000_000)
    }
}

import AppKit

struct ScriptFailure: Error {
    let description: String
    init(_ reason: String) { description = reason }
}

@MainActor
struct ScriptChecks {
    static let home = "fixture://reader/index.html"
    static let guide = "fixture://reader/guide.html"
    static let color = "fixture://reader/color.html"
    let host = ReaderWindow()
    let stage: ScriptStage

    init(worker: String) {
        stage = ScriptStage(worker: worker)
        host.window.contentView?.layoutSubtreeIfNeeded()
        stage.follow(host.page)
    }

    func run() async throws {
        defer { stage.retire(); host.window.close() }
        let initial = try await lateFrame()
        try await replace("stalled", initial)
        try await replace("busy", initial)
        try await submissions()
        try await closed()
        require(!host.window.isVisible, "test window became visible")
        print("Native script navigation passed.")
    }

    /// Hold a complete frame across a commit that opens the same fixture.
    private func lateFrame() async throws -> Data {
        stage.fixtures = [Self.guide: "event", Self.color: "event"]
        try await visit(Self.guide) { host.page.open("guide.html") }
        try await finish()
        let initial = stage.capture()
        try stage.save("initial")
        require(stage.send(turn: false), "input refused")
        try await finish()
        let changed = stage.capture()
        try stage.save("input")
        require(initial != changed, "input did not change pixels")

        stage.holding = true
        require(stage.send(turn: true), "turn refused")
        try await until("held frame") { !stage.held.isEmpty }
        // The held reply is valid and complete. Commit natively before it.
        stage.holding = false
        let old = stage.held
        try await visit(Self.color) { host.page.open("color.html") }
        try await finish()
        let (commits, refused) = (script_tab_commits(stage.tab), stage.refused)
        require(stage.send(turn: false), "new document busy")
        require(old.count == 1 && stage.held == old, "late frame missing")
        stage.releaseHeld()
        require(stage.refused == refused + 1 && script_tab_commits(stage.tab) == commits,
                "late frame accepted")
        require(stage.capture() == initial, "late frame changed the view")
        try await finish()
        require(stage.capture() == changed, "current frame missing")
        return initial
    }

    /// Navigate the reader while a script callback is on the stack.
    private func replace(_ name: String, _ initial: Data) async throws {
        stage.fixtures = [Self.guide: "event", Self.color: name]
        try await visit(Self.color) { host.refresh() }
        try await finish()
        require(stage.send(turn: false), "input refused")
        try await finish()
        let commits = script_tab_commits(stage.tab)

        // Create the shared field editor once so neither sample includes it.
        if name == "stalled" { _ = try await workload() }
        let quiet = name == "stalled" ? try await workload() : 0
        require(stage.send(turn: true), "turn refused")
        try await until("callback") { stage.phase == 1 }
        if name == "stalled" {
            // The worker cannot answer at all here. Compare the same native
            // actions with and without it, and allow no gap as long as one
            // script task may run.
            let busy = try await workload()
            print(String(format: "main queue gap: %.1f ms idle, %.1f ms during a stall", quiet, busy))
            require(busy < 100, "shell stalled for \(busy) ms")
            require(stage.phase == 1 && script_tab_commits(stage.tab) == commits, "stall ended early")
        }
        let document = script_tab_document(stage.tab)
        let start = DispatchTime.now()
        try await visit(Self.guide) { host.page.open("guide.html") }
        let spent = Double(DispatchTime.now().uptimeNanoseconds - start.uptimeNanoseconds) / 1e6
        print(String(format: "\(name): native commit in %.1f ms", spent))
        require(script_tab_document(stage.tab) == document + 1, "old document kept")
        try await finish()
        require(stage.capture() == initial, "old callback reached the new document")
        require(script_tab_submissions(stage.tab) == 0, "old submission carried over")
        try await visit(Self.color) { host.goBack() }
        try await finish()
    }

    /// Real shell actions, returning the longest main queue gap.
    private func workload() async throws -> Double {
        let pulse = Pulse()
        pulse.start()
        let page = host.page
        for step in 0..<20 {
            page.send("scroll", step % 2 == 0 ? 40 : -40)
            page.send("next")
            host.editAddress()
            guard let editor = host.location.currentEditor() as? NSTextView else {
                throw ScriptFailure("Missing location editor")
            }
            editor.insertText("draft \(step)", replacementRange: editor.selectedRange())
            require(editor.string.hasSuffix("draft \(step)"), "typing lost")
            host.cancelEditing()
            try await Task.sleep(for: .milliseconds(15))
        }
        return pulse.stop()
    }

    private func submissions() async throws {
        stage.fixtures = [Self.color: "forms", Self.guide: "event"]
        try await visit(Self.color) { host.refresh() }
        func submit() async throws {
            try await finish()
            require(stage.send(turn: false), "input refused")
            try await finish()
            require(script_tab_submissions(stage.tab) == 2, "missing explicit submissions")
        }
        func quiet(_ name: String) async throws {
            try await finish()
            require(stage.send(turn: true), "turn refused")
            try await finish()
            require(script_tab_submissions(stage.tab) == 0, "\(name) replayed a submission")
        }
        try await submit()
        try await visit(Self.color) { host.refresh() }
        try await quiet("reload")
        try await submit()
        try await visit(Self.guide) { host.page.open("guide.html") }
        try await finish()
        try await visit(Self.color) { host.goBack() }
        try await quiet("back")
        try await visit(Self.guide) { host.goForward() }
        try await finish()
        try await visit(Self.color) { host.goBack() }
        try await submit()
        // Lose the worker, then recover only through an explicit reload.
        stage.retire()
        require(stage.image == nil && !stage.send(turn: false), "lost worker accepted input")
        try await visit(Self.color) { host.refresh() }
        try await quiet("recovery")
    }

    private func closed() async throws {
        stage.holding = true
        require(stage.send(turn: false), "input refused")
        try await until("held reply") { !stage.held.isEmpty }
        stage.retire()
        host.window.close()
        let refused = stage.refused
        stage.releaseHeld()
        require(stage.refused > refused && stage.image == nil, "closed page changed")
    }

    private func finish() async throws {
        try await until("finished task") { stage.phase == 2 }
    }

    private func until(_ name: String, _ ready: () -> Bool) async throws {
        let deadline = DispatchTime.now() + .seconds(2)
        while !ready() {
            guard DispatchTime.now() < deadline else { throw ScriptFailure("Missing \(name)") }
            try await Task.sleep(for: .milliseconds(1))
        }
    }

    private func visit(_ url: String, _ action: () -> Void) async throws {
        action()
        await waitForDelivery(host.page.lastDelivery)
        let frame = try host.page.snapshot()
        require(frame.url == url && frame.pending == nil && frame.error == nil, "wrong page")
    }

    private func waitForDelivery(_ delivery: DispatchGroup?) async {
        await withCheckedContinuation { done in
            guard let delivery else { done.resume(); return }
            delivery.notify(queue: .main) { done.resume() }
        }
    }
}

func require(_ condition: Bool, _ message: String) {
    guard !condition else { return }
    fputs("Script checks failed: \(message)\n", stderr)
    exit(EXIT_FAILURE)
}

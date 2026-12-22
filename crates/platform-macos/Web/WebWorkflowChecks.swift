import WebKit

@MainActor
enum WebWorkflowChecks {
    static func run() throws {
        let session = WKWebsiteDataStore.nonPersistent()
        let page = try open(store: session)
        defer { page.dispose() }
        let signedIn = try evaluate("""
            document.querySelector('input').value = 'fixture';
            document.forms[0].requestSubmit();
            document.body.dataset.result === 'accepted' && document.cookie.includes('testSession=active')
            """, in: page)
        guard signedIn else { throw WebChecks.Failure("Synthetic form or cookie failed") }
        page.dispose()
        let next = try open(store: session)
        defer { next.dispose() }
        let isolated = try open(store: .nonPersistent())
        defer { isolated.dispose() }
        guard try evaluate("document.cookie.includes('testSession=active')", in: next),
              try evaluate("document.cookie === ''", in: isolated) else {
            throw WebChecks.Failure("WebKit session lost or crossed isolated stores")
        }
        print("Synthetic form, cookie continuity across views and isolated store passed.")
        try audio(next, script: """
            const context = new OfflineAudioContext(1, 800, 8000);
            const source = context.createBufferSource();
            source.buffer = await context.decodeAudioData(data.buffer);
            source.connect(context.destination);
            source.start();
            const output = await context.startRendering();
            return output.length === 800 && output.getChannelData(0).every(x => x === 0)
                ? 'played' : 'incorrect offline samples';
            """)
        print("Web Audio decoded and rendered 800 samples offline.")
    }

    private static func open(store: WKWebsiteDataStore) throws -> WebTab {
        let tab = WebTab(store: store)
        tab.isActive = true
        let url = URL(string: "https://accounts.example.invalid/")!
        // No external scripts, form submissions or connections are permitted.
        // Only the local test page can set the synthetic session marker.
        let html = """
            <meta http-equiv="Content-Security-Policy"
                  content="default-src 'none'; form-action 'none'; script-src 'unsafe-inline'; media-src data:">
            <body><form><input required name="testName"><button>Sign in</button></form>
            <script>
              document.forms[0].addEventListener('submit', event => {
                event.preventDefault();
                if (new FormData(event.target).get('testName') === 'fixture') {
                  document.cookie = 'testSession=active; Path=/; Secure; SameSite=Strict';
                  document.body.dataset.result = 'accepted';
                }
              });
            </script>
            """
        tab.webView.loadSimulatedRequest(URLRequest(url: url), responseHTML: html)
        try WebChecks.wait("form page commit") { tab.url == url && !tab.loading }
        return tab
    }

    private static func evaluate(_ source: String, in tab: WebTab) throws -> Bool {
        var outcome: Result<Bool, Error>?
        tab.webView.evaluateJavaScript(source) { value, error in
            if let error { outcome = .failure(error) }
            else { outcome = .success(value as? Bool == true) }
        }
        try WebChecks.wait("JavaScript evaluation") { outcome != nil }
        guard let outcome else { throw WebChecks.Failure("No JavaScript result") }
        return try outcome.get()
    }

    static func playback() throws {
        let tab = try open(store: .nonPersistent())
        defer { tab.dispose() }
        // WebKit throttles detached documents. Give the fixture its own small
        // visible surface and close it immediately after the end-of-media event.
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 300, height: 160),
                              styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.title = "Browser playback check"
        window.center()
        window.contentView = tab.webView
        tab.webView.frame = NSRect(x: 0, y: 0, width: 300, height: 160)
        window.makeKeyAndOrderFront(nil)
        NSApp.activate()
        window.orderFrontRegardless()
        window.displayIfNeeded()
        defer { window.close() }
        // Allow desktop activation before starting the media clock.
        // A hidden document must still pass the same playback assertion.
        let deadline = Date(timeIntervalSinceNow: 35)
        while !NSApp.isActive || !window.isOnActiveSpace {
            if Date() >= deadline { break }
            if let event = NSApp.nextEvent(matching: .any, until: Date(timeIntervalSinceNow: 0.02),
                                           inMode: .default, dequeue: true) {
                NSApp.sendEvent(event)
            }
            NSApp.updateWindows()
        }
        print("Playback window ordered:", window.isVisible, "active Space:", window.isOnActiveSpace,
              "unoccluded:", window.occlusionState.contains(.visible), "app active:", NSApp.isActive)
        try audio(tab, script: """
            const audio = document.createElement('audio');
            audio.muted = true;
            audio.src = 'data:audio/wav;base64,' + btoa(String.fromCharCode(...data));
            document.body.append(audio);
            return await new Promise(resolve => {
              audio.onended = () => resolve(audio.currentTime > 0 ? 'played' : 'stalled');
              audio.onerror = () => resolve('decode error ' + audio.error?.code);
              audio.play().catch(error => resolve(error.name));
              setTimeout(() => resolve('real-time timeout, ready state ' + audio.readyState
                + ', paused ' + audio.paused + ', time ' + audio.currentTime
                + ', duration ' + audio.duration + ', visibility ' + document.visibilityState), 5000);
            });
            """)
        print("Real-time muted playback reached the end of the generated WAV.")
    }

    private static func audio(_ tab: WebTab, script: String) throws {
        // Generate 100 ms of unsigned 8-bit mono PCM silence at 8 kHz. Both
        // playback paths use the same data without audible system output.
        let htmlAudio = """
            const data = new Uint8Array(844);
            const view = new DataView(data.buffer);
            const label = (offset, text) => data.set(new TextEncoder().encode(text), offset);
            label(0, 'RIFF'); view.setUint32(4, 836, true);
            label(8, 'WAVEfmt '); view.setUint32(16, 16, true);
            view.setUint16(20, 1, true); view.setUint16(22, 1, true);
            view.setUint32(24, 8000, true); view.setUint32(28, 8000, true);
            view.setUint16(32, 1, true); view.setUint16(34, 8, true);
            label(36, 'data'); view.setUint32(40, 800, true); data.fill(128, 44);
            """ + script
        var status: String?
        tab.webView.callAsyncJavaScript(htmlAudio, arguments: [:], in: nil, in: .page) { result in
            switch result {
            case .success(let value): status = value as? String ?? "invalid result"
            case .failure(let error): status = error.localizedDescription
            }
        }
        try WebChecks.wait("audio playback") { status != nil }
        guard status == "played" else { throw WebChecks.Failure("Muted playback failed, " + (status ?? "unknown")) }
    }
}

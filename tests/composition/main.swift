import Foundation

// This driver accepts no external text, paths or URLs. Test diagnostics
// identify only the failed check, never a reply or its data.
@Sendable func expect(_ result: Bool, line: Int = #line) throws {
    if !result { throw Failure(line: line) }
}

struct Failure: Error { let line: Int }

@Sendable func one(_ items: [PageEffect], _ kind: Int, line: Int = #line) throws -> PageEffect {
    let matches = items.filter { $0.record.kind == kind }
    try expect(matches.count == 1, line: line)
    return matches[0]
}

func verify() throws {
    let runtime = try PageDriver(tab: 17, width: 1024, height: 256)
    let session = runtime.session
    #if COMPOSITION_ACCESS
    try runtime.rejectScan()
    var rejectedGap = false
    #endif
    func collect(_ input: [PageEffect]) throws -> [PageEffect] {
        var output = [PageEffect]()
        try runtime.drive(input) { effect in
            #if COMPOSITION_ACCESS
            if !rejectedGap && effect.record.kind == EffectFetch {
                try runtime.rejectGap(before: effect)
                rejectedGap = true
            }
            #endif
            output.append(effect)
        }
        return output
    }
    let base = "https://fixture.test/"
    let first = try collect(session.navigate(base + "old/start#sample"))
    #if COMPOSITION_ACCESS
    try expect(rejectedGap)
    print("Rejected a mismatched scan and a skipped broker operation")
    #endif
    let page = try one(first, EffectCommit)
    try expect(page.text == Data((base + "color.html#sample").utf8))
    try expect(page.title == Data("The color of a pixel".utf8))
    try expect(page.record.content_height > 512 && page.record.offset == 0 && !page.record.can_go_back)
    try expect(first.filter { $0.record.kind == EffectFetch }.count == 5)
    let missing = try one(first, EffectOmit)
    try expect(missing.text == Data("absent.png".utf8) && missing.record.http_status == 404)

    // Compare two windows to independent build output, not to a second
    // read from the same service. Only the test executable has this file.
    guard let file = Bundle.main.url(forResource: "page-3", withExtension: "reply") else {
        throw Failure(line: #line)
    }
    let reference = try Data(contentsOf: file)
    let band = 1024 * 256 * 4
    try expect(reference.count > 36 + 2 * band)
    try expect(page.bytes == reference.subdata(in: 36..<(36 + band)))
    let later = try collect(session.scroll(page.record.document, 256))
    let second = try one(later, EffectShow)
    try expect(second.record.scroll == 256 && second.record.offset == 256)
    try expect(second.bytes == reference.subdata(in: (36 + band)..<(36 + 2 * band)))
    try expect(!later.contains { $0.record.kind == EffectFetch || $0.record.kind == EffectOpen })
    print("Two signed windows matched 2097152 RGBA bytes, final URL, title and one omitted image")

    for (path, reason) in [("wrong-cert", ReasonCertificate), ("status", ReasonStatus),
                           ("transport", ReasonConnection)] {
        let events = try collect(session.navigate(base + path))
        let failure = try one(events, EffectFail)
        try expect(failure.record.reason == reason && !failure.record.can_go_back)
        try expect(!events.contains { $0.record.kind == EffectCommit })
    }
    // Hold a complete broker success outside Rust, then retire its job.
    // A stale callback must not authorize even the first discovery scan.
    let opening = try one(session.navigate(base + "color.html"), EffectOpen)
    let held = try runtime.submit(opening)
    try expect(held.status == 0)
    let cancelled = try collect(session.command(SessionStop))
    let retired = try one(cancelled, EffectCancel)
    try expect(retired.record.document == held.document)
    let refused = try session.broker(held)
    try expect(refused.isEmpty)

    let policy = try collect(session.navigate(base + "csp"))
    let scans = policy.filter { $0.record.mode != 0 }
    try expect(scans.map { $0.record.mode } == [1, 2, 3])
    for item in scans {
        try expect(item.bytes.count >= 45 && item.bytes[40] == 3)
    }
    let next = try one(policy, EffectCommit)
    try expect(next.record.can_go_back && !next.record.can_go_forward)
    let back = try collect(session.command(SessionBack))
    let restored = try one(back, EffectCommit)
    try expect(restored.text == page.text && restored.title == page.title)
    try expect(restored.record.can_go_forward && !restored.record.can_go_back)
    // The page never left memory, so Back asked neither service for it.
    try expect(restored.record.document == page.record.document)
    try expect(!back.contains { $0.record.kind == EffectOpen || $0.record.kind == EffectFetch })
    try expect(restored.record.scroll == 256 && restored.bytes == second.bytes)
    let closed = try collect(session.command(SessionClose))
    // The visible page and the one that Forward could still show both end.
    try expect(closed.count == 2 && closed.allSatisfy { $0.record.kind == EffectCancel })
    print("Signed session preserved failures, rejected a stopped reply, enforced style policy and restored Back")
}

// One fixed word selects the load check in the ordinary builds only.
var loading = false
#if !COMPOSITION_ACCESS
loading = CommandLine.arguments == [CommandLine.arguments[0], "load"]
#endif
guard loading || CommandLine.arguments.count == 1 else { exit(2) }
let concurrent = loading
DispatchQueue.global(qos: .userInitiated).async {
    do {
        #if LOCAL_DEVELOPMENT
        if try callerControl() { exit(0) }
        #endif
        #if !COMPOSITION_ACCESS
        if concurrent {
            try load()
            exit(0)
        }
        #endif
        try verify()
        exit(0)
    } catch let failure as Failure {
        fputs("Page verification failed at check \(failure.line)\n", stderr)
    } catch let failure as PageFailure {
        fputs("Page verification failed during \(failure)\n", stderr)
    } catch {
        fputs("Page verification could not open the fixed reference.\n", stderr)
    }
    exit(1)
}
dispatchMain()

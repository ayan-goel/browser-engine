import AppKit

struct ReaderSnapshot {
    struct Scene {
        let height: Double
        let links: [String]
        let items: [Item]
        let runs: [Run]
    }

    struct Run {
        let text: String
        let bounds: NSRect
        let link: Int?
        var generated = false
        let measure: (Int) -> CGFloat
        var x: Double { bounds.minX }
        var y: Double { bounds.minY }
        var width: Double { bounds.width }
        var height: Double { bounds.height }

        func width(ofPrefix utf16Count: Int) -> CGFloat { measure(max(0, utf16Count)) }
    }

    struct Item {
        struct Paint { let run: Int? }
        let visible: NSRect
        let link: Int?
        let paint: Paint
        let shiftY, stretch: Double

        var projected: NSRect { visible.offsetBy(dx: 0, dy: shiftY) }
    }

    let generation: UInt64
    let replacedDocument: Bool
    let url, title: String
    let canBack, canForward: Bool
    let scroll, zoom: Double
    let focus: Int?
    let error, pending, failedAddress: String?
    let retry: UInt64
    let scene: Scene
    var canKeepClosed: @MainActor (String) -> Bool = { _ in false }
}

private extension ReaderBounds {
    var rect: NSRect { NSRect(x: x, y: y, width: width, height: height) }
}

@MainActor
final class ReaderBridge {
    enum Failure: LocalizedError {
        case unavailable
        var errorDescription: String? { "The offline reader could not produce a frame." }
    }

    let handle = reader_new()

    deinit {
        if let handle { reader_free(handle) }
    }

    func send(_ action: String, _ a: Double, _ b: Double) throws -> ReaderSnapshot {
        guard let handle, let pointer = reader_event(handle, action, a, b) else {
            throw Failure.unavailable
        }
        return try copy(pointer)
    }

    func dispatch() -> ReaderJobHandle? {
        guard let handle, let job = reader_dispatch(handle) else { return nil }
        return ReaderJobHandle(job)
    }

    #if NAVIGATION_PROBE
    func respond(_ reply: FixtureReply, to job: ReaderJobHandle) throws -> (ReaderSnapshot, ReaderJobHandle?)? {
        var next: OpaquePointer?
        guard let handle, let frame = reader_probe_reply(handle, job.pointer, reply.rawValue, &next) else {
            return nil
        }
        let replacement = next.map(ReaderJobHandle.init)
        return (try copy(frame), replacement)
    }
    #endif

    func deliver(_ job: ReaderJobHandle) throws -> ReaderSnapshot? {
        var frame: UnsafePointer<ReaderHeader>?
        guard let handle, reader_deliver(handle, job.pointer, &frame) else { return nil }
        guard let frame else { throw Failure.unavailable }
        return try copy(frame, delivered: true)
    }

    private func copy(_ pointer: UnsafePointer<ReaderHeader>, delivered: Bool = false) throws -> ReaderSnapshot {
        // INVARIANT: Every pointer in the snapshot belongs to this allocation.
        // Copy text and geometry before releasing it, including on error.
        defer { reader_release(pointer) }
        let frame = pointer.pointee
        guard frame.version == 5 else { throw Failure.unavailable }
        let generation = frame.generation
        func index(_ value: Int) -> Int? { value == 0 ? nil : value - 1 }
        let runs = (0..<frame.run_count).map { i in
            let row = frame.rows[i]
            return ReaderSnapshot.Run(
                text: String(cString: row.text), bounds: row.bounds.rect, link: index(row.link),
                generated: row.generated
            ) { [weak self] units in
                guard let handle = self?.handle else { return 0 }
                return reader_prefix(handle, generation, i, units)
            }
        }
        let items = (0..<frame.item_count).map { i in
            let item = frame.items[i]
            return ReaderSnapshot.Item(visible: item.visible.rect, link: index(item.link),
                                       paint: .init(run: index(item.run)),
                                       shiftY: item.shift_y, stretch: item.stretch)
        }
        let links = (0..<frame.link_count).map { String(cString: frame.links[$0]!) }
        return ReaderSnapshot(
            generation: generation, replacedDocument: delivered && frame.error == nil,
            url: String(cString: frame.url), title: String(cString: frame.title),
            canBack: frame.can_back, canForward: frame.can_forward,
            scroll: frame.scroll, zoom: frame.zoom, focus: index(frame.focus),
            error: frame.error.map { String(cString: $0) },
            pending: frame.pending.map { String(cString: $0) },
            failedAddress: frame.failed_address.map { String(cString: $0) }, retry: frame.retry,
            scene: .init(height: frame.height, links: links, items: items, runs: runs),
            canKeepClosed: { [weak self] key in
                guard let handle = self?.handle else { return false }
                var text = key
                return text.withUTF8 { bytes in
                    profile_can_keep_closed(handle, generation,
                        ProfileBytes(data: bytes.baseAddress, length: bytes.count))
                }
            }
        )
    }
}

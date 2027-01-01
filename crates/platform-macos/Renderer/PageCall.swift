import Foundation

enum PageOutcome {
    case accepted, documentFailed, layoutFailed
    case stopped, failed, refused, untrusted, unconfirmed
    case cancelled, timeout, unavailable, invalid
}

struct PageResult {
    let outcome: PageOutcome
    let receipt: PageReceipt?
    let launcher: Int32
    let child: Int32
    let bytes: Data?

    init(_ outcome: PageOutcome, receipt: PageReceipt? = nil, launcher: Int32 = 0,
         child: Int32 = 0, bytes: Data? = nil) {
        self.outcome = outcome
        self.receipt = receipt
        self.launcher = launcher
        self.child = child
        self.bytes = bytes
    }
}

struct PageCall {
    let id: PageOperation
    let mode: UInt32
    let window: PageWindow
    var left: UInt32 = 0

    var limit: Int { page_reply_limit(mode, window) }

    func validate(_ data: Data) -> PageOutcome {
        // Only Rust can release a packet for session delivery. It owns
        // the decoded copy. Preserve the original wire for the coordinator,
        // including typed failures that the session maps to trusted labels.
        let status: Int32 = data.withUnsafeBytes { raw in
            let bytes = raw.bindMemory(to: UInt8.self).baseAddress
            if mode == PageRaster || mode == PageRasterScaled || mode == PageRasterPanned {
                var frame: UnsafePointer<PageFrame>?
                defer { page_frame_free(frame) }
                if mode == PageRasterPanned {
                    return page_panned_read(id, window, left, bytes, raw.count, &frame)
                }
                return page_frame_read(id, window, bytes, raw.count, &frame)
            }
            if mode == PageScripts { return page_script_check(id, bytes, raw.count) }
            var names: UnsafePointer<PageNames>?
            defer { page_names_free(names) }
            return page_names_read(id, mode, bytes, raw.count, &names)
        }
        switch Int(status) {
        case PageAccepted: return .accepted
        case PageDocumentFailed: return .documentFailed
        case PageLayoutFailed: return .layoutFailed
        default: return .invalid
        }
    }
}

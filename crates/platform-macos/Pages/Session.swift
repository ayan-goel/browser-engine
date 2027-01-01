import Foundation

enum PageFailure: Error {
    case session, output, cleanup, deadline, operation, renderer
}

struct PageEffect {
    let record: SessionEffect
    let text: Data
    let title: Data
    let bytes: Data

    init(_ session: UnsafeMutableRawPointer, _ effect: SessionEffect) throws {
        record = effect
        // Copy now. Taking even the next effect retires all borrowed data.
        func copy(_ field: Int, _ length: UInt32, _ limit: Int) throws -> Data {
            guard length <= limit else { throw PageFailure.output }
            guard length != 0 else { return Data() }
            var data = Data(count: Int(length))
            let size = data.withUnsafeMutableBytes { buffer in
                session_copy(session, UInt32(field), buffer.bindMemory(to: UInt8.self).baseAddress, buffer.count)
            }
            guard size == length else { throw PageFailure.output }
            return data
        }
        text = try copy(SessionText, effect.text_length, BrokerLimits.url)
        title = try copy(SessionTitle, effect.title_length, 512)
        let frame = effect.kind == EffectCommit || effect.kind == EffectShow
        bytes = try copy(SessionData, effect.data_length, frame ? 16 << 20 : (14 << 20) + 32)
        if frame {
            let width = Int(effect.width), height = Int(effect.height)
            guard (1...2048).contains(width), (1...2048).contains(height),
                  bytes.count == width * height * 4 else { throw PageFailure.output }
        }
    }
}

// One serial owner calls this bridge. Neither XPC callback may access
// the session pointer, including on cancellation or delayed delivery.
final class PageSession {
    let tab: UInt64
    private let handle: UnsafeMutableRawPointer

    init(tab: UInt64, width: UInt16, height: UInt16, counter: UnsafeMutableRawPointer) throws {
        guard let value = session_new(tab, width, height, counter) else { throw PageFailure.session }
        self.tab = tab
        handle = value
        #if PAGE_SCRIPTS
        guard session_run_scripts(value, true) == SessionAccepted else { throw PageFailure.session }
        #endif
    }

    deinit { session_free(handle) }

    private func take(_ status: Int32) throws -> [PageEffect] {
        guard status == SessionAccepted else { throw PageFailure.session }
        var record = SessionEffect()
        var effects = [PageEffect]()
        while session_next(handle, &record) {
            effects.append(try PageEffect(handle, record))
        }
        return effects
    }

    func navigate(_ address: String) throws -> [PageEffect] {
        let status = Data(address.utf8).withUnsafeBytes {
            session_navigate(handle, $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
        return try take(status)
    }

    func command(_ command: Int, _ value: UInt64 = 0) throws -> [PageEffect] {
        try take(session_command(handle, UInt32(command), value))
    }

    func scroll(_ document: UInt64, _ offset: UInt32, across: Int32 = 0) throws -> [PageEffect] {
        if across == 0 { return try take(session_scroll(handle, document, offset)) }
        return try take(session_pan(handle, document, across, offset))
    }

    // Frame pixels and their density in tenths per CSS pixel.
    func view(_ width: UInt16, _ height: UInt16, _ tenths: UInt8) throws -> [PageEffect] {
        try take(session_view(handle, width, height, tenths))
    }

    // A point in one frame the person can see. Rust resolves any link there.
    func activate(_ document: UInt64, _ operation: UInt64, _ x: UInt16, _ y: UInt16) throws -> [PageEffect] {
        try take(session_activate(handle, document, operation, x, y))
    }

    struct Field {
        let document, operation: UInt64
        let x, y: UInt16
        let origin: String
    }

    func field(_ document: UInt64, _ point: (operation: UInt64, x: UInt16, y: UInt16)) -> Field? {
        // A complete ASCII origin includes scheme, DNS name and optional port.
        // Refuse overflow rather than clipping the destination in the editor.
        var output = Data(count: 280)
        let count = output.withUnsafeMutableBytes {
            session_recipient(handle, document, point.operation, point.x, point.y,
                              $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
        guard count > 0, count <= output.count else { return nil }
        return Field(document: document, operation: point.operation, x: point.x, y: point.y,
                     origin: String(decoding: output.prefix(count), as: UTF8.self))
    }

    func submit(_ field: Field, _ text: String) throws -> [PageEffect] {
        let status = Data(text.utf8).withUnsafeBytes {
            session_search(handle, field.document, field.operation, field.x, field.y,
                           $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
        return try take(status)
    }

    func broker(_ input: BrokerReceipt) throws -> [PageEffect] {
        let status = input.url.withUnsafeBytes { address in
            input.body.withUnsafeBytes { body in
                var receipt = SessionReceipt(document: input.document, operation: input.operation,
                    status: input.status, http_status: input.httpStatus, media: input.media,
                    url: address.bindMemory(to: UInt8.self).baseAddress, url_length: address.count,
                    body: body.bindMemory(to: UInt8.self).baseAddress, body_length: body.count,
                    style_blocks: input.styleBlocks)
                return session_broker(handle, &receipt)
            }
        }
        return try take(status)
    }

    func render(_ record: SessionEffect, _ result: PageResult) throws -> [PageEffect] {
        let status: Int
        switch result.outcome {
        case .accepted, .layoutFailed, .documentFailed: status = RenderComplete
        case .timeout: status = RenderTimeout
        case .unavailable, .untrusted, .unconfirmed: status = RenderUnavailable
        default: status = RenderFailed
        }
        let bytes = result.bytes ?? Data()
        let accepted = bytes.withUnsafeBytes {
            session_render(handle, record.document, record.operation, UInt32(status),
                           $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
        return try take(accepted)
    }
}

import AppKit

struct ReaderSnapshot: Decodable {
    struct Scene: Decodable {
        let height: Double
        let links: [String]
        let items: [Item]
        let runs: [Run]
    }

    struct Run: Decodable {
        let text: String
        let x, y, width, height: Double
        let font: Typeface
        let link: Int?

        var bounds: NSRect { NSRect(x: x, y: y, width: width, height: height) }
    }

    let url, title: String
    let canBack, canForward: Bool
    let scroll, zoom: Double
    let focus: Int?
    let error: String?
    let scene: Scene
}

struct Typeface: Decodable {
    let size: Double
    let bold, italic, mono: Bool

    // Measurement and paint must resolve the same face or fractional advances
    // will drift from the click targets calculated by Rust.
    var font: NSFont {
        let family = mono ? "Menlo" : "Georgia"
        let style = (bold ? "Bold" : "") + (italic ? "Italic" : "")
        let name = style.isEmpty ? family : "\(family)-\(style)"
        return NSFont(name: name, size: size)
            ?? NSFont.systemFont(ofSize: size, weight: bold ? .bold : .regular)
    }
}

private func measure(
    _ text: UnsafePointer<CChar>?, _ size: Double, _ bold: Bool, _ italic: Bool, _ mono: Bool
) -> Double {
    guard let text else { return 0 }
    let font = Typeface(size: size, bold: bold, italic: italic, mono: mono).font
    return (String(cString: text) as NSString).size(withAttributes: [.font: font]).width
}

@MainActor
final class ReaderBridge {
    enum Failure: LocalizedError {
        case unavailable
        var errorDescription: String? { "The offline reader could not produce a frame." }
    }

    private let handle = reader_new()

    deinit {
        if let handle { reader_free(handle) }
    }

    func send(_ action: String, _ a: Double, _ b: Double) throws -> ReaderSnapshot {
        guard let handle, let pointer = reader_event(handle, action, a, b, measure) else {
            throw Failure.unavailable
        }
        // INVARIANT: Rust owns the allocation, including when decoding fails.
        // Copy the bytes before leaving this synchronous call.
        defer { reader_release(pointer) }
        let bytes = Data(bytes: pointer, count: strlen(pointer))
        return try JSONDecoder().decode(ReaderSnapshot.self, from: bytes)
    }
}

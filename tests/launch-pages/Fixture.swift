import Foundation

// Only these compiled fixtures reach the signed driver. Encode every field
// independently of the service to catch header offsets and stale identity.
extension Data {
    mutating func field<T: FixedWidthInteger>(_ number: T) {
        Swift.withUnsafeBytes(of: number.littleEndian) { append(contentsOf: $0) }
    }
}

extension PageCall {
    init(_ sequence: UInt64, mode: UInt32 = 3, document: UInt64 = 7,
         height: UInt16 = 32, offset: UInt32 = 0) {
        self.init(id: PageOperation(tab: 2, document: document, operation: sequence),
                  mode: mode, window: PageWindow(width: 32, height: height, offset: offset))
    }

    func fixture(_ html: String = "<title>Local</title><body style='height:600px'>Page",
                 blocks: UInt8 = 0, padding: Int? = nil) -> Data {
        var data = Data([66, 69, 4, UInt8(mode)])
        data.field(id.tab)
        data.field(id.document)
        data.field(id.operation)
        data.field(UInt32(0))
        data.field(window.width)
        data.field(window.height)
        data.field(window.offset)
        data.append(blocks)
        data.field(UInt32(html.utf8.count))
        data.append(contentsOf: html.utf8)
        if let padding {
            // One unused image record fills the packet to the target size.
            let count = padding - data.count - 8
            data.append(2)
            data.field(UInt16(1))
            data.field(UInt32(count))
            data.append(120)
            data.append(Data(repeating: 0, count: count))
        }
        let size = UInt32(data.count - 32)
        Swift.withUnsafeBytes(of: size.littleEndian) { data.replaceSubrange(28..<32, with: $0) }
        return data
    }
}

func require(_ condition: Bool, _ reason: String = "Unexpected receipt", line: Int = #line) {
    if !condition {
        fputs("\(reason) at line \(line)\n", stderr)
        exit(1)
    }
}

import Foundation

func require(_ ok: Bool) {
    if !ok { exit(1) }
}

func testPipes() {
    let limit = 1 << 20
    for count in [1, 4095, 4096, 4097, limit - 1, limit] {
        let bytes = Data(repeating: 0x32, count: count)
        let reader = MessagePipe.send(bytes)
        require(MessagePipe.read(reader, count: count, limit: limit) == bytes)
    }
    // A size check must precede even the first read from the open writer.
    let pipe = Pipe()
    let input = pipe.fileHandleForReading
    require(MessagePipe.read(input, count: -1, limit: limit) == nil)
    require(MessagePipe.read(input, count: limit + 1, limit: limit) == nil)
    require(MessagePipe.read(input, count: Int.max, limit: limit) == nil)
    require(MessagePipe.read(nil, count: 0, limit: limit) == Data())
    require(MessagePipe.read(nil, count: 1, limit: limit) == nil)
    require(MessagePipe.read(input, count: 0, limit: limit) == nil)
    require(MessagePipe.read(pipe.fileHandleForWriting, count: 1, limit: limit) == nil)
    require(MessagePipe.read(FileHandle.nullDevice, count: 1, limit: limit) == nil)
    for n in [1, 3] {
        let data = Data(repeating: 0, count: n)
        require(MessagePipe.read(MessagePipe.send(data), count: 2, limit: limit) == nil)
    }
    require(MessagePipe.read(input, count: 1, limit: limit, deadline: MessagePipe.now) == nil)
    print("Bounded pipe checks passed")
}

testPipes()

func testBroker() {
    let deadline = MessagePipe.now + 5_000_000_000
    func read(_ status: Status, _ url: Int, _ body: Int, _ source: FileHandle? = nil) -> (Data, Data)? {
        BrokerPayload.read(status.rawValue, url, body, source, deadline)
    }
    let fixture = Data(repeating: 0x71, count: 64) + Data(repeating: 0x37, count: 2048)
    let result = read(.html, 64, 2048, MessagePipe.send(fixture))
    require(result?.0 == fixture.prefix(64) && result?.1 == fixture.suffix(2048))
    require(read(.missing, 0, 0) != nil && read(.html, 0, 0) == nil)
    require(read(.missing, 0, 0, Pipe().fileHandleForReading) == nil)
    for (url, body) in [(65, 2047), (63, 2049), (-1, 0), (0, -1), (Int.max, Int.max)] {
        require(read(.css, url, body) == nil)
    }
    require(read(.png, 5, 5, MessagePipe.send(Data(count: 9))) == nil)
    require(read(.png, 5, 5, MessagePipe.send(Data(count: 11))) == nil)
    print("Broker reply checks passed")
}

testBroker()

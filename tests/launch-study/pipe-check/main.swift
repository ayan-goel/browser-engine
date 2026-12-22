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

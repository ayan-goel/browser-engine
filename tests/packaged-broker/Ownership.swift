import Darwin
import Foundation

// A failed status cannot tell us whether the reader copied and then
// discarded a stale packet. Check the pipe itself after each refusal.
func checkReplyOwnership() {
    func call() -> BrokerCall {
        BrokerCall(11, 27, 1, 0, BrokerPipe.now + 5_000_000_000) { _ in
            require(false, "unexpected direct completion")
        }
    }

    func packet() -> Pipe {
        let pipe = Pipe()
        pipe.fileHandleForWriting.write(Data([65, 66]))
        do {
            try pipe.fileHandleForWriting.close()
        } catch {
            require(false, "fixture writer close")
        }
        return pipe
    }

    func untouched(_ pipe: Pipe) {
        let input = pipe.fileHandleForReading
        let flags = fcntl(input.fileDescriptor, F_GETFL)
        require(flags >= 0 && flags & O_NONBLOCK == 0, "unexpected descriptor configuration")
        require(input.readDataToEndOfFile() == Data([65, 66]), "stale packet consumed")
    }

    let retired = call()
    retired.retire()
    let stale = packet()
    require(retired.receive(11, 27, 1, 0, 0, 1, 0, 1, 1, stale.fileHandleForReading) == nil,
            "retired callback")
    untouched(stale)

    let foreign = packet()
    let mismatch = call().receive(11, 28, 1, 0, 0, 1, 0, 1, 1, foreign.fileHandleForReading)
    require(mismatch?.status == 10, "foreign document")
    untouched(foreign)

    // The same logical identifiers on a fresh owner must still succeed.
    let active = call()
    let good = packet()
    let receipt = active.receive(11, 27, 1, 0, 0, 1, 0, 1, 1, good.fileHandleForReading)
    require(receipt?.status == 0 && receipt?.url == Data([65]) && receipt?.body == Data([66]),
            "fresh packet")
    let duplicate = packet()
    require(active.receive(11, 27, 1, 0, 0, 1, 0, 1, 1, duplicate.fileHandleForReading) == nil,
            "second callback")
    untouched(duplicate)

    let cancelled = packet()
    let bytes = BrokerPipe.read(cancelled.fileHandleForReading, count: 2, limit: 2,
                                deadline: BrokerPipe.now + 1_000_000_000, live: { false })
    require(bytes == nil, "inactive reader")
    untouched(cancelled)
}

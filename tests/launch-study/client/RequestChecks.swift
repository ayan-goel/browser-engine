import Foundation

// Only the pre-dispatch checks return this reserved non-PID. A failed
// child, missing pin or generic transport error must never pass a control.
private func expectRefusal(_ proxy: StudyClient, _ id: UInt64, _ packet: Data, _ error: Int32) {
    let refused = DispatchSemaphore(value: 0)
    let deadline = Series.now + 5_000_000_000
    proxy.render(id, packet: packet) { frame, pid, code, child in
        require(frame.isEmpty && pid == Series.packetRefusal && code == UInt64(error) && child == 0,
                "wrong packet refusal at \(id), expected \(error)")
        refused.signal()
    }
    waitForReply(refused, until: deadline, "missing packet refusal at \(id)")
}

func checkRefusedRow(_ proxy: StudyClient, _ id: UInt64) {
    let refused = DispatchSemaphore(value: 0)
    let deadline = Series.now + 5_000_000_000
    proxy.measure(id) { frame, pid, spawn, child in
        require(pid == 0 && frame.isEmpty && spawn == 0 && child == 0,
                "unexpected numbered launch at \(id)")
        refused.signal()
    }
    waitForReply(refused, until: deadline, "missing refusal at \(id)")
}

func checkRequests(_ proxy: StudyClient, before id: UInt64) throws {
    if id == Series.atLimit {
        // Even an in-order first-tab row cannot select the packet method.
        expectRefusal(proxy, id, try pagePacket(1), EINVAL)
    }
    guard let step = Series.page(id) else { return }
    checkRefusedRow(proxy, id)

    let packet = try pagePacket(step.sequence)
    if step.sequence == 1 {
        expectRefusal(proxy, id + 1, try pagePacket(2), EINVAL)
        expectRefusal(proxy, id, packet.prefix(31), EMSGSIZE)
        expectRefusal(proxy, id, Data(count: Series.maxRequest + 1), EMSGSIZE)
        // A correct advertised length cannot establish that the stream was
        // complete. Require a refusal before the child sees any bytes.
        for data in [Data(), packet.dropLast(), packet + Data([0])] {
            let refused = DispatchSemaphore(value: 0)
            let deadline = Series.now + 5_000_000_000
            proxy.remote.render(id, source: MessagePipe.send(data), count: packet.count) {
                source, count, pid, code, child in
                require(source == nil && count == 0 && pid == Series.packetRefusal
                        && code == UInt64(EBADMSG) && child == 0, "invalid pipe admitted")
                refused.signal()
            }
            waitForReply(refused, until: deadline, "missing stream refusal")
        }
    }
    // Mutate the role, each operation ID and the body separately. Each
    // refusal must leave the row available for the timed valid operation.
    for offset in [3, 4, 12, 20, packet.count - 1] {
        var wrong = packet
        wrong[offset] ^= 1
        expectRefusal(proxy, id, wrong, EBADMSG)
    }
}

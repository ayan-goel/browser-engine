
// Compiled in the same file as the private driver only in this test.
// Both checks use its pinned connections, serial owner and real document.
extension PageDriver {
    func rejectScan() throws {
        let opening = try one(session.navigate("https://fixture.test/color.html"), EffectOpen)
        let receipt = try submit(opening)
        try expect(receipt.status == BrokerLoaded)
        let scan = try one(session.broker(receipt), EffectScan)
        let step = scan.record
        // Change only the envelope tab. A client-side rejection would
        // have neither the service receipt nor a launcher PID.
        let id = PageOperation(tab: session.tab + 1, document: step.document, operation: step.operation)
        let call = PageCall(id: id, mode: UInt32(step.mode),
                            window: PageWindow(width: step.width, height: step.height, offset: step.offset))
        let result = renderer.render(call, packet: scan.bytes)
        try expect(result.outcome == .refused && result.receipt == .refused)
        try expect(result.launcher > 0 && result.child == 0 && result.bytes == nil)
        let terminal = try session.render(step, result)
        try expect(terminal.map { Int($0.record.kind) } == [EffectCancel, EffectFail])
        try expect(terminal[1].record.reason == ReasonRenderer)
        for effect in terminal {
            try expect(effect.record.document == step.document && effect.bytes.isEmpty)
            try expect(!effect.record.can_go_back && !effect.record.can_go_forward)
        }
        // Require checked release before the next navigation can recover.
        try drive(terminal) { _ in }
    }

    func rejectGap(before fetch: PageEffect) throws {
        let step = fetch.record
        try expect(step.kind == EffectFetch && step.operation == 2)
        let deadline = BrokerPipe.now + BrokerLimits.exchange
        let done = DispatchSemaphore(value: 0)
        var answer: BrokerReceipt?
        // The client allows operation 3. Only the owner knows 2 is due.
        // The ordinary fetch immediately afterwards must still succeed.
        broker.submit(tab: session.tab, document: step.document, operation: 3,
                      role: step.role, text: fetch.text, until: deadline) {
            answer = $0
            done.signal()
        }
        try awaitResult(done, deadline)
        guard let answer else { throw Failure(line: #line) }
        try expect(answer.document == step.document && answer.operation == 3)
        try expect(answer.status == BrokerLost && answer.httpStatus == 0 && answer.media == 0)
        try expect(answer.styleBlocks == 0 && answer.url.isEmpty && answer.body.isEmpty)
        try expect(try session.broker(answer).isEmpty)
    }
}

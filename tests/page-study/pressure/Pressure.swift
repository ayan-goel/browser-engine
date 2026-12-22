import Foundation
import Darwin

enum Pressure {
    static func run(_ connection: NSXPCConnection, _ proxy: StudyClient,
                    _ launcher: Int32, _ deadline: UInt64) throws {
        let page = try PageDriver(until: deadline)
        var ids = Set([getpid(), launcher, page.pid])
        require(ids.count == 3, "shared owner")

        func render(_ sequence: UInt64) throws -> Int32 {
            let id = Series.atLimit + sequence
            let packet = page.packet(sequence, until: deadline)
            let expected = try pagePacket(sequence)
            require(packet == expected, "wrong signed packet")
            let ready = DispatchSemaphore(value: 0)
            var result: (Data, Int32)?
            proxy.render(id, packet: packet) { frame, pid, _, _ in
                result = (frame, pid)
                ready.signal()
            }
            waitForReply(ready, until: deadline, "pressure render timeout")
            guard let (frame, pid) = result, pid > 0, ids.insert(pid).inserted,
                  connection.processIdentifier == launcher, Series.accepts(frame, for: id) else {
                throw ReaderChecks.Failure("Invalid pressure frame or owner")
            }
            page.accept(sequence, frame, launcher: proxy.remote, until: deadline)
            return pid
        }

        let first = try render(1)
        page.report.expectRefusal(until: deadline, request: proxy.remote.stopScans)
        let second = try render(2)
        page.reachBarrier(until: deadline)
        print("ready", getpid(), launcher, page.pid, first, second)
        fflush(stdout)
        let cancel = try waitForRelease(until: deadline)
        let raster: Int32
        if cancel {
            page.cancelRead(proxy.remote, until: deadline)
            raster = 0
        } else {
            raster = try render(3)
            let copy = try page.presentation()
            require(copy.address == "https://fixture.test/color.html", "wrong pressure URL")
            // Measure the real Swift copy while it is live. No window,
            // profile or graphics capture belongs to the paired test.
            withExtendedLifetime(copy) { page.report.finish() }
        }
        require(connection.processIdentifier == launcher && Series.now < deadline,
                "pressure deadline or launcher change")
        let totals = page.report.totals
        let traffic = page.report.traffic
        print(cancel ? "cancelled" : "complete", raster, totals.cpu.total,
              totals.rss.total, totals.heap.total, traffic.bulk.total, traffic.buffers.total)
        fflush(stdout)
    }

    private static func waitForRelease(until deadline: UInt64) throws -> Bool {
        // The private driver writes exactly one byte, then EOF. No path,
        // request bytes, process identifiers or replacement deadlines enter.
        guard let release = MessagePipe.read(.standardInput, count: 1, limit: 1, deadline: deadline),
              release == Data("C".utf8) || release == Data("F".utf8) else {
            throw ReaderChecks.Failure("Bad barrier release")
        }
        return release == Data("C".utf8)
    }
}

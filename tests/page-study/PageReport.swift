import Foundation

final class PageReport {
    let host = PageMeter()
    var traffic = PageTraffic()
    private(set) var totals = PageTotals()

    func expectRefusal(until deadline: UInt64, request: (@escaping PageUsageReply) -> Void) {
        let ready = DispatchSemaphore(value: 0)
        request { cpu, rss, heap, childCPU, childRSS in
            require((cpu, rss, heap, childCPU, childRSS) == (0, 0, 0, 0, 0),
                    "early or repeated resource report")
            ready.signal()
        }
        waitForReply(ready, until: deadline, "missing resource refusal")
    }

    func collect(_ name: String, until deadline: UInt64,
                 request: (@escaping PageUsageReply) -> Void) {
        let ready = DispatchSemaphore(value: 0)
        var result: (Int, Int, Int, Int, Int)?
        request { cpu, rss, heap, childCPU, childRSS in
            result = (cpu, rss, heap, childCPU, childRSS)
            ready.signal()
        }
        // Keep service resource checks inside the last row's original deadline.
        waitForReply(ready, until: deadline, "missing \(name) resource report")
        guard let (cpu, rss, heap, childCPU, childRSS) = result else {
            require(false, "missing \(name) usage")
            return
        }
        fputs("\(name) cpu_us=\(cpu) rss_B=\(rss) heap_B=\(heap) " +
              "child_cpu_us=\(childCPU) child_rss_B=\(childRSS)\n", stderr)
        require(totals.record(cpu: cpu, rss: rss, heap: heap) &&
                totals.child(cpu: childCPU, rss: childRSS), "invalid or excessive \(name) usage")
    }

    func finish() {
        require(traffic.matchesFixture, "unexpected page byte counts")
        finishReadings()
    }

    #if PAGE_PRESSURE
    func finishCancellation() {
        // Six deliveries and two scans remain chargeable after retirement.
        // ADR 077 subtracts only the final raster traffic and pixel copies.
        require(traffic.bulk.total == 17_238 && traffic.buffers.total == 33_185,
                "wrong cancelled traffic")
        finishReadings()
    }
    #endif

    private func finishReadings() {
        guard let sample = host.reading() else {
            require(false, "missing host usage")
            return
        }
        fputs("Host cpu_us=\(sample.cpu) rss_B=\(sample.rss) heap_B=\(sample.heap)\n", stderr)
        require(totals.record(cpu: sample.cpu, rss: sample.rss, heap: sample.heap),
                "page resource limit exceeded")
        fputs("Page cpu_us=\(totals.cpu.total) rss_B=\(totals.rss.total) heap_B=\(totals.heap.total) " +
              "bulk_B=\(traffic.bulk.total) buffers_B=\(traffic.buffers.total)\n", stderr)
    }
}

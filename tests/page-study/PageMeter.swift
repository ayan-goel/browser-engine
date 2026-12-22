import Foundation
import Darwin

// Only the combined study exposes these five scalars. XPC services
// are outside the host's wait tree, so the host cannot reap their tools.
typealias PageUsageReply = (Int, Int, Int, Int, Int) -> Void

struct ProcessUsage {
    let cpu: Int
    let rss: Int

    static func read(_ who: Int32) -> ProcessUsage? {
        var usage = rusage()
        guard getrusage(who, &usage) == 0, usage.ru_maxrss > 0 else { return nil }
        let seconds = usage.ru_utime.tv_sec + usage.ru_stime.tv_sec
        let micros = Int(usage.ru_utime.tv_usec) + Int(usage.ru_stime.tv_usec)
        return ProcessUsage(cpu: seconds * 1_000_000 + micros, rss: usage.ru_maxrss)
    }
}

final class PageMeter {
    private let baseline: Int?
    private var heap: Int? = 0

    init(fromLaunch: Bool = false) {
        baseline = fromLaunch ? 0 : ProcessUsage.read(RUSAGE_SELF)?.cpu
    }

    func sampleHeap() {
        // Darwin can report zero for max_size_in_use. Retain the largest
        // live all-zone reading at our checkpoints and fail on a missing one.
        var stats = malloc_statistics_t()
        malloc_zone_statistics(nil, &stats)
        guard let heap, stats.size_in_use > 0 else {
            self.heap = nil
            return
        }
        self.heap = max(heap, stats.size_in_use)
    }

    func reading() -> (cpu: Int, rss: Int, heap: Int)? {
        sampleHeap()
        guard let baseline, let heap, let current = ProcessUsage.read(RUSAGE_SELF),
              current.cpu > baseline else { return nil }
        return (current.cpu - baseline, current.rss, heap)
    }

    func send(_ child: ProcessUsage?, reply: PageUsageReply) {
        guard let parent = reading(), let child else {
            reply(0, 0, 0, 0, 0)
            return
        }
        reply(parent.cpu, parent.rss, parent.heap, child.cpu, child.rss)
    }
}

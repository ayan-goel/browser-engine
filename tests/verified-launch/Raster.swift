import Foundation

struct RasterCase {
    let name: String
    var tool = "Raster"
    var rule = Rule.sealed
    var disturbance = Disturbance.none
    var operation: UInt64 = 40
    var wait: UInt64 = 5_000_000_000
    var stop = false
}

// The kernel stops a spinning worker after ten CPU seconds. A shorter wait
// would end it first and prove only the deadline.
let longest = PageChannel.duration

let folder = Bundle.main.executableURL!.deletingLastPathComponent()
private let window = PageWindow(width: 320, height: 240, offset: 0)
private let html = "<title>Local</title><body style='margin:0;background:#112233;height:600px'>" +
    "<a href=guide.html style='display:block;background:#174e56;width:64px;height:32px'>Guide</a>"

struct RasterResult {
    let receipt: Int32
    let pid: pid_t
    let bytes: Data?
    let sent: Bool
}

// Every byte passes the production C owner and the Rust reply validator.
func render(_ trial: RasterCase, _ check: Confirmation, lease: Pipe = Pipe(),
            sent: @escaping (pid_t) -> Void = { _ in }) -> RasterResult {
    let id = PageOperation(tab: 1, document: 40, operation: trial.operation)
    let call = PageCall(id: id, mode: 3, window: window)
    let packet = call.fixture(html)
    let job = RenderJob(tab: 1, document: 40, request: trial.operation, mode: 3)
    var delivered = false
    let run = packet.withUnsafeBytes { raw in
        page_launch_confirmed(folder.appendingPathComponent(trial.tool).path, job,
                              raw.bindMemory(to: UInt8.self).baseAddress, packet.count,
                              MessagePipe.now + trial.wait, lease.fileHandleForReading.fileDescriptor, {
            delivered = true
            sent(check.pid)
        }, { check.check($0) })
    }
    guard !run.pending else { fatal("pending worker") }
    var bytes: Data?
    if let body = run.bytes {
        let reply = Data(bytesNoCopy: body, count: run.count, deallocator: .free)
        guard call.validate(reply) == .accepted else { fatal("invalid frame") }
        bytes = reply
    }
    return RasterResult(receipt: run.receipt, pid: run.pid, bytes: bytes, sent: delivered)
}

private func ignoresTerm(_ pid: pid_t) -> Bool {
    var info = kinfo_proc()
    var size = MemoryLayout<kinfo_proc>.stride
    var name = [CTL_KERN, KERN_PROC, KERN_PROC_PID, pid]
    return sysctl(&name, 4, &info, &size, nil, 0) == 0 && size > 0 &&
        info.kp_proc.p_sigignore & (1 << UInt32(SIGTERM - 1)) != 0
}

func resists(_ pid: pid_t) -> Bool {
    // Wait for the kernel's own record, not a guessed delay. The worker
    // changes it only after it has rendered the page.
    let end = MessagePipe.now + 3_000_000_000
    while !ignoresTerm(pid) {
        guard MessagePipe.now < end else { fatal("the worker never became busy") }
        usleep(5000)
    }
    kill(pid, SIGTERM)
    // Only a process still running after the grace shows resistance.
    usleep(300_000)
    var info = siginfo_t()
    return waitid(P_PID, id_t(pid), &info, WEXITED | WNOHANG | WNOWAIT) == 0 && info.si_pid == 0
}

let rasterCases = [
    RasterCase(name: "complete"),
    RasterCase(name: "wrong-hash", tool: "OtherRaster"),
    RasterCase(name: "wrong-identifier", tool: "MisnamedRaster", rule: .misnamed),
    RasterCase(name: "wrong-team", tool: "LooseRaster", rule: .looseTeam),
    RasterCase(name: "adhoc-control", tool: "LooseRaster", rule: .loose),
    RasterCase(name: "foreign-team", rule: .foreign),
    RasterCase(name: "gone", disturbance: .kill),
    RasterCase(name: "early-resume", disturbance: .resume),
    // Another build of this role waits for input, so it is still running
    // and unapproved when the check reaches it.
    RasterCase(name: "swapped-resume", tool: "FaultyRaster", disturbance: .resume),
    RasterCase(name: "left-while-held", disturbance: .leave),
    RasterCase(name: "late-while-held", disturbance: .linger, wait: 200_000_000),
    RasterCase(name: "early-exit", tool: "FaultyRaster", rule: .faults, operation: 41),
    RasterCase(name: "stale", tool: "FaultyRaster", rule: .faults, operation: 42),
    RasterCase(name: "resist", tool: "FaultyRaster", rule: .faults, operation: 43, stop: true),
    RasterCase(name: "cpu", tool: "FaultyRaster", rule: .faults, operation: 43, wait: longest),
    RasterCase(name: "memory", tool: "FaultyRaster", rule: .faults, operation: 44),
    RasterCase(name: "fork", tool: "FaultyRaster", rule: .faults, operation: 45),
    RasterCase(name: "exec", tool: "FaultyRaster", rule: .faults, operation: 46),
    RasterCase(name: "recovered"),
]

func runRasterCases() {
    for trial in rasterCases {
        let lease = Pipe()
        let leave = { try! lease.fileHandleForWriting.close() }
        let check = Confirmation(trial.rule.text(.raster), trial.disturbance, leave: leave)
        let result = render(trial, check, lease: lease) { pid in
            guard trial.stop else { return }
            guard resists(pid) else { fatal("SIGTERM ended the worker") }
            leave()
        }
        withExtendedLifetime(lease) {}
        // Every ending must have consumed this worker's own wait.
        let gone = waitpid(check.pid, nil, WNOHANG) == -1 && errno == ECHILD
        say("raster \(trial.name) \(check.status) \(result.receipt) \(result.pid == check.pid) " +
            "\(result.sent) \(result.bytes != nil) \(gone)")
    }
}

// The same check of the file that both services make before a launch.
func checkFile(_ role: Role) {
    let tool = folder.appendingPathComponent(role.rawValue)
    guard Identity.verify(tool, against: Rule.sealed.text(role)) == errSecSuccess else {
        fatal("static check")
    }
    turn("checked")
}

func swapRaster() {
    checkFile(.raster)
    let check = Confirmation(Rule.sealed.text(.raster), .announce)
    let result = render(RasterCase(name: "swap"), check)
    say("raster swap \(check.status) \(result.receipt) \(result.sent) \(result.bytes != nil)")
}

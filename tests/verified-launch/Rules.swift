import Foundation
import Security

// The production check with a chosen rule, and one disturbance before it.
// The study changes nothing between the owner and its confirmed child.
enum Disturbance: Int32 {
    case none, kill, resume, linger, leave, block, abandon, announce
}

enum Rule: Int32 {
    case sealed, faults, misnamed, looseTeam, loose, foreign, probe

    func text(_ role: Role) -> String {
        let key: String
        switch self {
        case .sealed, .foreign: key = role.rawValue
        case .faults: key = "Faulty" + role.rawValue
        case .misnamed: key = "Misnamed" + role.rawValue
        case .looseTeam, .loose: key = "Loose" + role.rawValue
        case .probe: key = "Probe" + role.rawValue
        }
        let pin = self == .loose ? Identity.nestedRequirement(role.identifier, key: key)
            : Identity.workerRequirement(role.identifier, key: key)
        guard let pin else { fatal("missing pin \(key)") }
        return self == .foreign ? pin + " and certificate leaf[subject.OU] = \"AAAAAAAAAA\"" : pin
    }
}

enum Role: String {
    case raster = "Raster", child = "Controlled"
    var identifier: String { self == .raster ? Identity.raster : BrokerPins.child }
}

func fatal(_ reason: String, line: Int = #line) -> Never {
    fputs("Verified launch study failed at line \(line), \(reason)\n", stderr)
    exit(1)
}

func say(_ text: String) {
    print(text)
    fflush(stdout)
}

func turn(_ step: String) {
    say(step)
    guard readLine() == "go" else { fatal("lost the harness") }
}

// One study case runs at a time. The storm uses only undisturbed checks.
final class Confirmation: @unchecked Sendable {
    let rule: String
    let disturbance: Disturbance
    let leave: () -> Void
    private(set) var status: OSStatus = 1
    private(set) var pid: pid_t = 0

    init(_ rule: String, _ disturbance: Disturbance = .none, leave: @escaping () -> Void = {}) {
        self.rule = rule
        self.disturbance = disturbance
        self.leave = leave
    }

    func check(_ pid: pid_t) -> Bool {
        self.pid = pid
        var info = siginfo_t()
        switch disturbance {
        case .none: break
        case .kill:
            Darwin.kill(pid, SIGKILL)
            waitid(P_PID, id_t(pid), &info, WEXITED | WNOWAIT)
        case .resume:
            // Stand in for another process that wakes the child early. A
            // helper that refuses or finishes its work ends or stays put.
            Darwin.kill(pid, SIGCONT)
            usleep(1_500_000)
        case .linger: usleep(400_000)
        case .leave: leave()
        case .announce: turn("launched")
        case .block, .abandon:
            // Killed here, the owner leaves a child nobody confirmed.
            if disturbance == .abandon { Darwin.kill(pid, SIGCONT) }
            say("busy \(pid)")
            while true { pause() }
        }
        status = Identity.verify(running: pid, against: rule)
        return status == errSecSuccess
    }
}

private var broker = Confirmation("")

@_cdecl("study_select")
func select(_ rule: Int32, _ disturbance: Int32) {
    guard let rule = Rule(rawValue: rule), let act = Disturbance(rawValue: disturbance) else {
        fatal("unknown case")
    }
    broker = Confirmation(rule.text(.child), act)
}

@_cdecl("study_confirm")
func confirm(_ pid: pid_t) -> Bool { broker.check(pid) }

@_cdecl("study_status")
func status() -> Int32 { broker.status }

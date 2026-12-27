import Foundation
import Security

// This study receives only an unreaped child number and a fixed control
// name. Build the rule from the verifier's own signed property list.
func check(_ args: [String]) -> Int32 {
    guard args.count == 3, let pid = pid_t(args[1]), pid > 0,
          String(pid) == args[1] else { return 1 }
    let role = "local.browser-engine.script-worker"
    let rule: String?
    switch args[2] {
    case "match": rule = Identity.workerRequirement(role)
    case "wrong-role": rule = Identity.workerRequirement(role + ".other")
    case "wrong-hash": rule = Identity.workerRequirement(role, key: "RejectedCDHash")
    default: return 1
    }
    guard let rule else { return 1 }
    switch Identity.verify(running: pid, against: rule) {
    case errSecSuccess: return 0
    case errSecCSReqFailed: return 42
    default: return 1
    }
}

exit(check(CommandLine.arguments))

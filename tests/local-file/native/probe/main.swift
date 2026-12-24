import Darwin

// Takes the worker's place in a re-signed copy of the package. The runner
// generates `probeRoot`, `probePort` and `probeHost` beside this file.
// Exit 44 means every operation was refused, 45 that every one was allowed.
guard let attempts = AccessChecks.attempts(probeRoot, port: probePort) else { exit(46) }
if attempts.allSatisfy({ $0 == 0 }) { exit(45) }
// Go no further unless the sandbox refused every synthetic target.
guard AccessChecks.denied(attempts) else { exit(47) }

// The host's own container holds the profile. Only the sandboxed probe
// tries it, since an unsandboxed one could raise a privacy prompt.
let home = getpwuid(getuid()).map { String(cString: $0.pointee.pw_dir) } ?? ""
let profile = home + "/Library/Containers/" + probeHost + "/Data"
let fd = open(profile, O_RDONLY | O_DIRECTORY)
let refused = fd < 0 && (errno == EPERM || errno == EACCES)
exit(refused ? 44 : 47)

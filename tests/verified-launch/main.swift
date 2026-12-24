import Foundation

// Automatic reaping would free a PID while an owner still holds it.
signal(SIGPIPE, SIG_IGN)
guard CommandLine.arguments.count == 2 else { exit(2) }
let mode = CommandLine.arguments[1]

func broker(_ mode: String) {
    guard folder.path.withCString({ broker_study(mode, $0) }) == 0 else { fatal("broker \(mode)") }
}

func orphan(_ disturbance: Disturbance, tool: String, rule: Rule, operation: UInt64) {
    let trial = RasterCase(name: "orphan", tool: tool, rule: rule, operation: operation)
    let check = Confirmation(rule.text(.raster), disturbance)
    _ = render(trial, check) { pid in
        guard resists(pid) else { fatal("SIGTERM ended the worker") }
        say("busy \(pid)")
        // No cleanup may run. The harness kills this process here.
        while true { pause() }
    }
}

switch mode {
case "raster": runRasterCases()
case "swap-raster": swapRaster()
case "storm": storm()
case "latency":
    latency()
    broker("latency")
case "caller": callerLoss()
case "orphan-raster-held": orphan(.block, tool: "Raster", rule: .sealed, operation: 40)
case "orphan-raster-idle": orphan(.abandon, tool: "Raster", rule: .sealed, operation: 40)
case "orphan-raster-busy": orphan(.none, tool: "FaultyRaster", rule: .faults, operation: 43)
case "swap-broker":
    checkFile(.child)
    broker(mode)
case "broker", "orphan-broker-held", "orphan-broker-idle", "orphan-broker-busy":
    broker(mode)
default: exit(2)
}

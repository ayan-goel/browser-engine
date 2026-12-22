import AppKit
import CoreGraphics

func finish(_ message: String, _ status: Int32) -> Never {
    print(message)
    fflush(stdout)
    exit(status)
}

/// Protect the person at this Mac. A run starts only on an unlocked, lit
/// screen that nobody has touched for ten minutes, and stops on any input.
@MainActor
enum DesktopGuard {
    static let quiet = 600.0
    // Negative until an unattended run starts, so rehearsals never stop.
    private static var started = -1.0

    static var idle: Double {
        CGEventSource.secondsSinceLastEventType(.hidSystemState, eventType: CGEventType(rawValue: ~0)!)
    }

    private static var locked: Bool {
        guard let session = CGSessionCopyCurrentDictionary() as? [String: Any] else { return true }
        return session["CGSSessionScreenIsLocked"] as? Bool == true
    }

    static func begin(attended: Bool) {
        if locked || CGDisplayIsAsleep(CGMainDisplayID()) != 0 {
            finish("Waiting: the screen is locked or asleep. Nothing was shown.", 3)
        }
        // A person who starts the display check themselves is not idle.
        if !attended, idle < quiet {
            finish("Waiting: the Mac was used less than ten minutes ago. Nothing was shown.", 3)
        }
        started = attended ? -1 : ProcessInfo.processInfo.systemUptime
    }

    static func check() {
        guard started >= 0 else { return }
        // Our own events never enter the HID system, so a shorter idle time
        // than this run means that the person came back.
        if locked || CGDisplayIsAsleep(CGMainDisplayID()) != 0 ||
            idle < ProcessInfo.processInfo.systemUptime - started {
            finish("Stopped: someone used the Mac. The remaining checks did not run.", 4)
        }
    }
}

import Foundation

// Deliberately has no sandbox. It proves that the shared probe can reach the
// synthetic files and listener, so a later denial has a cause to attribute.
let arguments = CommandLine.arguments
guard arguments.count == 3, let port = UInt16(arguments[2]),
      let results = AccessChecks.attempts(arguments[1], port: port),
      results == Array(repeating: 0, count: AccessChecks.count) else {
    exit(EXIT_FAILURE)
}
print("Access control passed")

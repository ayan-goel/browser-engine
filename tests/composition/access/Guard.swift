import Foundation

// Compile this guard first in the three test entry points. The signed
// bundle fixes both coordinates before any XPC connection can be opened.
guard let root = Bundle.main.object(forInfoDictionaryKey: "CompositionAccessRoot") as? String,
      let raw = Bundle.main.object(forInfoDictionaryKey: "CompositionAccessPort") as? String,
      let port = UInt16(raw), let attempts = AccessChecks.attempts(root, port: port),
      AccessChecks.denied(attempts) else { exit(1) }

import Foundation

private final class Receipt {
    let ready = DispatchSemaphore(value: 0)
    var result: (String, Int32, Data)?
}

private func request(_ connection: NSXPCConnection, until deadline: DispatchTime) -> (String, Int32, Data)? {
    // Each call owns its slot. A late reply after timeout cannot complete
    // another request, and a transport error never counts as refusal.
    let receipt = Receipt()
    guard DispatchTime.now() < deadline,
          let peer = connection.remoteObjectProxyWithErrorHandler({ _ in
              receipt.ready.signal()
          }) as? RasterStudy else { return nil }
    peer.render { activation, status, bytes in
        receipt.result = (activation, status, bytes)
        receipt.ready.signal()
    }
    guard receipt.ready.wait(timeout: deadline) == .success else { return nil }
    return receipt.result
}

private func verifyFixture() -> Bool {
    guard (try? FixtureFrame.checkRejections()) != nil,
          let required = Identity.nestedRequirement(serviceRole) else { return false }

    // XPC validates incoming messages against the exact service hash
    // sealed in this client. Never accept a hash supplied by the peer.
    let deadline = DispatchTime.now() + .seconds(5)
    #if LOCAL_DEVELOPMENT
    // Bind preflight and message admission to the same client-sealed rule.
    // A successful static check cannot identify a later service by itself.
    let service = Bundle.main.bundleURL.appendingPathComponent("Contents/XPCServices/Renderer.xpc")
    guard Identity.verify(service, against: required) == 0,
          DispatchTime.now() < deadline else { return false }
    #endif
    let connection = NSXPCConnection(serviceName: serviceRole)
    connection.setCodeSigningRequirement(required)
    connection.remoteObjectInterface = NSXPCInterface(with: RasterStudy.self)
    connection.resume()
    defer { connection.invalidate() }

    guard let (first, status, frame) = request(connection, until: deadline),
          UUID(uuidString: first)?.uuidString == first, status == Outcome.frame.rawValue,
          FixtureFrame.accepts(frame, for: operation),
          let (second, refusal, empty) = request(connection, until: deadline),
          first == second, refusal == Outcome.spent.rawValue, empty.isEmpty,
          DispatchTime.now() < deadline else { return false }
    print("Matched \(frame.count) bytes and refused reuse in the same activation")
    return true
}

guard verifyFixture() else {
    FileHandle.standardError.write(Data("XPC raster check failed\n".utf8))
    exit(1)
}

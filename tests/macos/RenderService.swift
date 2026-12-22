import Foundation

// Fixed test-only fault injection. No document or user action selects it.
@objc protocol RenderService {
    func render(_ packet: Data, operation: UInt64, interrupt: Bool, reply: @escaping (Data, Int32) -> Void)
    func retire()
}

import Foundation
import ObjectiveC

/// Keep the open panel's memory of folders out of this app's preferences.
///
/// Removing such a value afterwards is not enough. The preferences daemon
/// can write it within milliseconds and replace that file only seconds
/// later, so a folder's path would stay on disk after it was "forgotten".
enum PanelRecords {
    static func isRecord(_ key: String) -> Bool { key.hasPrefix("NSNav") || key.hasPrefix("NSOSP") }

    /// INVARIANT: install before the first panel exists. AppKit offers no
    /// setting for this, so refuse the keys where every object, URL and
    /// key-value write to UserDefaults arrives. Other keys pass unchanged.
    static let refuse: Bool = {
        let selector = NSSelectorFromString("setObject:forKey:")
        guard let method = class_getInstanceMethod(UserDefaults.self, selector) else { return false }
        typealias Setter = @convention(c) (UserDefaults, Selector, Any?, NSString) -> Void
        let original = unsafeBitCast(method_getImplementation(method), to: Setter.self)
        let filter: @convention(block) (UserDefaults, Any?, NSString) -> Void = { defaults, value, key in
            // Foundation removes a key by setting nil through this method.
            // Refusing that too would keep an older record for good.
            if value == nil || !isRecord(key as String) { original(defaults, selector, value, key) }
        }
        method_setImplementation(method, imp_implementationWithBlock(filter))
        return true
    }()

    /// Remove records written by another route or an earlier version. This
    /// cannot undo a write, so it is only the second line of defense.
    static func forget() {
        // Look only at this app's own domain. The combined dictionary also
        // lists the person's global settings, which are not ours to touch.
        let defaults = UserDefaults.standard
        guard let name = Bundle.main.bundleIdentifier, let own = defaults.persistentDomain(forName: name)
        else { return }
        for key in own.keys where isRecord(key) { defaults.removeObject(forKey: key) }
    }
}

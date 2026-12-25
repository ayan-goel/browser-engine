import Foundation

/// The frame to ask for: device pixels for the page's view, or fewer when
/// one frame cannot hold them (ADR 249). It never asks for a larger frame.
struct LiveView: Equatable {
    /// The packet's ceiling on each axis, for frames and for CSS pixels.
    private static let axis = 2048.0

    let width, height: UInt16
    /// Frame pixels per CSS pixel in tenths, and what the display could show.
    let tenths, wanted: UInt8
    /// CSS pixels across the view.
    let columns: Double

    init(_ bounds: NSSize, zoom: Int, backing: CGFloat) {
        func css(_ points: CGFloat) -> Double { min(Self.axis, max(1, points * 10 / Double(zoom))) }
        let size = (width: css(bounds.width), height: css(bounds.height))
        let sharp = min(60, max(5, (Double(zoom) * backing).rounded()))
        // Give up sharpness evenly before the page would lose any width.
        let fits = (Self.axis * 10 / max(size.width, size.height)).rounded(.down)
        let density = max(5, min(sharp, fits))
        func frame(_ css: Double) -> UInt16 {
            // Forgive the last bits of a division, which would add a pixel.
            UInt16(min(Self.axis, max(1, (css * density / 10 - 0.000_1).rounded(.up))))
        }
        (width, height) = (frame(size.width), frame(size.height))
        (tenths, wanted, columns) = (UInt8(density), UInt8(sharp), size.width)
    }

    /// The narrower frame the session falls back to for a costly page.
    func isLowered(_ frame: UInt16) -> Bool { tenths > 10 && Int(frame) == Int(width) * 10 / Int(tenths) }

    func css(_ pixels: Double) -> Double { pixels * 10 / Double(tenths) }
}

import Darwin
import Foundation

// Keep the marker entirely inside the standalone service. The child and
// client never receive a descriptor number or a new probe operation.
func checkedLaunch(_ launch: () -> StudyReply) -> StudyReply? {
    let marker = Pipe()
    let reader = marker.fileHandleForReading
    let writer = marker.fileHandleForWriting
    defer { try? reader.close() }
    let input = reader.fileDescriptor
    let output = writer.fileDescriptor
    let flags = fcntl(input, F_GETFL)
    var sent: UInt8 = 42
    var received: UInt8 = 0
    guard input > 2, output > 2, flags >= 0,
          fcntl(input, F_SETFL, flags | O_NONBLOCK) == 0,
          fcntl(input, F_SETFD, FD_CLOEXEC) == 0,
          fcntl(output, F_SETFD, 0) == 0, fcntl(output, F_GETFD) == 0,
          Darwin.write(output, &sent, 1) == 1,
          Darwin.read(input, &received, 1) == 1, received == sent,
          Darwin.read(input, &received, 1) == -1, errno == EAGAIN else { return nil }

    let receipt = launch()
    // The same child must answer a subsequent request. An inherited
    // writer would keep the reader at EAGAIN instead of immediate EOF.
    do { try writer.close() } catch { return nil }
    guard Darwin.read(input, &received, 1) == 0 else { return nil }
    return receipt
}

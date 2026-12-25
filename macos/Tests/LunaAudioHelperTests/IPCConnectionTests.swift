import Darwin
import Foundation
@testable import LunaAudioHelper
import XCTest

/// The helper's end of the socket against a local listener (no audio device needed).
final class IPCConnectionTests: XCTestCase {
    private var path = ""
    private var listener: Int32 = -1

    override func setUpWithError() throws {
        path = NSTemporaryDirectory() + "luna-\(UUID().uuidString.prefix(8)).sock"
        listener = socket(AF_UNIX, SOCK_STREAM, 0)
        var addr = sockaddr_un()
        addr.sun_family = sa_family_t(AF_UNIX)
        withUnsafeMutableBytes(of: &addr.sun_path) { $0.copyBytes(from: Array(path.utf8)) }
        let bound = withUnsafePointer(to: &addr) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.bind(listener, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        XCTAssertEqual(bound, 0, String(cString: strerror(errno)))
        XCTAssertEqual(listen(listener, 1), 0)
    }

    override func tearDown() {
        Darwin.close(listener)
        unlink(path)
    }

    func testDescriptorIsNotReusedWhileTheConnectionLives() throws {
        var connection: IPCConnection? = try IPCConnection.connect(path: path)
        let fd = try XCTUnwrap(connection?.fd)
        let peer = accept(listener, nil, nil)
        defer { Darwin.close(peer) }

        let closed = expectation(description: "closed")
        connection?.onClose = { _ in closed.fulfill() }
        connection?.startReading()
        connection?.close(reason: "test")
        wait(for: [closed], timeout: 5)

        // The peer sees the end of the stream at once.
        var byte: UInt8 = 0
        XCTAssertEqual(read(peer, &byte, 1), 0)
        // The number still belongs to this connection, so no new file can get it.
        XCTAssertNotEqual(fcntl(fd, F_GETFD), -1)

        connection = nil
        let deadline = Date().addingTimeInterval(5)
        while fcntl(fd, F_GETFD) != -1, Date() < deadline { usleep(10_000) }
        XCTAssertEqual(fcntl(fd, F_GETFD), -1)
    }
}

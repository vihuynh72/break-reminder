import AppKit
@testable import PitStop
import XCTest

@MainActor
final class DimOverlayTests: XCTestCase {
    func testOverlayFollowsScreens() {
        _ = NSApplication.shared
        var screens: [ScreenWindows.Screen] = [
            (id: 1, frame: NSRect(x: 0, y: 0, width: 800, height: 600)),
            (id: 2, frame: NSRect(x: 800, y: 0, width: 1024, height: 768)),
        ]
        // Builds the windows without showing them.
        let overlay = DimOverlay(screens: { screens })
        overlay.rebuild()
        XCTAssertEqual(overlay.windows.count, 2)

        screens.removeFirst()
        NotificationCenter.default.post(
            name: NSApplication.didChangeScreenParametersNotification, object: nil)
        XCTAssertEqual(Array(overlay.windows.keys), [2])
        XCTAssertEqual(overlay.windows[2]?.frame, screens[0].frame)
        XCTAssertEqual(overlay.windows[2]?.ignoresMouseEvents, true)
    }
}

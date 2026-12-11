import PitStopCore
import XCTest

final class GameDisplayTests: XCTestCase {
    /// A laptop with the menu bar, and an external display to its left.
    private let laptop = DisplayFrame(
        id: 1, frame: CGRect(x: 0, y: 0, width: 1512, height: 982),
        visibleFrame: CGRect(x: 0, y: 0, width: 1512, height: 949))
    private let external = DisplayFrame(
        id: 2, frame: CGRect(x: -2560, y: 0, width: 2560, height: 1440),
        visibleFrame: CGRect(x: -2560, y: 70, width: 2560, height: 1370))
    private var both: [DisplayFrame] { [laptop, external] }

    func testFollowsThePointer() {
        XCTAssertEqual(GameDisplay.pointer.screen(among: both, pointer: CGPoint(x: 700, y: 400)), laptop)
        XCTAssertEqual(GameDisplay.pointer.screen(among: both, pointer: CGPoint(x: -100, y: 1200)), external)
        // At the very top of a display the pointer's y is the frame's maxY.
        XCTAssertEqual(GameDisplay.pointer.screen(among: both, pointer: CGPoint(x: -100, y: 1440)), external)
        // Outside every display, as when one was just unplugged: the first.
        XCTAssertEqual(GameDisplay.pointer.screen(among: both, pointer: CGPoint(x: 9000, y: 0)), laptop)
        XCTAssertNil(GameDisplay.pointer.screen(among: [], pointer: .zero))
    }

    func testChosenDisplayWinsWhileConnected() {
        let pointer = CGPoint(x: 700, y: 400)
        XCTAssertEqual(GameDisplay.fixed(id: 2).screen(among: both, pointer: pointer), external)
        // Unplugged: the display with the pointer instead.
        XCTAssertEqual(GameDisplay.fixed(id: 2).screen(among: [laptop], pointer: pointer), laptop)
        XCTAssertEqual(GameDisplay.fixed(id: 7).screen(among: both, pointer: CGPoint(x: -5, y: 5)), external)
        // A window goes on the display with the pointer.
        XCTAssertEqual(GameDisplay.window.screen(among: both, pointer: CGPoint(x: -5, y: 5)), external)
    }

    func testCoversTheWholeDisplay() {
        for display in [GameDisplay.pointer, .fixed(id: 2)] {
            XCTAssertEqual(display.place(on: external), GamePlace(frame: external.frame, cover: true))
        }
    }

    func testWindowSitsInTheMiddleOfTheFreeArea() {
        let place = GameDisplay.window.place(on: laptop)
        XCTAssertFalse(place.cover)
        XCTAssertEqual(place.frame.size, CGSize(width: 1280, height: 800))
        XCTAssertEqual(place.frame.midX, laptop.visibleFrame.midX, accuracy: 1)
        XCTAssertEqual(place.frame.midY, laptop.visibleFrame.midY, accuracy: 1)
        // On a small display it shrinks to fit, keeping its shape.
        let small = DisplayFrame(
            id: 3, frame: CGRect(x: 0, y: 0, width: 1024, height: 640),
            visibleFrame: CGRect(x: 0, y: 0, width: 1024, height: 600))
        let fitted = GameDisplay.window.place(on: small).frame
        XCTAssertTrue(small.visibleFrame.contains(fitted))
        XCTAssertEqual(fitted.width / fitted.height, 1.6, accuracy: 0.01)
    }
}

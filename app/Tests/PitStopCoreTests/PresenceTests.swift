import PitStopCore
import XCTest

final class PresenceTests: XCTestCase {
    private let browser = FrontApp(pid: 500, bundlePath: "/Applications/Browser.app")

    func testKeepAwakeToolDoesNotCount() {
        let tool = DisplayHold(
            pid: 300, onBehalfOf: nil,
            executablePath: "/Applications/Amphetamine.app/Contents/MacOS/Amphetamine",
            processName: "Amphetamine")
        let editor = FrontApp(pid: 400, bundlePath: "/Applications/Editor.app")
        XCTAssertFalse(frontAppHoldsDisplay([tool], front: editor))
    }

    func testFrontVideoPlayerCounts() {
        let player = DisplayHold(
            pid: 400, onBehalfOf: nil, executablePath: "/Applications/Player.app/Contents/MacOS/Player",
            processName: "Player")
        XCTAssertTrue(frontAppHoldsDisplay(
            [player], front: FrontApp(pid: 400, bundlePath: "/Applications/Player.app")))
    }

    func testHelperInsideFrontBundleCounts() {
        let helper = DisplayHold(
            pid: 501, onBehalfOf: nil,
            executablePath: "/Applications/Browser.app/Contents/Frameworks/Helper.app/Contents/MacOS/Helper",
            processName: "Browser Helper (GPU)")
        XCTAssertTrue(frontAppHoldsDisplay([helper], front: browser))
        let lookalike = DisplayHold(
            pid: 502, onBehalfOf: nil, executablePath: "/Applications/Browser.app2/Contents/MacOS/X",
            processName: "X")
        XCTAssertFalse(frontAppHoldsDisplay([lookalike], front: browser))
    }

    func testWebKitHelperCounts() {
        let webKit = DisplayHold(
            pid: 600, onBehalfOf: nil,
            executablePath: "/System/Library/Frameworks/WebKit.framework/Versions/A/XPCServices/"
                + "com.apple.WebKit.GPU.xpc/Contents/MacOS/com.apple.WebKit.GPU",
            processName: "com.apple.WebKit.GPU")
        XCTAssertTrue(frontAppHoldsDisplay([webKit], front: browser))
    }

    func testOnBehalfOfFrontCounts() {
        let hold = DisplayHold(pid: 700, onBehalfOf: 500, executablePath: nil, processName: "coreaudiod")
        XCTAssertTrue(frontAppHoldsDisplay([hold], front: browser))
    }
}

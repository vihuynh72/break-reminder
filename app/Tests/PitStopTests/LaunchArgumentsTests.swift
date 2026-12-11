@testable import PitStop
import XCTest

final class LaunchArgumentsTests: XCTestCase {
    func testStartBreakNowFlag() {
        XCTAssertTrue(AppDelegate.startsBreakNow(["PitStop", "--start-break-now"]))
        XCTAssertTrue(AppDelegate.startsBreakNow(["PitStop", "-x", "--start-break-now"]))
        XCTAssertFalse(AppDelegate.startsBreakNow(["PitStop"]))
        XCTAssertFalse(AppDelegate.startsBreakNow(["PitStop", "--start-break"]))
        XCTAssertFalse(AppDelegate.startsBreakNow(["--start-break-now"]))
    }
}

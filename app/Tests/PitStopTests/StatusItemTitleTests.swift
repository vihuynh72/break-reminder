@testable import PitStop
import PitStopCore
import XCTest

final class StatusItemTitleTests: XCTestCase {
    func testTitles() {
        XCTAssertEqual(StatusItemController.title(.working(remaining: 2999.4), remaining: 2999.4), "50m")
        XCTAssertEqual(StatusItemController.title(.working(remaining: 60), remaining: 60), "1m")
        XCTAssertEqual(StatusItemController.title(.dimming(progress: 0.25), remaining: 89.2), "1:30")
        XCTAssertEqual(StatusItemController.title(.dimming(progress: 0.5), remaining: 0), "due")
        XCTAssertEqual(StatusItemController.title(.prompting(snoozesLeft: 2), remaining: 0), "due")
        XCTAssertEqual(StatusItemController.title(.paused(until: nil), remaining: 600), "paused")
    }
}

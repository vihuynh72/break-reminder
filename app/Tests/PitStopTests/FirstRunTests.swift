import AppKit
@testable import PitStop
import PitStopCore
import XCTest

private final class FakeLoginItem: LoginItem {
    var on = false
    var refuses = false
    func set(_ on: Bool) { if !refuses { self.on = on } }
}

@MainActor
final class FirstRunTests: XCTestCase {
    func testTheLoginTickShowsWhatTheSystemHolds() {
        let item = FakeLoginItem()
        XCTAssertTrue(OpenAtLoginToggle.turn(item, true))
        XCTAssertFalse(OpenAtLoginToggle.turn(item, false))
        item.refuses = true
        XCTAssertFalse(OpenAtLoginToggle.turn(item, true))
    }
}

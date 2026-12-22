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

    func testTheFirstPromptDoesNotSpeakOfAParkedCar() {
        XCTAssertEqual(
            PromptPanel.line(hasDriven: false, breakLength: 5 * 60), "Five minutes at the wheel in San José.")
        XCTAssertEqual(
            PromptPanel.line(hasDriven: false, breakLength: 12 * 60), "Twelve minutes at the wheel in San José.")
        XCTAssertEqual(PromptPanel.line(hasDriven: true, breakLength: 5 * 60), "Your car is where you parked it.")
    }

    private func press(_ code: UInt16, snoozesLeft: Int) -> [UserAction] {
        var actions: [UserAction] = []
        let panel = PromptPanel.panel(line: "", snoozesLeft: snoozesLeft, strict: false) { actions.append($0) }
        XCTAssertTrue(panel.canBecomeKey)
        panel.sendEvent(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: panel.windowNumber,
            context: nil, characters: "", charactersIgnoringModifiers: "", isARepeat: false, keyCode: code)!)
        return actions
    }

    func testReturnStartsAndEscapeSnoozesButNeverSkips() {
        XCTAssertEqual(press(36, snoozesLeft: 2), [.startBreak])
        XCTAssertEqual(press(53, snoozesLeft: 2), [.snooze])
        XCTAssertEqual(press(53, snoozesLeft: 0), [])
    }
}

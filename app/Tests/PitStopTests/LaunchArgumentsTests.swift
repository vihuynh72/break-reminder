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

    func testPromptAnswerForScriptedRuns() {
        XCTAssertEqual(AppDelegate.promptAnswer(["PITSTOP_PROMPT_ANSWER": "start"]), .startBreak)
        XCTAssertEqual(AppDelegate.promptAnswer(["PITSTOP_PROMPT_ANSWER": "snooze"]), .snooze)
        XCTAssertEqual(AppDelegate.promptAnswer(["PITSTOP_PROMPT_ANSWER": "skip"]), .skip)
        XCTAssertNil(AppDelegate.promptAnswer(["PITSTOP_PROMPT_ANSWER": "later"]))
        XCTAssertNil(AppDelegate.promptAnswer([:]))
    }

    func testOverridesMakeAShortQuietBreak() {
        let short = AppDelegate.withOverrides(Settings(), environment: [
            "PITSTOP_INTERVAL_SECONDS": "8", "PITSTOP_DIM_LEAD_SECONDS": "6", "PITSTOP_BREAK_SECONDS": "12",
            "PITSTOP_GRACE_SECONDS": "4", "PITSTOP_VOLUME": "0",
        ])
        XCTAssertEqual(
            [short.interval, short.dimLead, short.breakLength, short.grace, short.volume], [8, 6, 12, 4, 0])
        XCTAssertEqual(AppDelegate.withOverrides(Settings(), environment: ["PITSTOP_BREAK_SECONDS": "soon"]), Settings())
    }
}

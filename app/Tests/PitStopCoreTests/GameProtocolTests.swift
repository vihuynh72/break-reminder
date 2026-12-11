import PitStopCore
import XCTest

final class GameProtocolTests: XCTestCase {
    func testParsesGameLines() {
        XCTAssertEqual(FromGame(line: #"{"type":"ready"}"#), .ready)
        XCTAssertEqual(
            FromGame(line: #"{"type":"parked","reason":"player"}"#), .parked(reason: .player))
        XCTAssertEqual(FromGame(line: #"{"type":"exiting"}"#), .exiting)
    }

    func testIgnoresOtherOutput() {
        XCTAssertNil(FromGame(line: "INFO bevy_render: using Metal"))
        XCTAssertNil(FromGame(line: #"{"type":"parked"}"#))
        XCTAssertNil(FromGame(line: ""))
    }

    func testEncodesShowAndQuit() throws {
        XCTAssertEqual(
            try ToGame.show(mode: .break, breakSeconds: 300, graceSeconds: 300).line(),
            #"{"break_seconds":300,"grace_seconds":300,"mode":"break","type":"show"}"#)
        XCTAssertEqual(try ToGame.quit.line(), #"{"type":"quit"}"#)
    }

    func testEncodesSettingsWithSnakeCaseKeys() throws {
        let line = try ToGame.settings(GameSettings()).line()
        XCTAssertTrue(line.contains(#""type":"settings""#))
        XCTAssertTrue(line.contains(#""traffic":"real""#))
        XCTAssertTrue(line.contains(#""traction_control":true"#))
        XCTAssertFalse(line.contains("\n"))
    }

    func testEncodesEachQuality() throws {
        for quality in Quality.allCases {
            var settings = GameSettings()
            settings.quality = quality
            XCTAssertTrue(try ToGame.settings(settings).line().contains(#""quality":"\#(quality.rawValue)""#))
        }
    }
}

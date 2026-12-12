import PitStopCore
import XCTest

final class GameProtocolTests: XCTestCase {
    func testParsesGameLines() {
        XCTAssertEqual(FromGame(line: #"{"type":"ready"}"#), .ready)
        XCTAssertEqual(
            FromGame(line: #"{"type":"parked","reason":"player"}"#), .parked(reason: .player))
        XCTAssertEqual(FromGame(line: #"{"type":"exiting"}"#), .exiting)
        XCTAssertEqual(FromGame(line: #"{"type":"loading","done":0.25}"#), .loading(done: 0.25))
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

    func testEncodesWhereTheGameShows() throws {
        let cover = GamePlace(frame: CGRect(x: -1512, y: 0, width: 1512, height: 982), cover: true)
        XCTAssertEqual(
            try ToGame.show(mode: .break, breakSeconds: 20, graceSeconds: 10, place: cover).line(),
            #"{"break_seconds":20,"grace_seconds":10,"mode":"break","#
                + #""place":{"cover":true,"height":982,"width":1512,"x":-1512,"y":0},"type":"show"}"#)
        let window = GamePlace(frame: CGRect(x: 116.5, y: 75, width: 1280, height: 800), cover: false)
        XCTAssertTrue(
            try ToGame.show(mode: .break, breakSeconds: 20, graceSeconds: 10, place: window).line()
                .contains(#""place":{"cover":false,"height":800,"width":1280,"x":116.5,"y":75}"#))
    }

    func testEncodesSettingsWithSnakeCaseKeys() throws {
        let line = try ToGame.settings(GameSettings()).line()
        XCTAssertTrue(line.contains(#""type":"settings""#))
        XCTAssertTrue(line.contains(#""traffic":"real""#))
        XCTAssertTrue(line.contains(#""traction_control":true"#))
        XCTAssertFalse(line.contains("\n"))
    }

    func testStoredSettingsReachTheMessage() throws {
        for traffic in [TrafficLevel.none, .light, .real, .heavy] {
            var settings = Settings()
            settings.traffic = traffic
            settings.volume = 0.5
            settings.abs = false
            settings.tractionControl = false
            settings.steerAssist = false
            settings.autoClutch = false
            let line = try ToGame.settings(settings.forGame(chip: "Apple M3")).line()
            for part in [
                #""traffic":"\#(traffic.rawValue)""#, #""volume":0.5"#, #""abs":false"#,
                #""traction_control":false"#, #""steer_assist":false"#, #""auto_clutch":false"#,
                #""quality":"medium""#,
            ] {
                XCTAssertTrue(line.contains(part), "\(part) missing from \(line)")
            }
        }
    }

    func testAutomaticGraphicsFollowsTheChip() {
        let expected: [String: Quality] = [
            "Apple M1": .low, "Apple M2": .low, "Apple M1 Pro": .medium, "Apple M2 Max": .medium,
            "Apple M3": .medium, "Apple M4 Pro": .medium, "Apple M5": .medium, "": .medium,
            "Intel(R) Core(TM) i7-9750H CPU @ 2.60GHz": .medium,
        ]
        for (chip, quality) in expected {
            XCTAssertEqual(Quality.automatic(chip: chip), quality, chip)
        }
    }

    func testChosenGraphicsKeepTheirMeaningAndTheMessageNeverSaysAutomatic() throws {
        for (choice, quality) in [(GraphicsChoice.low, Quality.low), (.medium, .medium), (.high, .high)] {
            XCTAssertEqual(choice.resolved(chip: "Apple M1"), quality)
        }
        for choice in GraphicsChoice.allCases {
            for chip in ["Apple M1", "Apple M3", ""] {
                var settings = Settings()
                settings.quality = choice
                let line = try ToGame.settings(settings.forGame(chip: chip)).line()
                XCTAssertFalse(line.contains(#""quality":"automatic""#), line)
            }
        }
    }

    func testSendsTheGearboxAndTheCarOnceOneIsPicked() throws {
        var settings = Settings()
        var line = try ToGame.settings(settings.forGame(chip: "Apple M3")).line()
        XCTAssertTrue(line.contains(#""gearbox":"automatic""#), line)
        XCTAssertFalse(line.contains(#""car""#), line)
        settings.gearbox = .manual
        settings.car = "coupe90"
        line = try ToGame.settings(settings.forGame(chip: "Apple M3")).line()
        XCTAssertTrue(line.contains(#""gearbox":"manual""#) && line.contains(#""car":"coupe90""#), line)
    }

    func testReadsTheGamesCarsLeavingOutTestCars() throws {
        let json = #"[{"id":"a1","name":"Alpha","voice":"v","paints":[]},"#
            + #"{"id":"t","name":"Rig","voice":"v","paints":[],"fixture":true}]"#
        XCTAssertEqual(CarCatalogue.parse(Data(json.utf8)), [CarChoice(id: "a1", name: "Alpha")])
        XCTAssertEqual(CarCatalogue.parse(Data("not json".utf8)), [])
        // The repo's own list, found from where a development build of the game sits.
        let repo = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../..").standardized
        let game = repo.appendingPathComponent("game/target/debug/pitstop-game")
        let cars = CarCatalogue.load(game: game)
        XCTAssertEqual(cars.first?.id, "coupe90")
        XCTAssertFalse(cars.contains { $0.id == "fixture" })
        XCTAssertEqual(CarCatalogue.load(game: nil), [])
    }

    func testEncodesEachQuality() throws {
        for quality in Quality.allCases {
            var settings = GameSettings()
            settings.quality = quality
            XCTAssertTrue(try ToGame.settings(settings).line().contains(#""quality":"\#(quality.rawValue)""#))
        }
    }
}

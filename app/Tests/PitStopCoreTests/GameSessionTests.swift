import PitStopCore
import XCTest

final class GameSessionTests: XCTestCase {
    private var folder: URL!

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory
            .appendingPathComponent("GameSessionTests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: folder)
    }

    /// A stand-in for the game: a shell script.
    private func stub(_ body: String) throws -> URL {
        let url = folder.appendingPathComponent("stub-\(UUID().uuidString)")
        try "#!/bin/sh\n\(body)\n".write(to: url, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: url.path)
        return url
    }

    func testReadyWithinTimeout() throws {
        let received = folder.appendingPathComponent("received")
        let session = GameSession(executable: try stub("""
            sleep 1
            echo '{"type":"ready"}'
            read line
            printf '%s\\n' "$line" > '\(received.path)'
            echo '{"type":"parked","reason":"player"}'
            """), readyTimeout: 5)
        let parked = expectation(description: "parked")
        session.onEvent = { if $0 == .parked(reason: .player) { parked.fulfill() } }
        session.onFailure = { XCTFail("failure reported") }
        session.show(mode: .break, breakSeconds: 300, graceSeconds: 300)
        wait(for: [parked], timeout: 5)
        XCTAssertEqual(
            try String(contentsOf: received, encoding: .utf8),
            try ToGame.show(mode: .break, breakSeconds: 300, graceSeconds: 300).line() + "\n")
    }

    func testSendsSettingsBeforeShow() throws {
        let received = folder.appendingPathComponent("received")
        let session = GameSession(executable: try stub("""
            echo '{"type":"ready"}'
            read first
            read second
            printf '%s\\n%s\\n' "$first" "$second" > '\(received.path)'
            echo '{"type":"parked","reason":"player"}'
            """), readyTimeout: 5)
        let parked = expectation(description: "parked")
        session.onEvent = { if $0 == .parked(reason: .player) { parked.fulfill() } }
        var settings = GameSettings()
        settings.quality = .low
        session.show(mode: .break, breakSeconds: 300, graceSeconds: 300, settings: settings)
        wait(for: [parked], timeout: 5)
        XCTAssertEqual(
            try String(contentsOf: received, encoding: .utf8),
            try ToGame.settings(settings).line() + "\n"
                + ToGame.show(mode: .break, breakSeconds: 300, graceSeconds: 300).line() + "\n")
    }

    func testPreloadSendsSettingsBeforeReady() throws {
        let received = folder.appendingPathComponent("received")
        let session = GameSession(executable: try stub("""
            read line
            printf '%s\\n' "$line" > '\(received.path)'
            echo '{"type":"ready"}'
            """), readyTimeout: 5)
        let ready = expectation(description: "ready")
        session.onEvent = { if $0 == .ready { ready.fulfill() } }
        var settings = GameSettings()
        settings.quality = .low
        session.preload(settings: settings)
        wait(for: [ready], timeout: 5)
        XCTAssertEqual(
            try String(contentsOf: received, encoding: .utf8), try ToGame.settings(settings).line() + "\n")
    }

    func testLoadsThenShowsWhereAsked() throws {
        let received = folder.appendingPathComponent("received")
        let session = GameSession(executable: try stub("""
            sleep 1
            echo '{"type":"ready"}'
            read line
            printf '%s\\n' "$line" > '\(received.path)'
            echo '{"type":"parked","reason":"autopilot"}'
            """), readyTimeout: 5)
        XCTAssertFalse(session.loading)
        session.preload()
        XCTAssertTrue(session.loading)
        XCTAssertNotNil(session.processIdentifier)
        var shownWhileLoading: Bool?
        session.willShow = { shownWhileLoading = session.loading }
        let parked = expectation(description: "parked")
        session.onEvent = { if $0 == .parked(reason: .autopilot) { parked.fulfill() } }
        let place = GamePlace(frame: CGRect(x: 0, y: 0, width: 1512, height: 982), cover: true)
        session.show(mode: .break, breakSeconds: 20, graceSeconds: 10, place: place)
        XCTAssertNil(shownWhileLoading, "told to show before it was ready")
        wait(for: [parked], timeout: 5)
        XCTAssertEqual(shownWhileLoading, false)
        XCTAssertFalse(session.loading)
        XCTAssertEqual(
            try String(contentsOf: received, encoding: .utf8),
            try ToGame.show(mode: .break, breakSeconds: 20, graceSeconds: 10, place: place).line() + "\n")
    }

    func testFallsBackWhenNotReady() throws {
        let session = GameSession(executable: try stub("exec sleep 30"), readyTimeout: 0.2)
        let failed = expectation(description: "failure")
        session.onFailure = { failed.fulfill() }
        session.show(mode: .break, breakSeconds: 300, graceSeconds: 300)
        wait(for: [failed], timeout: 2)
    }

    func testWaitsForAGameThatReportsProgress() throws {
        let session = GameSession(executable: try stub("""
            for done in 0.2 0.4 0.6 0.8 1; do
                sleep 0.2
                echo "{\\"type\\":\\"loading\\",\\"done\\":$done}"
            done
            echo '{"type":"ready"}'
            read line
            echo '{"type":"parked","reason":"player"}'
            """), readyTimeout: 0.5)
        var progress: [Double] = []
        session.onProgress = { progress.append($0) }
        session.onFailure = { XCTFail("gave up on a game making progress") }
        let parked = expectation(description: "parked")
        session.onEvent = {
            XCTAssertNotEqual($0, .loading(done: 1), "progress went to onEvent")
            if $0 == .parked(reason: .player) { parked.fulfill() }
        }
        session.show(mode: .break, breakSeconds: 300, graceSeconds: 300)
        wait(for: [parked], timeout: 5)
        XCTAssertEqual(progress, [0, 0.2, 0.4, 0.6, 0.8, 1])
    }

    func testFallsBackOnCrash() throws {
        let session = GameSession(executable: try stub("""
            echo '{"type":"ready"}'
            read line
            exit 1
            """))
        let scheduler = BreakScheduler(settings: Settings(), now: Date())
        XCTAssertEqual(scheduler.handle(.startNow, now: Date()), .onBreak)
        let failed = expectation(description: "failure")
        // The app shows the fallback and ends the break when it is over.
        session.onFailure = {
            XCTAssertEqual(scheduler.handle(.breakEnded, now: Date()), .working(remaining: 50 * 60))
            failed.fulfill()
        }
        session.show(mode: .break, breakSeconds: 300, graceSeconds: 300)
        wait(for: [failed], timeout: 5)
    }

    func testQuitIsNotFailure() throws {
        let session = GameSession(executable: try stub("""
            echo '{"type":"ready"}'
            while read line; do case "$line" in *quit*) exit 0;; esac; done
            exit 1
            """))
        let ready = expectation(description: "ready")
        session.onEvent = { if $0 == .ready { ready.fulfill() } }
        let failed = expectation(description: "failure")
        failed.isInverted = true
        session.onFailure = { failed.fulfill() }
        session.preload()
        wait(for: [ready], timeout: 5)
        session.show(mode: .break, breakSeconds: 300, graceSeconds: 300)
        session.quit()
        wait(for: [failed], timeout: 1)
    }

    func testLocatesExecutable() throws {
        let app = folder.appendingPathComponent("Pit Stop.app")
        let helper = app.appendingPathComponent("Contents/Helpers/pitstop-game.app/Contents/MacOS/pitstop-game")
        try FileManager.default.createDirectory(
            at: helper.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data().write(to: helper)
        XCTAssertEqual(GameSession.locate(bundleURL: app, environment: [:]), helper)
        XCTAssertEqual(
            GameSession.locate(bundleURL: app, environment: ["PITSTOP_GAME": "/opt/game"]),
            URL(fileURLWithPath: "/opt/game"))
        XCTAssertNil(GameSession.locate(bundleURL: folder, environment: [:]))
    }
}

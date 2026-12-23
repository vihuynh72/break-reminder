import PitStopCore
import XCTest

final class WarmUpTests: XCTestCase {
    private let suite = "WarmUpTests-\(UUID().uuidString)"
    private let far = Phase.working(remaining: 50 * 60)
    private let farOff: TimeInterval = 48 * 60

    override func tearDown() {
        UserDefaults().removePersistentDomain(forName: suite)
    }

    private func warmUp(_ environment: [String: String] = [:]) -> WarmUp {
        WarmUp(defaults: UserDefaults(suiteName: suite)!, environment: environment)
    }

    func testWarmsEachNewBuildOnce() {
        XCTAssertTrue(warmUp().due(build: "a", phase: far, untilDimming: farOff))
        warmUp().ended(build: "a", status: 0)
        XCTAssertFalse(warmUp().due(build: "a", phase: far, untilDimming: farOff))
        XCTAssertTrue(warmUp().due(build: "b", phase: far, untilDimming: farOff))
    }

    func testRecordsOnlyAWarmUpThatReachedReady() {
        // A bad flag or pack, a shader that failed, a panic, and being killed.
        for status: Int32 in [2, 3, 101, SIGKILL] {
            warmUp().ended(build: "a", status: status)
            XCTAssertTrue(warmUp().due(build: "a", phase: far, untilDimming: farOff), "status \(status)")
        }
    }

    func testKeepsClearOfBreaks() {
        let snoozed = Phase.working(remaining: 5 * 60)
        XCTAssertTrue(warmUp().due(build: "a", phase: snoozed, untilDimming: 3 * 60))
        XCTAssertFalse(warmUp().due(build: "a", phase: snoozed, untilDimming: 3 * 60 - 1))
        for phase in [Phase.dimming(progress: 0.5), .waiting, .prompting(snoozesLeft: 2), .onBreak] {
            XCTAssertFalse(warmUp().due(build: "a", phase: phase, untilDimming: farOff), "\(phase)")
        }
        for phase in [Phase.paused(until: nil), .outsideHours] {
            XCTAssertTrue(warmUp().due(build: "a", phase: phase, untilDimming: farOff), "\(phase)")
        }
    }

    func testTurnedOffForTests() {
        XCTAssertFalse(warmUp(["PITSTOP_NO_WARM_UP": "1"]).due(build: "a", phase: far, untilDimming: farOff))
    }

    func testBuildChangesWithTheProgram() throws {
        let game = FileManager.default.temporaryDirectory.appendingPathComponent("WarmUpTests-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: game) }
        XCTAssertNil(WarmUp.build(of: game, quality: .medium))
        try Data("one".utf8).write(to: game)
        let first = try XCTUnwrap(WarmUp.build(of: game, quality: .medium))
        XCTAssertEqual(WarmUp.build(of: game, quality: .medium), first)
        try Data("another".utf8).write(to: game)
        XCTAssertNotEqual(WarmUp.build(of: game, quality: .medium), first)
    }

    func testWarmsAgainAtAnotherQuality() throws {
        let game = FileManager.default.temporaryDirectory.appendingPathComponent("WarmUpTests-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: game) }
        try Data("one".utf8).write(to: game)
        let builds = try Quality.allCases.map { try XCTUnwrap(WarmUp.build(of: game, quality: $0)) }
        warmUp().ended(build: builds[1], status: 0)
        XCTAssertEqual(
            builds.map { warmUp().due(build: $0, phase: far, untilDimming: farOff) }, [true, false, true])
    }
}

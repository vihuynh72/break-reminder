import PitStopCore
import XCTest

final class HistoryTests: XCTestCase {
    private let suite = "HistoryTests-\(UUID().uuidString)"
    private let save = FileManager.default.temporaryDirectory.appendingPathComponent("\(UUID().uuidString).json")

    override func tearDown() {
        UserDefaults().removePersistentDomain(forName: suite)
        try? FileManager.default.removeItem(at: save)
    }

    private var defaults: UserDefaults { UserDefaults(suiteName: suite)! }
    private var history: History { History(defaults: defaults, environment: ["PITSTOP_SAVE": save.path]) }

    func testIsNewOnlyOnTheFirstRun() {
        XCTAssertTrue(history.isNew)
        history.welcomed()
        XCTAssertFalse(history.isNew)
    }

    func testChangedSettingsOrASaveAreNotNew() throws {
        SettingsStore(defaults: defaults).store(Settings())
        XCTAssertFalse(history.isNew)
        defaults.removePersistentDomain(forName: suite)
        try "{}".write(to: save, atomically: true, encoding: .utf8)
        XCTAssertFalse(history.isNew)
    }

    func testDrivenOnlyOnceTheCarHasMoved() throws {
        XCTAssertFalse(history.hasDriven)
        try #"{"odometer_m":0.0}"#.write(to: save, atomically: true, encoding: .utf8)
        XCTAssertFalse(history.hasDriven)
        try #"{"odometer_m":812.5}"#.write(to: save, atomically: true, encoding: .utf8)
        XCTAssertTrue(history.hasDriven)
    }
}

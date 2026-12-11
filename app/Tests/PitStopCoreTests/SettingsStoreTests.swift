import PitStopCore
import XCTest

final class SettingsStoreTests: XCTestCase {
    private let suite = "SettingsStoreTests-\(UUID().uuidString)"
    private var store: SettingsStore!

    override func setUp() {
        store = SettingsStore(defaults: UserDefaults(suiteName: suite)!)
    }

    override func tearDown() {
        UserDefaults().removePersistentDomain(forName: suite)
    }

    func testDefaultsWhenEmpty() {
        XCTAssertEqual(store.load(), Settings())
    }

    func testSettingsSavedByAnOlderVersionGetTheDefaults() {
        let suiteDefaults = UserDefaults(suiteName: suite)!
        suiteDefaults.set(Data(#"{"strict":true}"#.utf8), forKey: "settings")
        var expected = Settings()
        expected.strict = true
        XCTAssertEqual(store.load(), expected)
        XCTAssertEqual(store.load().quality, .automatic)
    }

    func testSavedGraphicsKeepTheirValue() {
        let suiteDefaults = UserDefaults(suiteName: suite)!
        for choice in ["low", "medium", "high"] {
            suiteDefaults.set(Data(#"{"quality":"\#(choice)"}"#.utf8), forKey: "settings")
            XCTAssertEqual(store.load().quality.rawValue, choice)
        }
    }

    func testGameDefaults() {
        let game = Settings().forGame(chip: "Apple M3")
        XCTAssertEqual(game.quality, .medium)
        XCTAssertEqual(game.traffic, .real)
        XCTAssertEqual(game.volume, 1.0)
        XCTAssertTrue(game.abs && game.tractionControl && game.steerAssist && game.autoClutch)
    }

    func testClampsVolume() {
        var settings = Settings()
        settings.volume = 3
        store.store(settings)
        XCTAssertEqual(store.load().volume, 1)
    }

    func testClampsOutOfRange() {
        var settings = Settings()
        settings.interval = 10 * 60
        settings.dimDepth = 0.9
        store.store(settings)
        XCTAssertEqual(store.load().interval, 30 * 60)
        XCTAssertEqual(store.load().dimDepth, 0.6)
        settings.interval = 500 * 60
        settings.breakLength = 60
        store.store(settings)
        XCTAssertEqual(store.load().interval, 120 * 60)
        XCTAssertEqual(store.load().breakLength, 2 * 60)
    }

    func testRoundTrips() {
        var settings = Settings()
        settings.interval = 65 * 60
        settings.breakLength = 10 * 60
        settings.grace = 3 * 60
        settings.dimLead = 45
        settings.dimDepth = 0.4
        settings.strict = true
        settings.waitDuringCalls = false
        settings.workingHours = WorkingHours(days: [2, 3, 4], start: 8 * 60, end: 18 * 60)
        settings.display = .fixed(id: 2)
        settings.quality = .high
        settings.traffic = .heavy
        settings.volume = 0.4
        settings.abs = false
        settings.tractionControl = false
        settings.steerAssist = false
        settings.autoClutch = false
        store.store(settings)
        XCTAssertEqual(store.load(), settings)
    }
}

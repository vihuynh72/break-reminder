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

    func testSettingsSavedWithoutQualityGetTheDefault() {
        let suiteDefaults = UserDefaults(suiteName: suite)!
        suiteDefaults.set(Data(#"{"strict":true}"#.utf8), forKey: "settings")
        XCTAssertEqual(store.load().quality, .medium)
        XCTAssertTrue(store.load().strict)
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
        settings.quality = .low
        store.store(settings)
        XCTAssertEqual(store.load(), settings)
    }
}

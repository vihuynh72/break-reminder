import Foundation

/// What the player has done before, read from what the app and the game have saved.
public struct History {
    private static let welcomedKey = "welcomed"
    private let defaults: UserDefaults
    private let save: URL

    /// The game's save is where the game puts it: `PITSTOP_SAVE`, else under `HOME`.
    public init(
        defaults: UserDefaults = .standard, environment: [String: String] = ProcessInfo.processInfo.environment
    ) {
        self.defaults = defaults
        save =
            environment["PITSTOP_SAVE"].map { URL(fileURLWithPath: $0) }
            ?? URL(fileURLWithPath: environment["HOME"] ?? NSHomeDirectory())
            .appendingPathComponent("Library/Application Support/Pit Stop/save.json")
    }

    /// Nothing has been saved yet: the app has never run here.
    public var isNew: Bool {
        [Self.welcomedKey, SettingsStore.key, WarmUp.key].allSatisfy { defaults.object(forKey: $0) == nil }
            && !FileManager.default.fileExists(atPath: save.path)
    }

    public func welcomed() {
        defaults.set(true, forKey: Self.welcomedKey)
    }

    /// The car has been driven, so it is parked where it was left. The game saves even when
    /// it was only loaded, so the save alone does not say.
    public var hasDriven: Bool {
        let object = (try? Data(contentsOf: save)).flatMap {
            try? JSONSerialization.jsonObject(with: $0) as? [String: Any]
        }
        return (object?["odometer_m"] as? Double ?? 0) > 10
    }
}

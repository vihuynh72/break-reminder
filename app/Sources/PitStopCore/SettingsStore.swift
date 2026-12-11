import Foundation

/// Keeps `Settings` in `UserDefaults` as JSON and clamps them to the ranges in spec 5.5 on load.
public struct SettingsStore {
    private static let key = "settings"
    private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    public func load() -> Settings {
        let base = Self.object(Settings())
        let stored = defaults.data(forKey: Self.key).flatMap {
            try? JSONSerialization.jsonObject(with: $0) as? [String: Any]
        }
        // Fields missing from older saves keep their defaults.
        let merged = base.merging(stored ?? [:]) { $1 }
        guard let data = try? JSONSerialization.data(withJSONObject: merged),
              var settings = try? JSONDecoder().decode(Settings.self, from: data)
        else { return Settings() }

        let minute: TimeInterval = 60
        settings.interval = clamp((settings.interval / (5 * minute)).rounded() * 5 * minute, 30 * minute...120 * minute)
        settings.breakLength = clamp(settings.breakLength, 2 * minute...15 * minute)
        settings.grace = clamp(settings.grace, 1 * minute...10 * minute)
        settings.dimLead = clamp(settings.dimLead, 30...5 * minute)
        settings.dimDepth = clamp(settings.dimDepth, 0.1...0.6)
        settings.volume = clamp(settings.volume, 0...1)
        return settings
    }

    public func store(_ settings: Settings) {
        if let data = try? JSONEncoder().encode(settings) {
            defaults.set(data, forKey: Self.key)
        }
    }

    private static func object(_ settings: Settings) -> [String: Any] {
        let data = (try? JSONEncoder().encode(settings)) ?? Data()
        return (try? JSONSerialization.jsonObject(with: data) as? [String: Any]) ?? [:]
    }
}

private func clamp(_ value: Double, _ range: ClosedRange<Double>) -> Double {
    min(max(value, range.lowerBound), range.upperBound)
}

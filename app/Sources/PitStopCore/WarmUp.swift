import Foundation

/// When to run the game once out of sight to fill the system's shader cache: the first start of
/// a new build, or at a quality it has not run at, spends up to a minute compiling shaders, which
/// would otherwise open the next break.
public struct WarmUp {
    /// The dimming is at least this far off, so the warm-up is over before the break's game loads.
    static let clearance: TimeInterval = 3 * 60
    static let key = "warmedGame"
    private let defaults: UserDefaults
    private let environment: [String: String]

    /// For testing: `PITSTOP_NO_WARM_UP=1` turns the warm-up off.
    public init(
        defaults: UserDefaults = .standard, environment: [String: String] = ProcessInfo.processInfo.environment
    ) {
        self.defaults = defaults
        self.environment = environment
    }

    /// Names the build of the game at `game` as it runs at `quality`, which has shaders of its own.
    /// The system keeps them by the program's path, so a moved app is a new build too.
    public static func build(of game: URL, quality: Quality) -> String? {
        guard let info = try? FileManager.default.attributesOfItem(atPath: game.path),
              let size = info[.size] as? Int, let date = info[.modificationDate] as? Date
        else { return nil }
        return "\(game.path) \(size) \(date.timeIntervalSince1970) \(quality.rawValue)"
    }

    /// `build` has not been warmed, and no break, nor its dimming or prompt, is near or under way.
    public func due(build: String, phase: Phase, untilDimming: TimeInterval) -> Bool {
        guard environment["PITSTOP_NO_WARM_UP"] != "1", !warmed(build) else { return false }
        switch phase {
        case .working, .paused, .outsideHours: return untilDimming >= Self.clearance
        case .dimming, .waiting, .prompting, .onBreak: return false
        }
    }

    /// The game has been ready once as `build`, so its shaders are in the system's cache.
    public func warmed(_ build: String) -> Bool {
        build == defaults.string(forKey: Self.key)
    }

    /// The game exits 0 only once it is ready, with every shader compiled.
    public func ended(build: String, status: Int32) {
        if status == 0 { defaults.set(build, forKey: Self.key) }
    }
}

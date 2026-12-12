import CoreGraphics
import Foundation

// Messages between the menu-bar app and the game: one JSON object per line on
// the game's standard input and output. Mirrors `game/crates/core/src/ipc.rs`.

public enum GameMode: String, Codable, Sendable {
    case `break`, free
}

public enum ParkReason: String, Codable, Sendable {
    case player, autopilot, quit
}

public enum TrafficLevel: String, Codable, Sendable {
    case none, light, real, heavy
}

public enum Quality: String, Codable, CaseIterable, Sendable {
    case low, medium, high
}

public enum Gearbox: String, Codable, Sendable {
    case automatic, manual
}

public struct GameSettings: Codable, Equatable, Sendable {
    public var traffic = TrafficLevel.real
    public var volume = 1.0
    public var abs = true
    public var tractionControl = true
    public var steerAssist = true
    public var autoClutch = true
    public var quality = Quality.medium
    public var gearbox = Gearbox.automatic
    /// The car picked in Settings; `nil` leaves the game's own choice.
    public var car: String?

    public init() {}

    enum CodingKeys: String, CodingKey {
        case traffic, volume, abs, quality, gearbox, car
        case tractionControl = "traction_control"
        case steerAssist = "steer_assist"
        case autoClutch = "auto_clutch"
    }
}

/// A car the player can choose, from the game's catalogue.
public struct CarChoice: Decodable, Equatable, Sendable {
    public let id: String
    public let name: String
    let fixture: Bool?

    public init(id: String, name: String) {
        self.id = id
        self.name = name
        fixture = nil
    }
}

/// The game's list of cars, `assets/cars/cars.json`, the one the game itself
/// is built with.
public enum CarCatalogue {
    /// The cars the player can choose in the game at `game` (its program),
    /// in order; none if it cannot be read.
    public static func load(game: URL?) -> [CarChoice] {
        guard let folder = game?.deletingLastPathComponent() else { return [] }
        // Inside the game's bundle beside its Contents/MacOS, or in the repo
        // beside game/target/debug when developing. The path is worked out in
        // the name, so it holds where a folder on the way up was never made.
        for assets in ["../Resources/assets", "../../../assets"] {
            let url = folder.appendingPathComponent(assets).appendingPathComponent("cars/cars.json")
                .standardized
            if let data = try? Data(contentsOf: url) { return parse(data) }
        }
        return []
    }

    public static func parse(_ data: Data) -> [CarChoice] {
        let cars = (try? JSONDecoder().decode([CarChoice].self, from: data)) ?? []
        return cars.filter { $0.fixture != true }
    }
}

/// Where the game's window goes, in global points as `NSScreen.frame` gives them.
public struct GamePlace: Equatable, Sendable {
    public var frame: CGRect
    /// `frame` is a whole display, to cover above its menu bar and Dock. Otherwise it is an
    /// ordinary window's.
    public var cover: Bool

    public init(frame: CGRect, cover: Bool) {
        self.frame = frame
        self.cover = cover
    }
}

public enum ToGame: Equatable, Sendable {
    case show(mode: GameMode, breakSeconds: Int, graceSeconds: Int, place: GamePlace? = nil)
    case settings(GameSettings)
    case quit

    /// The message as one line of JSON, without the trailing newline.
    public func line() throws -> String {
        var object: [String: Any]
        switch self {
        case let .show(mode, breakSeconds, graceSeconds, place):
            object = [
                "type": "show", "mode": mode.rawValue,
                "break_seconds": breakSeconds, "grace_seconds": graceSeconds,
            ]
            if let place {
                object["place"] = [
                    "x": place.frame.minX, "y": place.frame.minY,
                    "width": place.frame.width, "height": place.frame.height, "cover": place.cover,
                ]
            }
        case let .settings(settings):
            let encoded = try JSONEncoder().encode(settings)
            object = try JSONSerialization.jsonObject(with: encoded) as? [String: Any] ?? [:]
            object["type"] = "settings"
        case .quit:
            object = ["type": "quit"]
        }
        let data = try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
        return String(decoding: data, as: UTF8.self)
    }
}

public enum FromGame: Equatable, Sendable {
    /// How far loading has come, 0 to 1.
    case loading(done: Double)
    case ready
    case parked(reason: ParkReason)
    case exiting

    /// Parses one line from the game. Anything else the game prints gives `nil`.
    public init?(line: String) {
        struct Wire: Decodable {
            let type: String
            let reason: ParkReason?
            let done: Double?
        }
        guard let wire = try? JSONDecoder().decode(Wire.self, from: Data(line.utf8)) else {
            return nil
        }
        switch (wire.type, wire.reason) {
        case ("loading", _): self = .loading(done: wire.done ?? 0)
        case ("ready", _): self = .ready
        case let ("parked", reason?): self = .parked(reason: reason)
        case ("exiting", _): self = .exiting
        default: return nil
        }
    }
}

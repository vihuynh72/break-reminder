import CoreGraphics
import Foundation

/// The app's settings, with the defaults from spec 5.5. Times are in seconds.
public struct Settings: Codable, Equatable, Sendable {
    public var interval: TimeInterval = 50 * 60
    public var breakLength: TimeInterval = 5 * 60
    /// How long the player may keep driving after the break before the autopilot takes over.
    public var grace: TimeInterval = 5 * 60
    public var dimLead: TimeInterval = 2 * 60
    /// Brightness at full dim, as a fraction of normal.
    public var dimDepth = 0.25
    /// Removes Skip and allows one snooze.
    public var strict = false
    /// Hold the break while the camera or microphone is in use or the display is kept awake.
    public var waitDuringCalls = true
    /// `nil` means always.
    public var workingHours: WorkingHours?
    public var display = GameDisplay.pointer
    public var quality = GraphicsChoice.automatic
    public var traffic = TrafficLevel.real
    /// 0 to 1.
    public var volume = 1.0
    public var abs = true
    public var tractionControl = true
    public var steerAssist = true
    public var autoClutch = true
    public var gearbox = Gearbox.automatic
    /// The car picked here; `nil` until one is, which leaves the game's choice.
    public var car: String?

    public static let snoozeLength: TimeInterval = 5 * 60
    public static let snoozes = 2

    public init() {}

    /// What the game is told before each break.
    public func forGame(chip: String = Chip.name) -> GameSettings {
        var game = GameSettings()
        game.traffic = traffic
        game.volume = volume
        game.abs = abs
        game.tractionControl = tractionControl
        game.steerAssist = steerAssist
        game.autoClutch = autoClutch
        game.gearbox = gearbox
        game.car = car
        game.quality = quality.resolved(chip: chip)
        return game
    }
}

public struct WorkingHours: Codable, Equatable, Sendable {
    /// Calendar weekdays, 1 is Sunday.
    public var days: Set<Int>
    /// Minutes after midnight. `end` before `start` runs past midnight.
    public var start: Int
    public var end: Int

    public init(days: Set<Int> = Set(1...7), start: Int, end: Int) {
        self.days = days
        self.start = start
        self.end = end
    }

    public func contains(_ date: Date, calendar: Calendar = .current) -> Bool {
        let parts = calendar.dateComponents([.weekday, .hour, .minute], from: date)
        let minute = parts.hour! * 60 + parts.minute!
        let inHours = start <= end ? (start..<end).contains(minute) : minute >= start || minute < end
        return days.contains(parts.weekday!) && inHours
    }
}

/// Where the game shows during a break.
public enum GameDisplay: Codable, Hashable, Sendable {
    /// The display with the pointer.
    case pointer
    case fixed(id: UInt32)
    case window

    /// The display the game uses: the chosen one while it is connected, else the one with the
    /// pointer, else the first.
    public func screen(among screens: [DisplayFrame], pointer: CGPoint) -> DisplayFrame? {
        if case let .fixed(id) = self, let chosen = screens.first(where: { $0.id == id }) { return chosen }
        // Closed on every side: at the top edge the pointer's y equals the frame's maxY.
        let under = screens.first {
            ($0.frame.minX...$0.frame.maxX).contains(pointer.x) && ($0.frame.minY...$0.frame.maxY).contains(pointer.y)
        }
        return under ?? screens.first
    }

    /// The whole display, or for `.window` a 1280 by 800 point window, smaller if it must be,
    /// in the middle of the display's free area.
    public func place(on screen: DisplayFrame) -> GamePlace {
        guard self == .window else { return GamePlace(frame: screen.frame, cover: true) }
        let area = screen.visibleFrame
        let fit = min(1, area.width * 0.9 / 1280, area.height * 0.9 / 800)
        let size = CGSize(width: (1280 * fit).rounded(), height: (800 * fit).rounded())
        let origin = CGPoint(x: (area.midX - size.width / 2).rounded(), y: (area.midY - size.height / 2).rounded())
        return GamePlace(frame: CGRect(origin: origin, size: size), cover: false)
    }
}

/// One display as `NSScreen` gives it, in global points.
public struct DisplayFrame: Equatable, Sendable {
    public var id: UInt32
    public var frame: CGRect
    /// The frame less the menu bar and the Dock.
    public var visibleFrame: CGRect

    public init(id: UInt32, frame: CGRect, visibleFrame: CGRect) {
        self.id = id
        self.frame = frame
        self.visibleFrame = visibleFrame
    }
}

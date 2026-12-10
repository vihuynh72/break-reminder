import Foundation

/// What the Mac can tell about whether the user is at it.
public struct PresenceSample: Equatable, Sendable {
    /// Seconds since the last keyboard, mouse or trackpad input.
    public var idleSeconds: TimeInterval
    public var screenLocked: Bool
    /// Some app (a video player, a call) is keeping the display from sleeping.
    public var displayHeldAwake: Bool
    public var cameraOrMicInUse: Bool

    public init(
        idleSeconds: TimeInterval, screenLocked: Bool, displayHeldAwake: Bool,
        cameraOrMicInUse: Bool
    ) {
        self.idleSeconds = idleSeconds
        self.screenLocked = screenLocked
        self.displayHeldAwake = displayHeldAwake
        self.cameraOrMicInUse = cameraOrMicInUse
    }
}

public protocol PresenceSource {
    func sample() -> PresenceSample
}

/// A process's request to keep the display awake.
public struct DisplayHold: Equatable, Sendable {
    public var pid: pid_t
    public var onBehalfOf: pid_t?
    public var executablePath: String?
    public var processName: String

    public init(pid: pid_t, onBehalfOf: pid_t?, executablePath: String?, processName: String) {
        self.pid = pid
        self.onBehalfOf = onBehalfOf
        self.executablePath = executablePath
        self.processName = processName
    }
}

public struct FrontApp: Equatable, Sendable {
    public var pid: pid_t
    public var bundlePath: String?

    public init(pid: pid_t, bundlePath: String?) {
        self.pid = pid
        self.bundlePath = bundlePath
    }
}

/// Whether a hold belongs to the app in front, so keep-awake tools in the background do not count.
/// Browser and Electron helpers live inside their app's bundle; WebKit helpers live in the system.
public func frontAppHoldsDisplay(_ holds: [DisplayHold], front: FrontApp) -> Bool {
    holds.contains { hold in
        hold.pid == front.pid || hold.onBehalfOf == front.pid
            || front.bundlePath.map { hold.executablePath?.hasPrefix($0 + "/") ?? false } ?? false
            || hold.processName.hasPrefix("com.apple.WebKit.")
    }
}

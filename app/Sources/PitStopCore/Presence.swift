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

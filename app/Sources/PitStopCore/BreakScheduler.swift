import Foundation

public enum Phase: Equatable, Sendable {
    /// Counting down active time.
    case working(remaining: TimeInterval)
    /// Fading toward the dim depth, 0 to 1.
    case dimming(progress: Double)
    case prompting(snoozesLeft: Int)
    /// The break is due but held by a call or an app keeping the display awake.
    case waiting
    case onBreak
    /// `nil` means until resumed.
    case paused(until: Date?)
    case outsideHours
}

public struct SchedulerInput: Sendable {
    public var now: Date
    public var idleSeconds: TimeInterval
    public var screenLocked: Bool
    public var displayHeldAwake: Bool
    public var cameraOrMicInUse: Bool

    public init(
        now: Date, idleSeconds: TimeInterval, screenLocked: Bool, displayHeldAwake: Bool,
        cameraOrMicInUse: Bool
    ) {
        self.now = now
        self.idleSeconds = idleSeconds
        self.screenLocked = screenLocked
        self.displayHeldAwake = displayHeldAwake
        self.cameraOrMicInUse = cameraOrMicInUse
    }

    public init(sample: PresenceSample, now: Date) {
        self.init(
            now: now, idleSeconds: sample.idleSeconds, screenLocked: sample.screenLocked,
            displayHeldAwake: sample.displayHeldAwake, cameraOrMicInUse: sample.cameraOrMicInUse)
    }
}

public enum UserAction: Equatable, Sendable {
    /// From the prompt.
    case startBreak
    case snooze
    case skip
    /// `nil` pauses until `resume`.
    case pause(TimeInterval?)
    case resume
    /// "Start break now" from the menu.
    case startNow
    case breakEnded
}

public struct Stats: Equatable, Sendable {
    public var taken = 0
    public var skipped = 0
}

/// The break timer. It reads the clock only from its inputs, so tests drive it.
public final class BreakScheduler {
    static let idleLimit: TimeInterval = 2 * 60
    static let holdFade: TimeInterval = 30
    static let snoozeLead: TimeInterval = 60

    private enum State: Equatable {
        case counting, waiting, fading(since: Date), prompting, onBreak, paused(until: Date?)
    }

    public var settings: Settings {
        didSet { remaining = min(remaining, settings.interval) }
    }
    public private(set) var stats = Stats()
    private var state = State.counting
    /// Active time left before the break is due.
    public private(set) var remaining: TimeInterval
    private var snoozesUsed = 0
    private var held = false
    private var lastTick: Date
    private var lockedSince: Date?

    public init(settings: Settings, now: Date) {
        self.settings = settings
        remaining = settings.interval
        lastTick = now
    }

    public func tick(_ input: SchedulerInput) -> Phase {
        let now = input.now
        let gap = max(0, now.timeIntervalSince(lastTick))
        lockedSince = input.screenLocked ? (lockedSince ?? lastTick) : nil
        lastTick = now
        held = settings.waitDuringCalls && (input.displayHeldAwake || input.cameraOrMicInUse)
        let present = !input.screenLocked
            && (input.idleSeconds < Self.idleLimit || input.displayHeldAwake)
        let lockedFor = lockedSince.map { now.timeIntervalSince($0) } ?? 0
        // A gap between ticks means the Mac was asleep.
        let away = max(gap, present ? 0 : max(input.idleSeconds, lockedFor))

        switch state {
        case .onBreak:
            if gap >= settings.breakLength { restart() }
        case .paused:
            if away >= settings.breakLength { restart(keepState: true) }
        default:
            if away >= settings.breakLength { restart() }
        }

        if settings.workingHours?.contains(now) ?? true {
            switch state {
            case .counting:
                if present && gap < Self.idleLimit { remaining = max(0, remaining - gap) }
                if remaining == 0 { state = held ? .waiting : .prompting }
            case .waiting where !held:
                state = .fading(since: now)
            case .fading where held:
                state = .waiting
            case let .fading(since) where now.timeIntervalSince(since) >= Self.holdFade:
                state = .prompting
            default:
                break
            }
        }
        if case let .paused(until?) = state, now >= until { state = .counting }
        return phase(now)
    }

    public func handle(_ action: UserAction, now: Date) -> Phase {
        switch (action, state) {
        case (.startBreak, .prompting):
            state = .onBreak
            stats.taken += 1
        case (.startNow, _) where state != .onBreak:
            state = .onBreak
            stats.taken += 1
        case (.snooze, .prompting) where snoozesUsed < maxSnoozes:
            snoozesUsed += 1
            remaining = Settings.snoozeLength
            state = .counting
        case (.skip, .counting), (.skip, .waiting), (.skip, .fading), (.skip, .prompting):
            guard !settings.strict else { break }
            stats.skipped += 1
            restart()
        case let (.pause(duration), _) where state != .onBreak:
            state = .paused(until: duration.map { now + $0 })
        case (.resume, .paused):
            state = .counting
        case (.breakEnded, .onBreak):
            restart()
        default:
            break
        }
        return phase(now)
    }

    private var maxSnoozes: Int { settings.strict ? 1 : Settings.snoozes }

    private func restart(keepState: Bool = false) {
        remaining = settings.interval
        snoozesUsed = 0
        if !keepState { state = .counting }
    }

    private func phase(_ now: Date) -> Phase {
        switch state {
        case .onBreak:
            return .onBreak
        case let .paused(until):
            return .paused(until: until)
        case _ where !(settings.workingHours?.contains(now) ?? true):
            return .outsideHours
        case .counting:
            let lead = snoozesUsed > 0 ? Self.snoozeLead : settings.dimLead
            return remaining <= lead && !held
                ? .dimming(progress: 1 - remaining / lead) : .working(remaining: remaining)
        case .waiting:
            return .waiting
        case let .fading(since):
            return .dimming(progress: min(1, now.timeIntervalSince(since) / Self.holdFade))
        case .prompting:
            return .prompting(snoozesLeft: maxSnoozes - snoozesUsed)
        }
    }
}

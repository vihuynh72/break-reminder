import AppKit
import PitStopCore

/// The car icon with the time left, and the app's menu.
@MainActor
final class StatusItemController {
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    private let startNow: NSMenuItem
    private let back: NSMenuItem
    private let pause: NSMenuItem
    private let resume: NSMenuItem
    private let skip: NSMenuItem

    /// `onBack` brings the break's drive to the front again.
    init(
        onAction: @escaping (UserAction) -> Void, onBack: @escaping () -> Void, onSettings: @escaping () -> Void,
        onCredits: @escaping () -> Void
    ) {
        item.button?.image = NSImage(systemSymbolName: "car.fill", accessibilityDescription: "Pit Stop")
        item.button?.imagePosition = .imageLeading
        startNow = ActionItem("Start break now") { onAction(.startNow) }
        back = ActionItem("Back to the drive", onBack)
        pause = NSMenuItem(title: "Pause", action: nil, keyEquivalent: "")
        pause.submenu = NSMenu()
        pause.submenu?.items = [
            ActionItem("For 30 minutes") { onAction(.pause(30 * 60)) },
            ActionItem("For 1 hour") { onAction(.pause(60 * 60)) },
            ActionItem("Until tomorrow") {
                let calendar = Calendar.current
                let tomorrow = calendar.date(byAdding: .day, value: 1, to: calendar.startOfDay(for: Date()))!
                onAction(.pause(tomorrow.timeIntervalSinceNow))
            },
        ]
        resume = ActionItem("Resume") { onAction(.resume) }
        skip = ActionItem("Skip next break") { onAction(.skip) }
        let menu = NSMenu()
        menu.autoenablesItems = false
        menu.items = [
            startNow, back, pause, resume, skip, .separator(),
            ActionItem("Settings…", onSettings),
            ActionItem("Credits", onCredits),
            ActionItem("Quit Pit Stop") { NSApp.terminate(nil) },
        ]
        item.menu = menu
    }

    func show(_ phase: Phase, remaining: TimeInterval, strict: Bool) {
        item.button?.title = Self.title(phase, remaining: remaining)
        var paused = false
        if case .paused = phase { paused = true }
        // During a break the menu offers the way back to it, and nothing that waits for the next.
        let onBreak = phase == .onBreak
        startNow.isHidden = onBreak
        back.isHidden = !onBreak
        pause.isHidden = paused || onBreak
        resume.isHidden = !paused
        skip.isHidden = strict || onBreak
    }

    /// Minutes left while working, a countdown while dimming, then "due".
    nonisolated static func title(_ phase: Phase, remaining: TimeInterval) -> String {
        let seconds = Int(remaining.rounded(.up))
        switch phase {
        case .working: return "\((seconds + 59) / 60)m"
        case .dimming where seconds > 0: return String(format: "%d:%02d", seconds / 60, seconds % 60)
        case .dimming, .waiting, .prompting: return "due"
        case .onBreak: return "break"
        case .paused: return "paused"
        case .outsideHours: return ""
        }
    }
}

private final class ActionItem: NSMenuItem {
    private let handler: () -> Void

    init(_ title: String, _ handler: @escaping () -> Void) {
        self.handler = handler
        super.init(title: title, action: #selector(run), keyEquivalent: "")
        target = self
    }

    required init(coder: NSCoder) { fatalError("not used") }

    @objc private func run() { handler() }
}

import AppKit
import os
import PitStopCore
import SwiftUI

let log = Logger(subsystem: "PitStop", category: "app")

/// SwiftUI also has a `Settings`.
typealias Settings = PitStopCore.Settings

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let store = SettingsStore()
    private let presence: PresenceSource =
        ProcessInfo.processInfo.environment["PITSTOP_ASSUME_PRESENT"] == "1" ? AlwaysPresent() : SystemPresence()
    private let overlay = DimOverlay()
    private let prompt = PromptPanel()
    private let game = GameSession.locate().map { GameSession(executable: $0) }
    private let blackouts = BlackoutWindows()
    private let fallback = FallbackBreak()
    private var breakEnd = Date()
    private var scheduler: BreakScheduler!
    private var status: StatusItemController!
    private var settingsWindow: NSWindow?
    private var timer: Timer?
    private var phase: Phase?

    func applicationDidFinishLaunching(_ notification: Notification) {
        scheduler = BreakScheduler(settings: Self.withOverrides(store.load()), now: Date())
        overlay.depth = scheduler.settings.dimDepth
        status = StatusItemController(
            onAction: { [unowned self] in act($0) }, onSettings: { [unowned self] in openSettings() })
        game?.onEvent = { [unowned self] event in
            if event != .ready { act(.breakEnded) }
        }
        game?.onFailure = { [unowned self] in
            act(.breakEnded)
            showFallback()
        }
        let timer = Timer(timeInterval: 1, repeats: true) { [unowned self] _ in
            MainActor.assumeIsolated { tick() }
        }
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
        tick()
        if Self.startsBreakNow(CommandLine.arguments) { act(.startNow) }
    }

    /// `--start-break-now` starts a break as soon as the app has launched, so a script can start one.
    nonisolated static func startsBreakNow(_ arguments: [String]) -> Bool {
        arguments.dropFirst().contains("--start-break-now")
    }

    func applicationWillTerminate(_ notification: Notification) {
        game?.quit()
    }

    private func tick() {
        render(scheduler.tick(SchedulerInput(sample: presence.sample(), now: Date())))
    }

    private func act(_ action: UserAction) {
        render(scheduler.handle(action, now: Date()))
    }

    private func render(_ new: Phase) {
        status.show(new, remaining: scheduler.remaining, strict: scheduler.settings.strict)
        switch new {
        case let .dimming(progress): overlay.set(level: progress)
        case .prompting: overlay.set(level: 1)
        default: overlay.set(level: 0)
        }
        if case let .prompting(snoozesLeft) = new {
            if new != phase {
                prompt.show(snoozesLeft: snoozesLeft, strict: scheduler.settings.strict) { [unowned self] in
                    act($0)
                }
            }
        } else {
            prompt.hide()
        }
        switch new {
        case .dimming, .waiting, .prompting: game?.preload()
        case .onBreak: if phase != .onBreak { startBreak() }
        case let .working(remaining) where remaining <= Settings.snoozeLength: break
        // Also covers the Mac sleeping through a break.
        default: game?.quit()
        }
        if phase == .onBreak && new != .onBreak { endBreakScreens() }
        if new != phase { log.info("phase \(String(describing: new), privacy: .public)") }
        phase = new
    }

    private func startBreak() {
        let settings = scheduler.settings
        breakEnd = Date() + settings.breakLength
        if settings.display != .window { blackouts.show(until: breakEnd, except: gameDisplay()) }
        if let game {
            var forGame = GameSettings()
            forGame.quality = settings.quality
            game.show(
                mode: .break, breakSeconds: Int(settings.breakLength), graceSeconds: Int(settings.grace),
                settings: forGame)
        } else {
            showFallback()
        }
    }

    /// The rest of the break without the game.
    private func showFallback() {
        guard breakEnd > Date() else { return }
        let display = gameDisplay()
        if scheduler.settings.display != .window { blackouts.show(until: breakEnd, except: display) }
        let frame = ScreenWindows.all().first { $0.id == display }?.frame ?? NSScreen.main?.frame ?? .zero
        fallback.show(until: breakEnd, on: frame) { [unowned self] in
            endBreakScreens()
            act(.breakEnded)
        }
    }

    private func endBreakScreens() {
        fallback.hide()
        blackouts.hide()
    }

    private func gameDisplay() -> CGDirectDisplayID? {
        switch scheduler.settings.display {
        case .pointer: ScreenWindows.all().first { $0.frame.contains(NSEvent.mouseLocation) }?.id
        case let .fixed(id): id
        case .window: nil
        }
    }

    private func openSettings() {
        if settingsWindow == nil {
            let view = SettingsView(settings: store.load()) { [unowned self] settings in
                store.store(settings)
                scheduler.settings = Self.withOverrides(store.load())
                overlay.depth = scheduler.settings.dimDepth
            }
            let window = NSWindow(contentViewController: NSHostingController(rootView: view))
            window.title = "Pit Stop Settings"
            window.isReleasedWhenClosed = false
            window.center()
            settingsWindow = window
        }
        NSApp.activate()
        settingsWindow?.makeKeyAndOrderFront(nil)
    }

    /// For testing: `PITSTOP_INTERVAL_SECONDS` and `PITSTOP_DIM_LEAD_SECONDS` replace the saved values,
    /// and `PITSTOP_ASSUME_PRESENT=1` reports an active, unlocked user with no holds.
    private static func withOverrides(_ settings: Settings) -> Settings {
        var settings = settings
        let environment = ProcessInfo.processInfo.environment
        if let seconds = environment["PITSTOP_INTERVAL_SECONDS"].flatMap(TimeInterval.init) {
            settings.interval = seconds
        }
        if let seconds = environment["PITSTOP_DIM_LEAD_SECONDS"].flatMap(TimeInterval.init) {
            settings.dimLead = seconds
        }
        return settings
    }
}

private struct AlwaysPresent: PresenceSource {
    func sample() -> PresenceSample {
        PresenceSample(idleSeconds: 0, screenLocked: false, displayHeldAwake: false, cameraOrMicInUse: false)
    }
}

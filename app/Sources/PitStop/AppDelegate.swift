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
    private let presence = SystemPresence()
    private let overlay = DimOverlay()
    private let prompt = PromptPanel()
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
        let timer = Timer(timeInterval: 1, repeats: true) { [unowned self] _ in
            MainActor.assumeIsolated { tick() }
        }
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
        tick()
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
        if new != phase { log.info("phase \(String(describing: new), privacy: .public)") }
        phase = new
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

    /// For testing: `PITSTOP_INTERVAL_SECONDS` and `PITSTOP_DIM_LEAD_SECONDS` replace the saved values.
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

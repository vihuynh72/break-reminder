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
    private let warmUp = WarmUp()
    private let history = History()
    private let blackouts = BlackoutWindows()
    private let fallback = FallbackBreak()
    private var breakEnd = Date()
    /// Where this break's game shows, chosen as it starts.
    private var breakScreen: DisplayFrame?
    /// The app in front when the break started, to get the keys back after it.
    private var before: NSRunningApplication?
    /// The player switched from the break's game to another app.
    private var gameAway = false
    private var scheduler: BreakScheduler!
    private var status: StatusItemController!
    private var settingsWindow: NSWindow?
    private var creditsWindow: NSWindow?
    private var welcomeWindow: NSWindow?
    private var timer: Timer?
    private var ticks = 0
    private var phase: Phase?

    func applicationDidFinishLaunching(_ notification: Notification) {
        scheduler = BreakScheduler(settings: Self.withOverrides(store.load()), now: Date())
        overlay.depth = scheduler.settings.dimDepth
        status = StatusItemController(
            onAction: { [unowned self] in act($0) },
            // Only the active app can hand over to the game; once active it does so again
            // (`applicationDidBecomeActive`).
            onBack: { [unowned self] in
                NSApp.activate()
                yieldToGame()
            },
            onSettings: { [unowned self] in openSettings() },
            onCredits: { [unowned self] in openCredits() })
        NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
        ) { [unowned self] note in
            let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            MainActor.assumeIsolated { switched(to: app) }
        }
        game?.onEvent = { [unowned self] event in
            if event != .ready { return act(.breakEnded) }
            // Loading for a break fills the shader cache just as a warm-up does.
            if let gameBuild { warmUp.ended(build: gameBuild, status: 0) }
        }
        blackouts.progress.onCancel = { [unowned self] in
            game?.cancelShow()
            act(.breakEnded)
        }
        game?.onFailure = { [unowned self] in showFallback() }
        game?.onProgress = { [unowned self] in blackouts.progress.done = $0 }
        game?.willShow = { [unowned self] in yieldToGame() }
        let timer = Timer(timeInterval: 1, repeats: true) { [unowned self] _ in
            MainActor.assumeIsolated { tick() }
        }
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
        tick()
        if Self.startsBreakNow(CommandLine.arguments) {
            act(.startNow)
        } else if history.isNew {
            showWelcome()
        }
        warmUpIfDue()
    }

    /// The game's build at the quality chosen, as its warm-up is remembered.
    private var gameBuild: String? {
        game.flatMap { WarmUp.build(of: $0.executable, quality: scheduler.settings.quality.resolved()) }
    }

    /// A new build of the game, or one at another quality, spends up to a minute compiling shaders
    /// on its first start, so it is run once out of sight to fill the system's cache before a break.
    private func warmUpIfDue() {
        guard let game, let phase, let build = gameBuild,
              warmUp.due(build: build, phase: phase, untilDimming: scheduler.remaining - scheduler.settings.dimLead)
        else { return }
        log.info("warming the game's shaders")
        game.warm(quality: scheduler.settings.quality.resolved()) { [warmUp] status in
            log.log(level: status == 0 ? .info : .error, "the game's warm-up ended with status \(status)")
            warmUp.ended(build: build, status: status)
        }
    }

    /// `--start-break-now` starts a break as soon as the app has launched, so a script can start one.
    nonisolated static func startsBreakNow(_ arguments: [String]) -> Bool {
        arguments.dropFirst().contains("--start-break-now")
    }

    /// For testing: `PITSTOP_PROMPT_ANSWER` set to start, snooze or skip answers the prompt a
    /// second after it shows.
    nonisolated static func promptAnswer(_ environment: [String: String]) -> UserAction? {
        switch environment["PITSTOP_PROMPT_ANSWER"] {
        case "start": .startBreak
        case "snooze": .snooze
        case "skip": .skip
        default: nil
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        game?.quit()
    }

    /// The app becomes active after Start, which may come before or after the game is told to
    /// show; macOS may also make it active again when the game exits.
    func applicationDidBecomeActive(_ notification: Notification) {
        if phase == .onBreak { yieldToGame() } else { giveFocusBack() }
    }

    /// macOS lets the game make itself active only when the active app yields to it. The game
    /// keeps asking for a few seconds after it shows; back from another app, it is brought forward.
    private func yieldToGame() {
        log.info("letting the game take over, app active \(NSApp.isActive), game away \(self.gameAway)")
        guard let pid = game?.processIdentifier, let app = NSRunningApplication(processIdentifier: pid) else { return }
        NSApp.yieldActivation(to: app)
        if gameAway { app.activate(from: .current, options: []) }
    }

    /// During a break the player may switch to any app: the blackouts step aside while another
    /// app is in front, and come back with the game. The game pauses the drive itself.
    private func switched(to app: NSRunningApplication?) {
        guard phase == .onBreak, let app, app.processIdentifier != getpid() else { return }
        let away = app.processIdentifier != game?.processIdentifier
        guard away != gameAway else { return }
        gameAway = away
        log.info("switched to \(app.localizedName ?? "-", privacy: .public) during the break")
        blackouts.cover(!away)
    }

    /// The app is active only to hand the keys to the game, so after the break it hands them back.
    private func giveFocusBack() {
        guard NSApp.isActive, phase != .onBreak, settingsWindow?.isVisible != true,
              creditsWindow?.isVisible != true,
              welcomeWindow?.isVisible != true, let before else { return }
        self.before = nil
        NSApp.yieldActivation(to: before)
        before.activate(from: .current, options: [])
    }

    private func tick() {
        ticks += 1
        guard ticks % Self.secondsPerTick(phase, dimLead: scheduler.settings.dimLead) == 0 else { return }
        render(scheduler.tick(SchedulerInput(sample: presence.sample(), now: Date())))
    }

    /// Presence is read every second near a break, and every 5 seconds while it is far off,
    /// paused or outside working hours: asking other processes about calls and videos is
    /// most of what the app costs, and the scheduler counts the time in between.
    nonisolated static func secondsPerTick(_ phase: Phase?, dimLead: TimeInterval) -> Int {
        switch phase {
        case let .working(remaining) where remaining > dimLead + 15: 5
        case .paused, .outsideHours: 5
        default: 1
        }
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
                let line = PromptPanel.line(
                    hasDriven: history.hasDriven, breakLength: scheduler.settings.breakLength)
                prompt.show(line: line, snoozesLeft: snoozesLeft, strict: scheduler.settings.strict) {
                    [unowned self] in
                    act($0)
                }
                if let answer = Self.promptAnswer(ProcessInfo.processInfo.environment) {
                    DispatchQueue.main.asyncAfter(deadline: .now() + 1) { [unowned self] in act(answer) }
                }
            }
        } else {
            prompt.hide()
        }
        switch new {
        case .dimming, .waiting, .prompting: game?.preload(settings: scheduler.settings.forGame())
        case .onBreak: if phase != .onBreak { startBreak() }
        case let .working(remaining) where remaining <= Settings.snoozeLength: break
        // A load, or the warm-up, is left to finish: the first one after an install compiles the
        // game's shaders, which takes over half a minute. Also covers the Mac sleeping through a break.
        default: if game?.loading != true { game?.quit() }
        }
        let breakOver = phase == .onBreak && new != .onBreak
        if new != phase { log.info("phase \(String(describing: new), privacy: .public)") }
        phase = new
        if breakOver {
            fallback.hide()
            blackouts.hide()
            giveFocusBack()
        }
    }

    private func startBreak() {
        let settings = scheduler.settings
        let end = Date() + settings.breakLength
        breakEnd = end
        gameAway = false
        breakScreen = settings.display.screen(among: Self.displays(), pointer: NSEvent.mouseLocation)
        blackouts.progress.firstLoad = gameBuild.map { !warmUp.warmed($0) } ?? false
        if settings.display != .window { blackouts.show(until: breakEnd, game: breakScreen?.id) }
        // The click on Start lets the app become active, and only the active app can let the
        // game take over (`yieldToGame`).
        before = NSWorkspace.shared.frontmostApplication.flatMap { $0 == .current ? nil : $0 }
        NSApp.activate()
        if let game {
            game.show(
                mode: .break, breakSeconds: Int(settings.breakLength), graceSeconds: Int(settings.grace),
                place: breakScreen.map(settings.display.place(on:)), settings: settings.forGame())
        } else {
            showFallback()
        }
        // A game that stops answering must not hold the screen. By then it has had the time to
        // get ready, the grace and the autopilot.
        DispatchQueue.main.asyncAfter(deadline: .now() + settings.breakLength + settings.grace + 60) {
            [unowned self] in
            guard phase == .onBreak, breakEnd == end else { return }
            log.error("the game did not end the break; stopping it")
            game?.quit()
            act(.breakEnded)
        }
    }

    /// The rest of the break without the game. The break ends with it.
    private func showFallback() {
        guard breakEnd > Date() else { return act(.breakEnded) }
        if scheduler.settings.display != .window { blackouts.show(until: breakEnd, game: breakScreen?.id) }
        fallback.show(until: breakEnd, on: breakScreen?.frame ?? NSScreen.main?.frame ?? .zero) { [unowned self] in
            act(.breakEnded)
        }
    }

    private static func displays() -> [DisplayFrame] {
        NSScreen.screens.map {
            let number = $0.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber
            return DisplayFrame(id: number?.uint32Value ?? 0, frame: $0.frame, visibleFrame: $0.visibleFrame)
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

    private func showWelcome() {
        history.welcomed()
        let view = WelcomeView(
            minutes: Int(scheduler.settings.interval / 60), login: SystemLoginItem(),
            onDrive: { [unowned self] in
                welcomeWindow?.close()
                act(.startNow)
            },
            onLater: { [unowned self] in welcomeWindow?.close() })
        let window = NSWindow(contentViewController: NSHostingController(rootView: view))
        window.title = "Pit Stop"
        window.styleMask = [.titled, .closable]
        window.isReleasedWhenClosed = false
        window.center()
        welcomeWindow = window
        NSApp.activate()
        window.makeKeyAndOrderFront(nil)
    }

    private func openCredits() {
        let window = creditsWindow ?? Credits.window(resources: Bundle.main.resourceURL)
        creditsWindow = window
        NSApp.activate()
        window.makeKeyAndOrderFront(nil)
    }

    /// For testing: `PITSTOP_INTERVAL_SECONDS`, `PITSTOP_DIM_LEAD_SECONDS`, `PITSTOP_BREAK_SECONDS`,
    /// `PITSTOP_GRACE_SECONDS` and `PITSTOP_VOLUME` (0 to 1) replace the saved values, past their
    /// usual limits, and `PITSTOP_ASSUME_PRESENT=1` reports an active, unlocked user with no holds.
    nonisolated static func withOverrides(
        _ settings: Settings, environment: [String: String] = ProcessInfo.processInfo.environment
    ) -> Settings {
        var settings = settings
        let keys: [(String, WritableKeyPath<Settings, Double>)] = [
            ("PITSTOP_INTERVAL_SECONDS", \.interval), ("PITSTOP_DIM_LEAD_SECONDS", \.dimLead),
            ("PITSTOP_BREAK_SECONDS", \.breakLength), ("PITSTOP_GRACE_SECONDS", \.grace),
            ("PITSTOP_VOLUME", \.volume),
        ]
        for (name, key) in keys {
            if let value = environment[name].flatMap(Double.init) { settings[keyPath: key] = value }
        }
        return settings
    }
}

private struct AlwaysPresent: PresenceSource {
    func sample() -> PresenceSample {
        PresenceSample(idleSeconds: 0, screenLocked: false, displayHeldAwake: false, cameraOrMicInUse: false)
    }
}

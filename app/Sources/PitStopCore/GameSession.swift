import Foundation

/// Runs the game as a child process and talks to it in lines of JSON over its standard input
/// and output. Use it from the main queue; callbacks arrive there too.
public final class GameSession {
    /// Every message but `loading`, which goes to `onProgress`.
    public var onEvent: (FromGame) -> Void = { _ in }
    /// How far the game has loaded, 0 to 1; 0 as it starts.
    public var onProgress: (Double) -> Void = { _ in }
    /// The game crashed during a break, or went `readyTimeout` seconds without a word while
    /// loading for one. It has been stopped.
    public var onFailure: () -> Void = {}
    /// Called just before the game is told to show, so the app can let it become the active app.
    public var willShow: () -> Void = {}

    public let executable: URL
    private let readyTimeout: TimeInterval
    private let warmUpLimit: TimeInterval
    private var process: Process?
    private var input: FileHandle?
    private var output = Data()
    private var ready = false
    private var pendingShow: ToGame?
    private var pendingSettings: ToGame?
    /// A break was shown and the game has not ended it.
    private var onBreak = false
    /// The game said it parked or is exiting, so its exit is expected.
    private var finished = false
    private var timeout: DispatchWorkItem?
    /// The game runs only to fill the shader cache (`warm`).
    private var warming = false
    /// What was asked of the game while it warmed, done once the warm-up has gone.
    private var afterWarmUp: (() -> Void)?

    public init(executable: URL, readyTimeout: TimeInterval = 20, warmUpLimit: TimeInterval = 2) {
        self.executable = executable
        self.readyTimeout = readyTimeout
        self.warmUpLimit = warmUpLimit
        // Writing to a game that has just died must not kill the app.
        signal(SIGPIPE, SIG_IGN)
    }

    /// `PITSTOP_GAME` for development, else the game's own agent app inside the app bundle.
    public static func locate(
        bundleURL: URL = Bundle.main.bundleURL,
        environment: [String: String] = ProcessInfo.processInfo.environment
    ) -> URL? {
        if let path = environment["PITSTOP_GAME"] { return URL(fileURLWithPath: path) }
        let helper = bundleURL.appendingPathComponent("Contents/Helpers/pitstop-game.app/Contents/MacOS/pitstop-game")
        return FileManager.default.fileExists(atPath: helper.path) ? helper : nil
    }

    /// It runs and has not said it is ready yet.
    public var loading: Bool { process != nil && !ready }
    public var processIdentifier: Int32? { process?.processIdentifier }

    /// Starts the game hidden, so it is ready when the break begins. Does nothing if it runs.
    /// `settings` go to the game first, so it loads what it will draw: a quality level
    /// changed at the show compiles shaders the load did not.
    public func preload(settings: GameSettings? = nil) {
        if warming { return endWarmUp { [weak self] in self?.preload(settings: settings) } }
        guard process == nil else { return }
        onProgress(0)
        start(Process(), arguments: ["--hidden"])
        if let settings { send(.settings(settings)) }
    }

    /// Runs the game with no window, sound or save until it is ready, at background priority, so
    /// the system compiles and keeps its shaders: a new build's first start spends about a minute
    /// on them. `ended` gets its exit status, 0 at ready. Does nothing if the game runs.
    public func warm(quality: Quality, ended: @escaping (Int32) -> Void) {
        guard process == nil else { return }
        let process = Process()
        process.qualityOfService = .background
        process.terminationHandler = { done in
            let status = done.terminationStatus
            DispatchQueue.main.async { ended(status) }
        }
        warming = true
        start(process, arguments: ["--warm", "--quality", quality.rawValue])
    }

    /// The warm-up exits when its standard input closes. One still running `warmUpLimit` seconds
    /// later is killed: it keeps nothing, and a signal it could hold off would hold up the break.
    /// `next` runs once it has gone, so two games never run at once.
    private func endWarmUp(then next: (() -> Void)?) {
        afterWarmUp = next
        guard let process, let input else { return }
        self.input = nil
        try? input.close()
        DispatchQueue.main.asyncAfter(deadline: .now() + warmUpLimit) {
            if process.isRunning { kill(process.processIdentifier, SIGKILL) }
        }
    }

    private func start(_ process: Process, arguments: [String]) {
        process.executableURL = executable
        process.arguments = arguments
        let stdin = Pipe()
        let stdout = Pipe()
        process.standardInput = stdin
        process.standardOutput = stdout
        // The end of its output is the end of the game; it keeps lines and exit in order.
        stdout.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let data = handle.availableData
            if data.isEmpty { handle.readabilityHandler = nil }
            DispatchQueue.main.async { self?.received(data, from: process) }
        }
        self.process = process
        input = stdin.fileHandleForWriting
        output = Data()
        ready = false
        finished = false
        do {
            try process.run()
        } catch {
            stdout.fileHandleForReading.readabilityHandler = nil
            ended()
        }
    }

    /// With `settings`, the game gets them just before the show message.
    public func show(
        mode: GameMode, breakSeconds: Int, graceSeconds: Int, place: GamePlace? = nil, settings: GameSettings? = nil
    ) {
        if warming {
            return endWarmUp { [weak self] in
                self?.show(
                    mode: mode, breakSeconds: breakSeconds, graceSeconds: graceSeconds, place: place, settings: settings)
            }
        }
        onBreak = true
        // A game started here gets the settings as it starts.
        pendingSettings = process == nil ? nil : settings.map { .settings($0) }
        pendingShow = .show(mode: mode, breakSeconds: breakSeconds, graceSeconds: graceSeconds, place: place)
        preload(settings: settings)
        guard onBreak else { return }
        if ready {
            sendPendingShow()
        } else {
            waitForWord()
        }
    }

    /// A first start compiles the game's shaders for most of a minute, so a loading game is
    /// given up only when it stops reporting progress.
    private func waitForWord() {
        let work = DispatchWorkItem { [weak self] in self?.notReady() }
        timeout?.cancel()
        timeout = work
        DispatchQueue.main.asyncAfter(deadline: .now() + readyTimeout, execute: work)
    }

    /// The break is over before the game showed. A load is left to finish, and shows nothing.
    public func cancelShow() {
        if warming {
            afterWarmUp = nil
            return
        }
        onBreak = false
        pendingShow = nil
        pendingSettings = nil
        timeout?.cancel()
    }

    /// Asks the game to save and close, and stops it if it has not within 5 seconds. Ends a warm-up.
    public func quit() {
        if warming { return endWarmUp(then: nil) }
        guard let process, !finished else { return }
        onBreak = false
        pendingShow = nil
        timeout?.cancel()
        send(.quit)
        DispatchQueue.main.asyncAfter(deadline: .now() + 5) {
            if process.isRunning { process.terminate() }
        }
    }

    private func received(_ data: Data, from sender: Process) {
        guard sender === process else { return }
        guard !data.isEmpty else { return ended() }
        output.append(data)
        while let newline = output.firstIndex(of: UInt8(ascii: "\n")) {
            let line = String(decoding: output[..<newline], as: UTF8.self)
            output.removeSubrange(...newline)
            guard !warming, let event = FromGame(line: line) else { continue }
            switch event {
            case let .loading(done):
                if onBreak, !ready { waitForWord() }
                onProgress(done)
                continue
            case .ready:
                ready = true
                timeout?.cancel()
                sendPendingShow()
            case .parked, .exiting:
                finished = true
                onBreak = false
            }
            onEvent(event)
        }
    }

    private func ended() {
        let failed = onBreak && !finished
        process = nil
        input = nil
        ready = false
        onBreak = false
        pendingShow = nil
        timeout?.cancel()
        warming = false
        if failed { onFailure() }
        let next = afterWarmUp
        afterWarmUp = nil
        next?()
    }

    private func notReady() {
        guard onBreak, !ready else { return }
        onBreak = false
        process?.terminate()
        onFailure()
    }

    private func sendPendingShow() {
        guard let message = pendingShow else { return }
        pendingShow = nil
        if let settings = pendingSettings { send(settings) }
        pendingSettings = nil
        willShow()
        send(message)
    }

    private func send(_ message: ToGame) {
        guard let input, let line = try? message.line() else { return }
        try? input.write(contentsOf: Data((line + "\n").utf8))
    }
}

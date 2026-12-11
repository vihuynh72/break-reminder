import Foundation

/// Runs the game as a child process and talks to it in lines of JSON over its standard input
/// and output. Use it from the main queue; callbacks arrive there too.
public final class GameSession {
    public var onEvent: (FromGame) -> Void = { _ in }
    /// The game crashed during a break or was not ready in time. It has been stopped.
    public var onFailure: () -> Void = {}
    /// Called just before the game is told to show, so the app can let it become the active app.
    public var willShow: () -> Void = {}

    private let executable: URL
    private let readyTimeout: TimeInterval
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

    public init(executable: URL, readyTimeout: TimeInterval = 20) {
        self.executable = executable
        self.readyTimeout = readyTimeout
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
    public func preload() {
        guard process == nil else { return }
        let process = Process()
        process.executableURL = executable
        process.arguments = ["--hidden"]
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
        onBreak = true
        pendingSettings = settings.map { .settings($0) }
        pendingShow = .show(mode: mode, breakSeconds: breakSeconds, graceSeconds: graceSeconds, place: place)
        preload()
        guard onBreak else { return }
        if ready {
            sendPendingShow()
        } else {
            let work = DispatchWorkItem { [weak self] in self?.notReady() }
            timeout?.cancel()
            timeout = work
            DispatchQueue.main.asyncAfter(deadline: .now() + readyTimeout, execute: work)
        }
    }

    /// Asks the game to save and close, and stops it if it has not within 5 seconds.
    public func quit() {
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
            guard let event = FromGame(line: line) else { continue }
            switch event {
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
        if failed { onFailure() }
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

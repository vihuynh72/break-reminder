import AppKit
import SwiftUI

/// Covers every display during a break: the others with black and the time left, and the
/// game's with black and a word that the car is coming, under the game's window, which
/// covers it once the game has loaded.
@MainActor
final class BlackoutWindows {
    private var end = Date()
    private var gameDisplay: CGDirectDisplayID?
    /// How far the game has loaded, shown under the word.
    let progress = LoadProgress()
    private lazy var screens = ScreenWindows(screens: ScreenWindows.all) { [unowned self] screen in
        let window = NSWindow(contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.backgroundColor = .black
        let isGame = screen.id == gameDisplay
        // The game's window sits just above the menu bar, so this stays under it.
        window.level = isGame ? .mainMenu : .screenSaver
        window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        window.isReleasedWhenClosed = false
        window.contentView =
            isGame
            ? NSHostingView(rootView: Loading(progress: progress)) : NSHostingView(rootView: TimeLeft(end: end))
        window.orderFrontRegardless()
        log.info("blackout window=\(window.windowNumber) display=\(screen.id) game=\(isGame)")
        return window
    }

    func show(until end: Date, game gameDisplay: CGDirectDisplayID?) {
        hide()
        self.end = end
        self.gameDisplay = gameDisplay
        screens.rebuild()
    }

    func hide() {
        screens.close()
    }
}

private struct TimeLeft: View {
    let end: Date

    var body: some View {
        Text(timerInterval: Date()...max(Date(), end), countsDown: true)
            .font(.system(size: 48, weight: .medium).monospacedDigit())
            .foregroundStyle(.gray)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(.black)
    }
}

final class LoadProgress: ObservableObject {
    @Published var done = 0.0
}

private struct Loading: View {
    @ObservedObject var progress: LoadProgress

    var body: some View {
        VStack(spacing: 20) {
            Text("Getting your car…")
                .font(.system(size: 28, weight: .medium))
                .foregroundStyle(.gray)
            ProgressView(value: progress.done)
                .tint(.gray)
                .frame(width: 280)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(.black)
    }
}

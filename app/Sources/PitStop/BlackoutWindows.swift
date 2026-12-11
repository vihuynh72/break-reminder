import AppKit
import SwiftUI

/// Covers every display during a break: the others with black and the time left, and the
/// game's with black and a word that the car is coming, under the game's window, which
/// covers it once the game has loaded.
@MainActor
final class BlackoutWindows {
    private var end = Date()
    private var gameDisplay: CGDirectDisplayID?
    private lazy var screens = ScreenWindows(screens: ScreenWindows.all) { [unowned self] screen in
        let window = NSWindow(contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.backgroundColor = .black
        let isGame = screen.id == gameDisplay
        // The game's window sits just above the menu bar, so this stays under it.
        window.level = isGame ? .mainMenu : .screenSaver
        window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        window.isReleasedWhenClosed = false
        window.contentView = isGame ? NSHostingView(rootView: Loading()) : NSHostingView(rootView: TimeLeft(end: end))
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

private struct Loading: View {
    var body: some View {
        Text("Getting your car…")
            .font(.system(size: 28, weight: .medium))
            .foregroundStyle(.gray)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(.black)
    }
}

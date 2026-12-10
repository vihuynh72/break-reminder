import AppKit
import SwiftUI

/// Covers every display except the game's with black and the time left in the break.
@MainActor
final class BlackoutWindows {
    private var screens: ScreenWindows?

    func show(until end: Date, except gameDisplay: CGDirectDisplayID?) {
        hide()
        let screens = ScreenWindows(screens: { ScreenWindows.all().filter { $0.id != gameDisplay } }) { screen in
            let window = NSWindow(
                contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
            window.backgroundColor = .black
            window.level = .screenSaver
            window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
            window.isReleasedWhenClosed = false
            window.contentView = NSHostingView(rootView: TimeLeft(end: end))
            window.orderFrontRegardless()
            log.info("blackout window=\(window.windowNumber) display=\(screen.id)")
            return window
        }
        screens.rebuild()
        self.screens = screens
    }

    func hide() {
        screens?.close()
        screens = nil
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

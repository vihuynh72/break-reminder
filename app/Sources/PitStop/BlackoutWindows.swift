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
            ? FirstClickHostingView(rootView: Loading(progress: progress))
            : NSHostingView(rootView: TimeLeft(end: end))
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

    /// While the player is in another app the windows step aside; back in the game, the other
    /// displays go dark again. The game's own display needs no cover once the game is up.
    func cover(_ on: Bool) {
        for (id, window) in screens.windows {
            if on && id != gameDisplay { window.orderFrontRegardless() } else { window.orderOut(nil) }
        }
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
    /// This build of the game has not loaded on this Mac before, so the start will be slow.
    var firstLoad = false
    var onCancel = {}
}

struct Loading: View {
    @ObservedObject var progress: LoadProgress
    @State private var shown = Date()

    var body: some View {
        VStack(spacing: 20) {
            Text("Getting your car…")
                .font(.system(size: 28, weight: .medium))
                .foregroundStyle(.gray)
            // The system bar's track does not show on black.
            Capsule()
                .fill(.gray.opacity(0.25))
                .overlay(alignment: .leading) {
                    Capsule().fill(.gray).frame(width: 280 * min(max(progress.done, 0), 1))
                }
                .frame(width: 280, height: 4)
                .animation(.linear(duration: 0.3), value: progress.done)
            // Only a slow start needs the reason: a first load at once, else one that drags.
            TimelineView(.periodic(from: .now, by: 1)) { context in
                Text("The first drive after an install or update prepares the graphics for this Mac.")
                    .font(.system(size: 14))
                    .foregroundStyle(.gray)
                    .opacity(progress.firstLoad || context.date.timeIntervalSince(shown) > 6 ? 1 : 0)
            }
            Button("Cancel") { progress.onCancel() }
                .controlSize(.large)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(.black)
        // The window is black whatever the Mac's appearance.
        .environment(\.colorScheme, .dark)
    }
}

import AppKit
import SwiftUI

/// The plain break screen for when the game cannot run: a countdown and an End button.
@MainActor
final class FallbackBreak {
    private var window: NSWindow?
    private var timer: Timer?

    /// Calls `onEnd` when the countdown reaches zero or End is clicked.
    func show(until end: Date, on frame: NSRect, onEnd: @escaping () -> Void) {
        hide()
        let window = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.level = .screenSaver
        window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        window.isReleasedWhenClosed = false
        window.contentView = FirstClickHostingView(rootView: FallbackBreakView(end: end, onEnd: onEnd))
        window.setFrame(frame, display: true)
        window.orderFrontRegardless()
        self.window = window
        timer = Timer.scheduledTimer(withTimeInterval: max(0, end.timeIntervalSinceNow), repeats: false) { _ in
            MainActor.assumeIsolated { onEnd() }
        }
        log.info("fallback window=\(window.windowNumber)")
    }

    func hide() {
        timer?.invalidate()
        timer = nil
        window?.orderOut(nil)
        window = nil
    }
}

struct FallbackBreakView: View {
    let end: Date
    let onEnd: () -> Void

    var body: some View {
        VStack(spacing: 28) {
            Text("Time for a break.").font(.largeTitle.bold())
            Text(timerInterval: Date()...max(Date(), end), countsDown: true)
                .font(.system(size: 96, weight: .semibold).monospacedDigit())
            Button("End", action: onEnd).controlSize(.large)
        }
        .foregroundStyle(.white)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(.black)
    }
}

import AppKit
import PitStopCore
import SwiftUI

/// The break prompt. It floats above the dimmed screen and never takes keyboard focus.
@MainActor
final class PromptPanel {
    private var panel: NSPanel?

    func show(snoozesLeft: Int, strict: Bool, onAction: @escaping (UserAction) -> Void) {
        hide()
        let view = FirstClickHostingView(rootView: PromptView(
            snoozesLeft: snoozesLeft, strict: strict, onAction: onAction))
        let panel = NonKeyPanel(
            contentRect: NSRect(origin: .zero, size: view.fittingSize),
            styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.contentView = view
        panel.backgroundColor = .clear
        panel.isOpaque = false
        panel.hasShadow = true
        panel.level = NSWindow.Level(NSWindow.Level.screenSaver.rawValue + 1)
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        let screen = NSScreen.screens.first { $0.frame.contains(NSEvent.mouseLocation) } ?? NSScreen.main
        if let area = screen?.visibleFrame {
            panel.setFrameOrigin(NSPoint(
                x: area.midX - panel.frame.width / 2, y: area.midY - panel.frame.height / 2))
        }
        panel.orderFrontRegardless()
        self.panel = panel
        log.info("""
            prompt window=\(panel.windowNumber) key=\(panel.isKeyWindow) appActive=\(NSApp.isActive) \
            front=\(NSWorkspace.shared.frontmostApplication?.localizedName ?? "-", privacy: .public)
            """)
    }

    func hide() {
        panel?.orderOut(nil)
        panel = nil
    }
}

private final class NonKeyPanel: NSPanel {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

/// Lets a click on a button act at once in a window that is not key.
final class FirstClickHostingView<Content: View>: NSHostingView<Content> {
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}

private struct PromptView: View {
    let snoozesLeft: Int
    let strict: Bool
    let onAction: (UserAction) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(alignment: .leading, spacing: 4) {
                Text("Time for a drive.").font(.title3.bold())
                Text("Your car is where you parked it.").foregroundStyle(.secondary)
            }
            HStack {
                Button("Start break") { onAction(.startBreak) }.buttonStyle(.borderedProminent)
                if snoozesLeft > 0 {
                    Button("Snooze 5 min") { onAction(.snooze) }
                }
            }
            if !strict {
                HStack {
                    Spacer()
                    Button("Skip") { onAction(.skip) }.buttonStyle(.link)
                }
            }
        }
        .padding(20)
        .frame(width: 320)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 14))
    }
}

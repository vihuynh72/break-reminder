import AppKit
import PitStopCore
import SwiftUI

/// The break prompt. It floats above the dimmed screen and never takes the keyboard unasked.
@MainActor
final class PromptPanel {
    private var panel: NSPanel?

    func show(line: String, snoozesLeft: Int, strict: Bool, onAction: @escaping (UserAction) -> Void) {
        hide()
        let panel = Self.panel(line: line, snoozesLeft: snoozesLeft, strict: strict, onAction: onAction)
        let screen = NSScreen.screens.first { $0.frame.contains(NSEvent.mouseLocation) } ?? NSScreen.main
        if let area = screen?.visibleFrame {
            panel.setFrameOrigin(NSPoint(
                x: area.midX - panel.frame.width / 2, y: area.midY - panel.frame.height / 2))
        }
        panel.orderFrontRegardless()
        // With the app already in front the keys are not going anywhere else.
        if NSApp.isActive { panel.makeKey() }
        self.panel = panel
        log.info("""
            prompt window=\(panel.windowNumber) key=\(panel.isKeyWindow) appActive=\(NSApp.isActive) \
            front=\(NSWorkspace.shared.frontmostApplication?.localizedName ?? "-", privacy: .public)
            """)
    }

    /// The prompt, not yet on screen. It takes keys only once clicked, so a Return or an Esc
    /// typed into another app stays there.
    static func panel(
        line: String, snoozesLeft: Int, strict: Bool, onAction: @escaping (UserAction) -> Void
    ) -> NSPanel {
        let view = FirstClickHostingView(rootView: PromptView(
            line: line, snoozesLeft: snoozesLeft, strict: strict, onAction: onAction))
        let panel = KeyPanel(
            contentRect: NSRect(origin: .zero, size: view.fittingSize),
            styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: true)
        panel.onReturn = { onAction(.startBreak) }
        panel.onEscape = { if snoozesLeft > 0 { onAction(.snooze) } }
        panel.contentView = view
        panel.backgroundColor = .clear
        panel.isOpaque = false
        panel.hasShadow = true
        panel.level = NSWindow.Level(NSWindow.Level.screenSaver.rawValue + 1)
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        return panel
    }

    /// The car is only where it was parked once it has been driven.
    nonisolated static func line(hasDriven: Bool, breakLength: TimeInterval) -> String {
        if hasDriven { return "Your car is where you parked it." }
        let minutes = max(1, Int((breakLength / 60).rounded()))
        let words = NumberFormatter()
        words.numberStyle = .spellOut
        words.locale = Locale(identifier: "en_US")
        let number = words.string(from: NSNumber(value: minutes))!
        return "\(number.prefix(1).uppercased())\(number.dropFirst()) minute\(minutes == 1 ? "" : "s") "
            + "at the wheel in San José."
    }

    func hide() {
        panel?.orderOut(nil)
        panel = nil
    }
}

private final class KeyPanel: NSPanel {
    var onReturn = {}
    var onEscape = {}
    override var canBecomeKey: Bool { true }
    override var canBecomeMain: Bool { false }

    override func sendEvent(_ event: NSEvent) {
        guard event.type == .keyDown, !event.isARepeat else { return super.sendEvent(event) }
        switch event.keyCode {
        case 36, 76: onReturn()  // Return, and Enter on the number pad
        case 53: onEscape()
        default: super.sendEvent(event)
        }
    }
}

/// Lets a click on a button act at once in a window that is not key.
final class FirstClickHostingView<Content: View>: NSHostingView<Content> {
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}

private struct PromptView: View {
    let line: String
    let snoozesLeft: Int
    let strict: Bool
    let onAction: (UserAction) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(alignment: .leading, spacing: 4) {
                Text("Time for a drive.").font(.title3.bold())
                Text(line).foregroundStyle(.secondary)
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

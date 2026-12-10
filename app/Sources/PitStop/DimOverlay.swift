import AppKit

/// One window per display, rebuilt when displays are added or removed.
@MainActor
final class ScreenWindows {
    typealias Screen = (id: CGDirectDisplayID, frame: NSRect)

    static func all() -> [Screen] {
        NSScreen.screens.map {
            let number = $0.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber
            return (id: number?.uint32Value ?? 0, frame: $0.frame)
        }
    }

    private(set) var windows: [CGDirectDisplayID: NSWindow] = [:]
    private let screens: @MainActor () -> [Screen]
    private let make: (Screen) -> NSWindow
    private var observer: NSObjectProtocol?
    /// Between `rebuild` and `close`, display changes rebuild the windows.
    private var active = false

    init(screens: @escaping @MainActor () -> [Screen], make: @escaping (Screen) -> NSWindow) {
        self.screens = screens
        self.make = make
        observer = NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated {
                if self?.active == true { self?.rebuild() }
            }
        }
    }

    func rebuild() {
        active = true
        let current = screens()
        let ids = Set(current.map(\.id))
        for (id, window) in windows where !ids.contains(id) {
            window.orderOut(nil)
            windows[id] = nil
        }
        for screen in current {
            let window = windows[screen.id] ?? make(screen)
            window.setFrame(screen.frame, display: true)
            windows[screen.id] = window
        }
    }

    func close() {
        active = false
        windows.values.forEach { $0.orderOut(nil) }
        windows = [:]
    }
}

/// Darkens every display while clicks pass through to the apps below.
@MainActor
final class DimOverlay {
    /// Brightness left at full dim.
    var depth = 0.25
    private(set) var level = 0.0
    private var screens: ScreenWindows!
    var windows: [CGDirectDisplayID: NSWindow] { screens.windows }

    init(screens list: @escaping @MainActor () -> [ScreenWindows.Screen] = ScreenWindows.all) {
        screens = ScreenWindows(screens: list) { [unowned self] screen in
            let window = NSWindow(
                contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
            window.backgroundColor = .black
            window.alphaValue = 0
            window.ignoresMouseEvents = true
            window.level = .screenSaver
            window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
            window.isReleasedWhenClosed = false
            window.hasShadow = false
            if level > 0 { window.orderFrontRegardless() }
            return window
        }
    }

    func rebuild() {
        screens.rebuild()
    }

    /// 0 is clear and 1 is dimmed to `depth`. Each change fades over a second, so a jump in
    /// level still looks smooth.
    func set(level: Double) {
        guard level != self.level else { return }
        self.level = level
        if level > 0 && windows.isEmpty { rebuild() }
        let alpha = level * (1 - depth)
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 1
            for window in windows.values {
                window.orderFrontRegardless()
                window.animator().alphaValue = alpha
            }
        } completionHandler: { [weak self] in
            MainActor.assumeIsolated {
                if self?.level == 0 { self?.screens.close() }
            }
        }
        for (id, window) in windows {
            log.debug("""
                overlay display=\(id) frame=\(NSStringFromRect(window.frame), privacy: .public) \
                windowLevel=\(window.level.rawValue) alpha=\(alpha) \
                clickThrough=\(window.ignoresMouseEvents) visible=\(window.isVisible)
                """)
        }
    }
}

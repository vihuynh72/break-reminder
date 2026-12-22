import AppKit
import ServiceManagement
import SwiftUI

/// The system's "Open at Login" entry for this app.
protocol LoginItem {
    var on: Bool { get }
    func set(_ on: Bool)
}

struct SystemLoginItem: LoginItem {
    /// Waiting for approval counts as on: the app has asked, and the person decides.
    var on: Bool { [.enabled, .requiresApproval].contains(SMAppService.mainApp.status) }

    func set(_ on: Bool) {
        do {
            if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch {
            log.error("open at login: \(error.localizedDescription, privacy: .public)")
        }
        if on, SMAppService.mainApp.status == .requiresApproval { SMAppService.openSystemSettingsLoginItems() }
    }
}

/// The tick shows what the system holds, so a refused change springs back.
struct OpenAtLoginToggle: View {
    private let item: LoginItem
    @State private var on: Bool

    init(item: LoginItem) {
        self.item = item
        _on = State(initialValue: item.on)
    }

    var body: some View {
        Toggle("Open at login", isOn: Binding(get: { on }, set: { on = Self.turn(item, $0) }))
    }

    static func turn(_ item: LoginItem, _ on: Bool) -> Bool {
        item.set(on)
        return item.on
    }
}

/// Shown on the first run only: the app has no window or Dock icon to say it has started.
struct WelcomeView: View {
    let minutes: Int
    let login: LoginItem
    let onDrive: () -> Void
    let onLater: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Welcome to Pit Stop").font(.title2.bold())
            Text("Every \(minutes) minutes Pit Stop offers you a break: a short drive through San José.")
            Text("It lives in the menu bar, under the \(Image(systemName: "car.fill")) at the top of your screen.")
            OpenAtLoginToggle(item: login)
            HStack {
                Button("Later", action: onLater).buttonStyle(.link)
                Spacer()
                Button("Take a first drive now", action: onDrive).buttonStyle(.borderedProminent)
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        .padding(24)
        .frame(width: 400)
    }
}

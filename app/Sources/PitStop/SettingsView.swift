import AppKit
import PitStopCore
import SwiftUI

/// The settings window's rows. Every change is passed on at once.
struct SettingsView: View {
    @State var settings: Settings
    let onChange: (Settings) -> Void
    let cars = CarCatalogue.load(game: GameSession.locate())

    var body: some View {
        Form {
            Stepper("Break every \(minutes(\.interval).wrappedValue) min", value: minutes(\.interval), in: 30...120, step: 5)
            Stepper("Break length \(minutes(\.breakLength).wrappedValue) min", value: minutes(\.breakLength), in: 2...15)
            Stepper("Grace before the autopilot \(minutes(\.grace).wrappedValue) min", value: minutes(\.grace), in: 1...10)
            Stepper(
                "Dim over the last \(Int(settings.dimLead)) s", value: $settings.dimLead, in: 30...300, step: 30)
            Slider(value: $settings.dimDepth, in: 0.1...0.6) {
                Text("Dim to \(Int((settings.dimDepth * 100).rounded()))% brightness")
            }
            OpenAtLoginToggle(item: SystemLoginItem())
            LabeledContent("Snooze", value: settings.strict ? "5 min, once" : "5 min, twice")
            Toggle("Strict mode (no Skip, one snooze)", isOn: $settings.strict)
            Toggle("Wait during calls and videos", isOn: $settings.waitDuringCalls)
            Toggle("Only during working hours", isOn: Binding(
                get: { settings.workingHours != nil },
                set: { settings.workingHours = $0 ? WorkingHours(days: Set(2...6), start: 540, end: 1020) : nil }))
            if settings.workingHours != nil {
                DatePicker("From", selection: time(\.start), displayedComponents: .hourAndMinute)
                DatePicker("To", selection: time(\.end), displayedComponents: .hourAndMinute)
                HStack {
                    ForEach(1...7, id: \.self) { day in
                        Toggle(Calendar.current.veryShortWeekdaySymbols[day - 1], isOn: weekday(day))
                            .toggleStyle(.button)
                    }
                }
            }
            Picker("Show the game on", selection: $settings.display) {
                Text("The display with the pointer").tag(GameDisplay.pointer)
                ForEach(NSScreen.screens, id: \.self) { screen in
                    let id = (screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber)?
                        .uint32Value ?? 0
                    Text(screen.localizedName).tag(GameDisplay.fixed(id: id))
                }
                Text("A window").tag(GameDisplay.window)
            }
            Section("Driving") {
                if let first = cars.first {
                    Picker("Car", selection: Binding(
                        get: { settings.car ?? first.id }, set: { settings.car = $0 })
                    ) {
                        ForEach(cars, id: \.id) { car in Text(car.name).tag(car.id) }
                    }
                }
                Picker("Gearbox", selection: $settings.gearbox) {
                    Text("Automatic").tag(Gearbox.automatic)
                    Text("Manual").tag(Gearbox.manual)
                }
                Text("G switches it while you drive.").font(.caption).foregroundStyle(.secondary)
                Picker("Graphics", selection: $settings.quality) {
                    Text("Automatic").tag(GraphicsChoice.automatic)
                    Text("Low").tag(GraphicsChoice.low)
                    Text("Medium").tag(GraphicsChoice.medium)
                    Text("High").tag(GraphicsChoice.high)
                }
                Text("\(automaticCaption)Lower it if driving feels choppy.").font(.caption).foregroundStyle(.secondary)
                Picker("Traffic", selection: $settings.traffic) {
                    Text("None").tag(TrafficLevel.none)
                    Text("Light").tag(TrafficLevel.light)
                    Text("Real").tag(TrafficLevel.real)
                    Text("Heavy").tag(TrafficLevel.heavy)
                }
                Slider(value: $settings.volume, in: 0...1) { Text("Volume") }
                Toggle("Anti-lock brakes", isOn: $settings.abs)
                Toggle("Traction control", isOn: $settings.tractionControl)
                Toggle("Steering helper", isOn: $settings.steerAssist)
                Text("Eases the keys in and limits the lock at speed.").font(.caption).foregroundStyle(.secondary)
                if settings.gearbox == .manual {
                    Toggle("Automatic clutch", isOn: $settings.autoClutch)
                    Text("Off means you work the clutch yourself.").font(.caption).foregroundStyle(.secondary)
                }
            }
        }
        .formStyle(.grouped)
        .frame(width: 460)
        .onChange(of: settings) { _, new in onChange(new) }
    }

    private var automaticCaption: String {
        guard settings.quality == .automatic else { return "" }
        return "Automatic uses \(Quality.automatic(chip: Chip.name).rawValue.capitalized) on this Mac. "
    }

    private func minutes(_ key: WritableKeyPath<Settings, TimeInterval>) -> Binding<Int> {
        Binding(get: { Int(settings[keyPath: key] / 60) }, set: { settings[keyPath: key] = TimeInterval($0 * 60) })
    }

    /// Minutes after midnight as a time of day.
    private func time(_ key: WritableKeyPath<WorkingHours, Int>) -> Binding<Date> {
        Binding(
            get: {
                Calendar.current.startOfDay(for: Date())
                    .addingTimeInterval(TimeInterval((settings.workingHours?[keyPath: key] ?? 0) * 60))
            },
            set: {
                let parts = Calendar.current.dateComponents([.hour, .minute], from: $0)
                settings.workingHours?[keyPath: key] = parts.hour! * 60 + parts.minute!
            })
    }

    private func weekday(_ day: Int) -> Binding<Bool> {
        Binding(
            get: { settings.workingHours?.days.contains(day) ?? false },
            set: { on in
                if on { settings.workingHours?.days.insert(day) } else { settings.workingHours?.days.remove(day) }
            })
    }
}

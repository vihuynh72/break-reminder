import AppKit

// Manual check: prints one presence sample a second for 10 seconds.
if CommandLine.arguments.contains("--print-presence") {
    let presence = SystemPresence()
    for _ in 0..<10 {
        RunLoop.main.run(until: Date().addingTimeInterval(1))
        print(presence.sample())
    }
    exit(0)
}

let app = NSApplication.shared
let delegate = MainActor.assumeIsolated { AppDelegate() }
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()

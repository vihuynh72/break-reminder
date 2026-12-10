import AppKit
import CoreAudio
import CoreMediaIO
import IOKit.pwr_mgt
import PitStopCore

/// Reads presence from the system. Lock state arrives by notification, so the main
/// run loop must be running.
final class SystemPresence: PresenceSource {
    private var locked = false
    private var observers: [NSObjectProtocol] = []

    init() {
        let center = DistributedNotificationCenter.default()
        for (name, value) in [("com.apple.screenIsLocked", true), ("com.apple.screenIsUnlocked", false)] {
            observers.append(center.addObserver(
                forName: .init(name), object: nil, queue: .main
            ) { [weak self] _ in self?.locked = value })
        }
    }

    deinit {
        observers.forEach(DistributedNotificationCenter.default().removeObserver)
    }

    func sample() -> PresenceSample {
        PresenceSample(
            idleSeconds: CGEventSource.secondsSinceLastEventType(
                .combinedSessionState, eventType: CGEventType(rawValue: ~0)!),
            screenLocked: locked,
            displayHeldAwake: Self.displayHeldAwake(),
            cameraOrMicInUse: Self.cameraInUse() || Self.microphoneInUse())
    }

    private static func displayHeldAwake() -> Bool {
        var byProcess: Unmanaged<CFDictionary>?
        guard let front = NSWorkspace.shared.frontmostApplication,
              IOPMCopyAssertionsByProcess(&byProcess) == kIOReturnSuccess,
              let processes = byProcess?.takeRetainedValue() as? [NSNumber: [[String: Any]]]
        else { return false }
        let types: Set = [kIOPMAssertionTypePreventUserIdleDisplaySleep, kIOPMAssertionTypeNoDisplaySleep]
        let holds = processes.flatMap { pid, assertions in
            assertions.filter { types.contains($0[kIOPMAssertionTypeKey] as? String ?? "") }.map {
                DisplayHold(
                    pid: pid.int32Value,
                    // The key IOKit's private header calls kIOPMAssertionOnBehalfOfPID.
                    onBehalfOf: ($0["AssertionOnBehalfOfPID"] as? NSNumber)?.int32Value,
                    executablePath: executablePath(pid.int32Value),
                    processName: $0["Process Name"] as? String ?? "")
            }
        }
        return frontAppHoldsDisplay(
            holds, front: FrontApp(pid: front.processIdentifier, bundlePath: front.bundleURL?.path))
    }

    private static func executablePath(_ pid: pid_t) -> String? {
        var path = [CChar](repeating: 0, count: 4 * Int(MAXPATHLEN))
        return proc_pidpath(pid, &path, UInt32(path.count)) > 0 ? String(cString: path) : nil
    }

    private static func cameraInUse() -> Bool {
        var address = CMIOObjectPropertyAddress(
            mSelector: CMIOObjectPropertySelector(kCMIOHardwarePropertyDevices),
            mScope: CMIOObjectPropertyScope(kCMIOObjectPropertyScopeGlobal),
            mElement: CMIOObjectPropertyElement(kCMIOObjectPropertyElementMain))
        let system = CMIOObjectID(kCMIOObjectSystemObject)
        var size: UInt32 = 0
        guard CMIOObjectGetPropertyDataSize(system, &address, 0, nil, &size) == kCMIOHardwareNoError
        else { return false }
        var devices = [CMIOObjectID](repeating: 0, count: Int(size) / MemoryLayout<CMIOObjectID>.size)
        guard CMIOObjectGetPropertyData(system, &address, 0, nil, size, &size, &devices) == kCMIOHardwareNoError
        else { return false }
        address.mSelector = CMIOObjectPropertySelector(kCMIODevicePropertyDeviceIsRunningSomewhere)
        return devices.contains { device in
            var running: UInt32 = 0
            var used: UInt32 = 0
            return CMIOObjectGetPropertyData(device, &address, 0, nil, 4, &used, &running)
                == kCMIOHardwareNoError && running != 0
        }
    }

    /// Asks each audio client whether it is recording, so a headset playing music does not count.
    private static func microphoneInUse() -> Bool {
        var address = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyProcessObjectList, mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain)
        let system = AudioObjectID(kAudioObjectSystemObject)
        var size: UInt32 = 0
        guard AudioObjectGetPropertyDataSize(system, &address, 0, nil, &size) == noErr else { return false }
        var processes = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
        guard AudioObjectGetPropertyData(system, &address, 0, nil, &size, &processes) == noErr
        else { return false }
        address.mSelector = kAudioProcessPropertyIsRunningInput
        return processes.contains { process in
            var running: UInt32 = 0
            var runningSize = UInt32(MemoryLayout<UInt32>.size)
            return AudioObjectGetPropertyData(process, &address, 0, nil, &runningSize, &running) == noErr
                && running != 0
        }
    }
}

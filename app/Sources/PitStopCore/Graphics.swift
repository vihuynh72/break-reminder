import Foundation

/// The Graphics setting. `automatic` is resolved to a `Quality` before the game is told.
public enum GraphicsChoice: String, Codable, CaseIterable, Sendable {
    case automatic, low, medium, high

    public func resolved(chip: String = Chip.name) -> Quality {
        switch self {
        case .automatic: Quality.automatic(chip: chip)
        case .low: .low
        case .medium: .medium
        case .high: .high
        }
    }
}

extension Quality {
    /// Only the base M1 and M2 are too slow for Medium. An unreadable name gets Medium.
    public static func automatic(chip: String) -> Quality {
        ["Apple M1", "Apple M2"].contains(chip.trimmingCharacters(in: .whitespaces)) ? .low : .medium
    }
}

public enum Chip {
    /// For example "Apple M2 Pro"; empty if it cannot be read.
    public static let name: String = {
        var size = 0
        guard sysctlbyname("machdep.cpu.brand_string", nil, &size, nil, 0) == 0, size > 0 else { return "" }
        var bytes = [CChar](repeating: 0, count: size)
        guard sysctlbyname("machdep.cpu.brand_string", &bytes, &size, nil, 0) == 0 else { return "" }
        return String(cString: bytes)
    }()
}

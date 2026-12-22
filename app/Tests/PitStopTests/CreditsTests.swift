@testable import PitStop
import XCTest

@MainActor
final class CreditsTests: XCTestCase {
    func testCreditsTheMapAndAddsTheBundledTexts() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        try "crate texts".write(
            to: folder.appendingPathComponent("THIRD-PARTY.txt"), atomically: true, encoding: .utf8)

        let page = Credits.text(resources: folder)
        XCTAssertTrue(page.contains("© OpenStreetMap contributors"))
        XCTAssertTrue(page.contains("https://opendatacommons.org/licenses/odbl/1-0/"))
        XCTAssertTrue(page.contains("crate texts"))
        XCTAssertFalse(Credits.text(resources: nil).contains("crate texts"))
    }
}

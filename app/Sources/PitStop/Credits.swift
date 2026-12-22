import AppKit

/// The Credits window: who the map, the font, the textures and the code are from, and the
/// licence texts `build.sh` puts in the app's Resources.
@MainActor
enum Credits {
    private static let summary = """
        Map

        © OpenStreetMap contributors
        https://www.openstreetmap.org/copyright
        Map files derived from OpenStreetMap are available under the Open Database License (ODbL) 1.0:
        https://opendatacommons.org/licenses/odbl/1-0/

        Streets and city detail: City of San José open data, https://data.sanjoseca.gov
        Building outlines: County of Santa Clara open data
        Elevation and aerial imagery: U.S. Geological Survey (and USDA imagery through it)

        Font

        Barlow Semi Condensed by Jeremy Tribby and the Barlow Project Authors, SIL Open Font License 1.1

        Textures

        From ambientCG (https://ambientcg.com) and Poly Haven (https://polyhaven.com), CC0 1.0
        """

    /// The whole page. A build run outside the app bundle has no licence files to add.
    static func text(resources: URL?) -> String {
        let files = [("Pit Stop", "LICENSE"), ("Font license", "OFL.txt"), ("Third-party software", "THIRD-PARTY.txt")]
        return files.reduce(summary) { page, file in
            guard let url = resources?.appendingPathComponent(file.1),
                  let text = try? String(contentsOf: url, encoding: .utf8)
            else { return page }
            return page + "\n\n\n\(file.0)\n\n\(text)"
        }
    }

    static func view(resources: URL?) -> NSScrollView {
        let scroll = NSTextView.scrollableTextView()
        scroll.frame = NSRect(x: 0, y: 0, width: 620, height: 560)
        let view = scroll.documentView as! NSTextView
        view.isEditable = false
        view.textContainerInset = NSSize(width: 16, height: 16)
        view.font = .systemFont(ofSize: NSFont.systemFontSize)
        view.textColor = .labelColor
        view.string = text(resources: resources)
        let bold = NSFont.boldSystemFont(ofSize: NSFont.systemFontSize)
        for heading in ["Map", "Font", "Textures", "Pit Stop", "Font license", "Third-party software"] {
            let range = (view.string as NSString).range(of: "\(heading)\n\n")
            if range.location != NSNotFound { view.textStorage?.addAttribute(.font, value: bold, range: range) }
        }
        let links = try! NSDataDetector(types: NSTextCheckingResult.CheckingType.link.rawValue)
        for match in links.matches(in: view.string, range: NSRange(location: 0, length: view.string.utf16.count)) {
            if let url = match.url { view.textStorage?.addAttribute(.link, value: url, range: match.range) }
        }
        return scroll
    }

    static func window(resources: URL?) -> NSWindow {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 620, height: 560),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: true)
        window.title = "Pit Stop Credits"
        window.contentView = view(resources: resources)
        window.isReleasedWhenClosed = false
        window.center()
        return window
    }
}

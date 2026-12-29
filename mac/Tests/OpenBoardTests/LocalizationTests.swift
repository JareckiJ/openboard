import Foundation
import XCTest

/// The translations beside the app: `Resources/<language>.lproj/Localizable.strings`, with the English
/// text as the key.
final class LocalizationTests: XCTestCase {
    private static let mac = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

    private func languages() throws -> [String: [String: String]] {
        let resources = Self.mac.appending(path: "Resources")
        let folders = try FileManager.default.contentsOfDirectory(at: resources, includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "lproj" }
        return try Dictionary(uniqueKeysWithValues: folders.map { folder in
            let data = try Data(contentsOf: folder.appending(path: "Localizable.strings"))
            let texts = try PropertyListSerialization.propertyList(from: data, format: nil)
            return (folder.deletingPathExtension().lastPathComponent, try XCTUnwrap(texts as? [String: String]))
        })
    }

    /// The type each argument is read as, by its place: `%2$@ of %1$lld` gives `[1: "lld", 2: "@"]`.
    private func arguments(_ text: String) -> [Int: Substring] {
        var found: [Int: Substring] = [:]
        for (index, match) in text.matches(of: /%(?:(\d+)\$)?(@|lld|u)/).enumerated() {
            found[match.1.flatMap { Int($0) } ?? index + 1] = match.2
        }
        return found
    }

    func testEveryLanguageHasTheSameTextsWithArgumentsThatFit() throws {
        let languages = try languages()
        XCTAssertFalse(languages.isEmpty)
        let keys = Set(languages.values.flatMap(\.keys))
        for (language, texts) in languages {
            XCTAssertEqual(keys.subtracting(texts.keys).sorted(), [], "\(language) misses these")
            for (key, text) in texts {
                XCTAssertFalse(text.isEmpty, "\(language): \(key)")
                let given = arguments(key)
                for (place, type) in arguments(text) {
                    XCTAssertEqual(given[place], type, "\(language): \(key)")
                }
            }
        }
    }

    func testTheAppSaysWhichLanguagesItHas() throws {
        let plist = try String(contentsOf: Self.mac.appending(path: "Info.plist.in"), encoding: .utf8)
        for language in try languages().keys {
            XCTAssertTrue(plist.contains("<string>\(language)</string>"), language)
        }
    }
}

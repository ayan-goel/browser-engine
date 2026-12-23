import AppKit

extension StudyWindow {
    func sidebar(_ count: Int, _ privateMode: Bool) {
        tabs.fill = ink.rail
        tabs.lights(20, 22)
        newTab = tabs.symbol("plus", "New tab", 14, 81, ink.railText)
        tabs.label("New tab", .init(x: 52, y: 89, width: 92, height: 20), ink.railText, 13, .medium)
        tabs.label("⌘ T", .init(x: 173, y: 89, width: 38, height: 18), ink.muted, 12)
        tabs.label("TABS", .init(x: 22, y: 128, width: 106, height: 15), ink.muted, 11, .semibold)
        tabs.label(String(count), .init(x: 178, y: 128, width: 30, height: 15), ink.muted, 11)
            .alignment = .right

        // The selected tab stays visible as the list grows. A compact
        // window reserves room for both mode and address above the page.
        let visible = min(count, max(1, Int((bounds.height - 393) / 46)))
        let chapters = Chapter.allCases
        let tones: [UInt32] = [0xc6ddcb, 0xf0d39c, 0xeeb28b]
        for i in 0..<visible {
            let live = readers.indices.contains(i)
            let chosen = live ? collection == nil && readers[i] === page : i == visible - 1
            let dense = visible < count
            let snapshot = live ? try? readers[i].snapshot() : nil
            let sample = chosen ? currentChapter.rawValue : (2 + 3 * count - (visible - 1 - i)) % 3
            let key = snapshot?.url.prefix { $0 != "#" }
            let doc = chapters.firstIndex(where: { $0.url[...] == key }) ?? sample
            let row = tabs.plate(.init(x: 12, y: 156 + CGFloat(i * 46), width: 200, height: 42),
                                 chosen ? ink.paper : .clear, 8)
            if chosen && collection != nil {
                row.symbol("safari", "Start", 3, 5, ink.rail)
                row.label("New tab", .init(x: 39, y: 12, width: 129, height: 20), ink.rail, 13, .semibold)
                closePicker = row.symbol("xmark", "Close tab", 166, 5, ink.rail, size: 11)
                continue
            }
            let badge = row.plate(.init(x: 8, y: 10, width: 23, height: 22), .ink(tones[doc]), 4)
            badge.label("0" + String(doc + 1), .init(x: 0, y: 4, width: 23, height: 16),
                        ink.rail, 11, .semibold, mono: true).alignment = .center
            let title = row.label(snapshot?.title ?? chapters[doc].title, .init(x: 39, y: dense ? 3 : 12, width: chosen ? 131 : 155, height: 20),
                                  chosen ? ink.rail : ink.railText, chosen && doc == 1 ? 12 : 13, chosen ? .semibold : .regular)
            precondition(title.intrinsicContentSize.width <= title.bounds.width)
            if dense {
                // Only built-in synthetic keys appear in this visual test.
                // Never derive a second line from a draft or a private visit.
                let plain = ["index.html", "guide.html", "color.html"]
                let anchors = ["index.html#navigation", "guide.html", "color.html#folio"]
                let detail = chosen || i < 3 ? plain[doc] : anchors[doc]
                row.label(detail, .init(x: 39, y: 22, width: 155, height: 16),
                          chosen ? ink.rail : ink.muted, 10, .regular, mono: true)
            }
            if live {
                bindTab(row, index: i, selected: chosen)
            } else if chosen {
                row.symbol("xmark", "Close tab", 166, 5, ink.rail, size: 11)
            }
        }
        let end = CGFloat(156 + visible * 46)
        if visible < count {
            tabs.label("Show all " + String(count) + " tabs", .init(x: 22, y: end + 3, width: 170, height: 18),
                       ink.railText, 12)
            tabs.symbol("chevron.down", "All tabs", 178, end - 5, ink.muted, size: 11)
        }
        library.frame = .init(x: 12, y: end + (visible < count ? 38 : 18), width: 200, height: 155)
        library.isHidden = privateMode
        tabs.addSubview(library)
        if !privateMode {
            library.plate(.init(x: 0, y: 0, width: 200, height: 1), .ink(0x416059))
            library.label("LIBRARY", .init(x: 10, y: 20, width: 160, height: 16), ink.muted, 11, .semibold)
            let rows = [("bookmark", "Bookmarks"), ("clock.arrow.circlepath", "History"),
                        ("rectangle.on.rectangle", "Saved tabs")]
            for (i, item) in rows.enumerated() {
                let y = CGFloat(45 + 38 * i)
                library.symbol(item.0, item.1, 2, y - 4, ink.railText)
                library.label(item.1, .init(x: 40, y: y + 3, width: 140, height: 18), ink.railText, 13)
            }
            precondition(library.frame.maxY <= bounds.height - 48)
        }
        let foot = bounds.height - 45
        tabs.symbol("mountain.2.fill", "Reader", 18, foot, .ink(0xf4ad72), size: 18)
        tabs.label("Offline Reader", .init(x: 57, y: foot + 8, width: 120, height: 20),
                   ink.railText, 13, .medium)
        tabs.symbol("slider.horizontal.3", "Settings", 177, foot, ink.railText)
    }
}

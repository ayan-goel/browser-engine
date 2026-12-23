import AppKit

extension StudyWindow {
    // The crowded and retry plates are fixed visual comparisons. Only
    // the expanded interaction study creates a group of independent readers.
    func beginTabs(privateMode: Bool) {
        precondition(readers.isEmpty && collection == nil)
        retainReader(page)
        configure(dark: privateMode, count: 1, privateMode: privateMode, error: false)
    }

    func retainReader(_ reader: ReaderPage) {
        readers.append(reader)
        var committed = try? reader.snapshot().url
        reader.onPresent = { [weak self, weak reader] frame in
            // A fragment updates the address without replacing the page.
            // A resize presents a frame too and must not rebuild the rail.
            guard frame.error == nil, frame.replacedDocument || frame.url != committed,
                  let self, let reader, self.readers.contains(where: { $0 === reader }) else { return }
            committed = frame.url
            // Rebuild from the selected reader even when another one
            // finishes. A background title may change, never the selection.
            self.configure(dark: self.ink.dark, count: self.readers.count,
                           privateMode: self.privacy, error: false)
        }
    }

    func bindTab(_ row: Plate, index: Int, selected: Bool) {
        let reader = readers[index]
        let frame = try? reader.snapshot()
        let choose = NSButton(title: "", target: self, action: #selector(selectReader(_:)))
        choose.frame = row.bounds
        choose.isBordered = false
        choose.focusRingType = .exterior
        choose.setAccessibilityLabel(frame?.title ?? "Document")
        choose.cell?.setAccessibilityLabel(frame?.title ?? "Document")
        choose.setAccessibilityHelp(frame?.url)
        choose.setAccessibilitySelected(selected)
        row.addSubview(choose)
        tabButtons.append(choose)
        if selected && readers.count > 1 {
            choose.frame.size.width = 165
            let close = row.symbol("xmark", "Close tab", 166, 5, ink.rail, size: 11)
            close.target = self
            close.action = #selector(closeReader(_:))
            closeTab = close
        }
    }

    @objc private func selectReader(_ sender: NSButton) {
        // Only buttons from this exact rail may address the current array.
        // Old indices can name a different page after closure or resize.
        guard let index = tabButtons.firstIndex(where: { $0 === sender }),
              readers.indices.contains(index) else { return }
        if collection != nil { dismissCollection() }
        showReader(readers[index])
    }

    @objc private func closeReader(_ sender: NSButton) {
        guard sender === closeTab, readers.count > 1, collection == nil,
              let index = readers.firstIndex(where: { $0 === page }) else { return }
        let retired = readers.remove(at: index)
        retired.onPresent = nil
        retired.stopLoading()
        showReader(readers[min(index, readers.count - 1)])
    }

    private func showReader(_ selected: ReaderPage) {
        if page !== selected {
            page.removeFromSuperview()
            page = selected
            addSubview(page)
        }
        configure(dark: ink.dark, count: readers.count, privateMode: privacy, error: false)
    }
}

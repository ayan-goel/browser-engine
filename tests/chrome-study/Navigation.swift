import AppKit

extension StudyWindow {
    @objc func openCollection(_ sender: NSButton) {
        guard sender === newTab, sender.isEnabled, collection == nil else { return }
        collection = ChapterPicker(ink: ink, owner: self)
        configure(dark: ink.dark, count: count, privateMode: privacy, error: false)
    }

    @objc func closeCollection(_ sender: NSButton) {
        guard sender === closePicker else { return }
        dismissCollection()
    }

    func dismissCollection() {
        guard let picker = collection else { return }
        // Retire the preview before Stop can cause a synchronous update.
        let retired = loading
        loading = nil
        retired?.onPresent = nil
        retired?.onFailure = nil
        retired?.stopLoading()
        picker.removeFromSuperview()
        collection = nil
        configure(dark: ink.dark, count: count, privateMode: privacy, error: false)
    }

    @objc func chooseChapter(_ row: ChapterRow) {
        // A retained action can arrive after a collection has been closed
        // or replaced. A valid chapter alone is not evidence of current intent.
        guard let picker = collection, row.superview === picker,
              picker.rows.contains(where: { $0 === row }), loading == nil else { return }
        let chapter = row.chapter
        let pending = ReaderPage(navigation: ReaderQueue())
        pending.clipsToBounds = true
        pending.frame = page.frame
        loading = pending
        for choice in picker.rows { choice.isEnabled = false }
        pending.onFailure = { [weak self, weak pending] _ in
            guard let self, let pending, self.loading === pending else { return }
            self.dismissCollection()
        }
        pending.onPresent = { [weak self, weak pending, weak picker] frame in
            guard let self, let pending, let picker, self.collection === picker,
                  self.loading === pending, frame.pending == nil else { return }
            guard frame.replacedDocument, frame.error == nil, frame.url == chapter.url else {
                self.dismissCollection()
                return
            }
            // The final reader snapshot owns the displayed URL. No draft
            // or row label can install a destination before that delivery.
            pending.onPresent = nil
            pending.onFailure = nil
            self.loading = nil
            self.page.removeFromSuperview()
            self.page = pending
            self.addSubview(pending)
            self.currentChapter = chapter
            if !self.readers.isEmpty { self.retainReader(pending) }
            self.count += 1
            self.dismissCollection()
        }
        // A fresh reader already owns the index. Reopening that URL
        // stays in the same document and cannot supply a delivery ticket.
        if chapter == .index {
            pending.send("reload")
        } else {
            pending.open(chapter.key)
        }
    }
}

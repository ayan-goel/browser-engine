import Foundation

// Keep this study to a single successful fixture. The independent
// reference belongs only to the app. Neither service can select it.
func checkPage() throws {
    let driver = try PageDriver(tab: 17, width: 1024, height: 256)
    let session = driver.session
    let url = "https://fixture.test/color.html"
    var commits = [PageEffect]()
    try driver.drive(session.navigate(url)) { effect in
        if effect.record.kind == EffectCommit { commits.append(effect) }
        if effect.record.kind == EffectFail {
            switch Int(effect.record.reason) {
            case ReasonTimeout: throw FixtureIssue.timeout
            case ReasonUnavailable: throw FixtureIssue.unavailable
            case ReasonRenderer: throw FixtureIssue.renderer
            default: throw FixtureIssue.pageFailure
            }
        }
    }
    guard commits.count == 1 else { throw FixtureIssue.commitCount }
    let commit = commits[0]
    guard commit.text == Data(url.utf8) else { throw FixtureIssue.address }
    guard commit.title == Data("The color of a pixel".utf8) else { throw FixtureIssue.title }
    guard commit.record.offset == 0 else { throw FixtureIssue.offset }
    guard let file = Bundle.main.url(forResource: "page-3", withExtension: "reply"),
          let reference = try? Data(contentsOf: file) else { throw FixtureIssue.reference }
    if let failure = FixtureIssue.compare(reference, commit.bytes, expectedCount: 1024 * 256 * 4) {
        throw failure
    }
}

guard CommandLine.arguments.count == 1 else { exit(2) }
DispatchQueue.global(qos: .userInitiated).async {
    do {
        try checkPage()
        print("Both services delivered the fixture URL, title and 1048576 RGBA bytes")
        exit(0)
    } catch {
        let category: String
        if let issue = error as? FixtureIssue {
            category = issue.rawValue
        } else if let failure = error as? PageFailure {
            // PageFailure carries no caller data. Keep this switch exhaustive.
            switch failure {
            case .session: category = "session"
            case .output: category = "output"
            case .cleanup: category = "cleanup"
            case .deadline: category = "deadline"
            case .operation: category = "operation"
            case .renderer: category = "renderer"
            }
        } else {
            category = "unexpected"
        }
        fputs("Service fixture failed (\(category)).\n", stderr)
        exit(1)
    }
}
dispatchMain()

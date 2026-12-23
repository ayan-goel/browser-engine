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
        if effect.record.kind == EffectFail { throw PageFailure.output }
    }
    guard commits.count == 1,
          commits[0].text == Data(url.utf8),
          commits[0].title == Data("The color of a pixel".utf8),
          commits[0].record.offset == 0,
          let file = Bundle.main.url(forResource: "page-3", withExtension: "reply")
    else { throw PageFailure.output }
    let reference = try Data(contentsOf: file)
    let end = 36 + 1024 * 256 * 4
    guard reference.count >= end,
          commits[0].bytes == reference.subdata(in: 36..<end)
    else { throw PageFailure.output }
}

guard CommandLine.arguments.count == 1 else { exit(2) }
DispatchQueue.global(qos: .userInitiated).async {
    do {
        try checkPage()
        print("Both services delivered the fixture URL, title and 1048576 RGBA bytes")
        exit(0)
    } catch {
        fputs("Service fixture did not match.\n", stderr)
        exit(1)
    }
}
dispatchMain()

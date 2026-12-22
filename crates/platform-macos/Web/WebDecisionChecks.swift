import WebKit

@MainActor
enum WebDecisionChecks {
    static func run() throws {
        let click = WebIntent(kind: .linkActivated, method: "GET", active: true, mainSource: true)
        guard click.link, click.download(enabled: true) == .download,
              click.download(enabled: false) == .cancel else {
            throw WebChecks.Failure("Download unavailable on an explicit link")
        }
        let blocked = [
            WebIntent(kind: .linkActivated, method: "POST", active: true, mainSource: true),
            WebIntent(kind: .linkActivated, method: "GET", active: false, mainSource: true),
            WebIntent(kind: .linkActivated, method: "GET", active: true, mainSource: false),
            WebIntent(kind: .other, method: "GET", active: true, mainSource: true),
            WebIntent(kind: .formResubmitted, method: "GET", active: true, mainSource: true),
        ]
        for intent in blocked where intent.link || intent.download(enabled: true) != .cancel {
            throw WebChecks.Failure("Implicit download or unsolicited pop-up allowed")
        }
        let resubmit = WebIntent(kind: .formResubmitted, method: "POST", active: true, mainSource: true)
        guard !resubmit.allowsNavigation, !resubmit.restorableRead else {
            throw WebChecks.Failure("Form replay permitted")
        }
        let upload = URL(string: "https://read.invalid:9000/doc")!
        guard WebIntent.uploadOrigin(upload, scheme: "https", host: "read.invalid", port: 9000)
                == "https://read.invalid:9000",
              WebIntent.uploadOrigin(upload, scheme: "https", host: "read.invalid", port: 0) == nil,
              WebIntent.uploadOrigin(upload, scheme: "https", host: "other.invalid", port: 9000) == nil,
              WebIntent.uploadOrigin(upload, scheme: "http", host: "read.invalid", port: 9000) == nil
        else { throw WebChecks.Failure("File picker would display the wrong origin") }
        for capture in [WKMediaCaptureType.camera, .microphone, .cameraAndMicrophone] {
            guard WebIntent.permission(capture) == .deny else {
                throw WebChecks.Failure("Unsupported media grant")
            }
        }
    }
}

# 184 · Managed service contracts

**2026-12-23 · M4 · A03, S01–S04 · Documentation review only**

Keep production adoption blocked for both the interpreted renderer
and the network broker. None of the reviewed service contracts
establishes all three requirements below. This assessment covers
documented guarantees on the intended macOS path. It makes no claim
about undocumented behavior or future SDKs.

1. Require the operating system to select the approved executable
   identity before service code runs.
2. Give each admitted operation a fresh worker. Confirm cancellation
   and retirement before allowing a replacement.
3. Obtain the terminal status and resource use for that same worker.
   Keep live enforcement and storage confinement separate obligations.

## App-bundled services

Apple describes [XPC](https://developer.apple.com/documentation/xpc)
as one service process per client. Its [session requirement](https://developer.apple.com/documentation/xpc/xpcsession/init(xpcservice:targetqueue:options:requirement:cancellationhandler:))
checks received messages. A new session therefore supplies no documented
guarantee of a fresh process. The [responsible constraint](https://developer.apple.com/documentation/security/applying-launch-environment-and-library-constraints)
checks the initiating app. It does not let the app select an exact service
hash before entry. [ADR 175](175-signed-xpc.md) verifies a signed service
file and message peers. Its spent receipt applies only to one activation.

ExtensionFoundation's [default scope](https://developer.apple.com/documentation/extensionfoundation/appextensionpoint/scope)
restricts extensions to the host bundle. Its [enhanced security](https://developer.apple.com/documentation/extensionfoundation/appextensionpoint/enhancedsecurity)
can require a restrictive sandbox. Both help constrain eligible code.
[AppExtensionProcess](https://developer.apple.com/documentation/extensionfoundation/appextensionprocess)
can still refer to an existing process. The [interruption callback](https://developer.apple.com/documentation/extensionfoundation/appextensionprocess/configuration/oninterruption)
has no status or resource arguments. A second reference and a closure
without accounting cannot establish worker turnover and final usage.

## Other candidates

BrowserEngineKit distinguishes a [new web content instance](https://developer.apple.com/documentation/browserenginekit/webcontentprocess/init(bundleidentifier:oninterruption:))
from the single instance per identifier for [networking](https://developer.apple.com/documentation/browserenginekit/networkingprocess/init(bundleidentifier:oninterruption:))
and [rendering](https://developer.apple.com/documentation/browserenginekit/renderingprocess/init(bundleidentifier:oninterruption:)).
The initializer pages list macOS. The [framework](https://developer.apple.com/documentation/browserenginekit)
and [web content entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.web-browser-engine.webcontent)
list iOS and iPadOS. Do not assume eligibility on native macOS or
request an entitlement based on the symbol pages.

[Registered helpers](https://developer.apple.com/documentation/servicemanagement/smappservice/status-swift.enum)
add installation and authorization requirements. A registration status
does not establish an operation's exit status, CPU time or peak memory.
The [earlier review](161-service-seal.md) separates registered jobs from
bundled services. No new installation or privilege is authorized.

## Reconsideration

Reopen this decision when a supported contract specifies the missing
guarantees for each role. Trace the selected image, admitted operation,
retirement and usage to the same instance. Keep the existing
[gate checklist](../gates.md#m4-and-m5--shared-isolation) until that path
has been measured. Accepting process reuse or changing the evidence
required for retirement would change the isolation contract and needs
a separate owner decision. Ayan made it on 2026-12-23 by accepting
[ADR 236](236-worker-contract.md). This review itself changed no code or
persistent state.

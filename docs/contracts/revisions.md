# Revisions through 0.32

## Revision record

| Revision | Date | Change and evidence |
| --- | --- | --- |
| 0.32 | 2026-12-22 | [Signed reader presentation](../progress/2026-12-22-presentation.md#signed-reader-presentation) displays checked pixels in a native tab. |
| 0.31 | 2026-12-22 | [Checked frame ownership](../progress/2026-12-22-presentation.md#checked-frame-ownership) at the host presentation boundary. |
| 0.30-image-admission.1 | 2026-12-22 | M4, R07, A03, S03 [interpreted image admission](../progress/2026-12-22-isolation.md#interpreted-image-admission) for local fallback under the existing fuel ceiling. |
| 0.30 | 2026-12-22 | [Broker reply pipes](../progress/2026-12-22-services.md#broker-reply-pipes) validate both lengths before receiving bytes. |
| 0.29 | 2026-12-22 | [Bounded renderer pipes](../progress/2026-12-22-services.md#bounded-renderer-pipes) check sizes before copying bulk data. |
| 0.28-chain-evidence.1 | 2026-12-22 | M4, F03, S04 [retained root paths](../progress/2026-12-22-trust.md#retained-root-paths) with historical server certificates and fixed times in offline tests only. |
| 0.28-navigation-proof.1 | 2026-12-22 | M2, B2, B06–B09, N01–N02 [native navigation proof](../progress/2026-12-22-native.md#native-navigation-proof) with test-only fixture replies and exact counters. |
| 0.28-image-review.1 | 2026-12-22 | M4, R07, A03, S03 [image decoder costs](../progress/2026-12-22-isolation.md#image-decoder-costs) and mixed-format store boundaries. No change to limits or public gates. |
| 0.28 | 2026-12-22 | [Combined Swift build](../progress/2026-12-22-presentation.md#combined-swift-build) separates the two service interfaces. |
| 0.27 | 2026-12-22 | [Signed page client](../progress/2026-12-22-presentation.md#signed-page-client) for the two offline services. |
| 0.26 | 2026-12-22 | [Controlled page driver](../progress/2026-12-22-presentation.md#controlled-page-driver) for a two-service fixture host. |
| 0.25 | 2026-12-22 | [External raster receipts](../progress/2026-12-22-presentation.md#external-raster-receipts) for bounded single-use replies. |
| 0.24-renderer-requests.1 | 2026-12-22 | M4, A03, S01–S03 [signed renderer requests](../progress/2026-12-22-services.md#signed-renderer-requests) on fixed fixtures only. |
| 0.24-broker-pictures.1 | 2026-12-22 | M4, A03, F01–F04, N01–N02, S01–S03 [signed image receipts and access checks](../progress/2026-12-22-services.md#signed-image-receipts-and-access-checks) passed on both signed broker builds. Mixed tabs refused at startup. |
| 0.24 | 2026-12-22 | [Document receipts](../progress/2026-12-22-presentation.md#document-receipts) through discovery and the final frame. |
| 0.23-record-sync.1 | 2026-12-22 | M2, P02–P04 [native Library recovery](../progress/2026-12-22-native.md#native-library-recovery) after an uncertain commit. Test coverage only. |
| 0.23-broker-service.1 | 2026-12-22 | M4, A03, F01–F04, N01–N02, S01–S03 [signed offline broker](../progress/2026-12-22-services.md#signed-offline-broker) with controlled v2 pipes. |
| 0.23 | 2026-12-22 | [Evidence by component](../progress/2026-12-22-native.md#evidence-by-component) for the latest shell and launch changes. |
| 0.22 | 2026-12-22 | [Launcher access checks](../progress/2026-12-22-isolation.md#launcher-access-checks) in the service and disposable tools. |
| 0.21 | 2026-12-22 | [Launcher storage controls](../progress/2026-12-22-isolation.md#launcher-storage-controls) across signed child processes. |
| 0.20-trust-filter.1 | 2026-12-22 | M4, F03, S04 [offline trust filter](../progress/2026-12-22-trust.md#offline-trust-filter) excludes the three dated root keys. Public loading stays blocked. |
| 0.20-host-recovery.1 | 2026-12-22 | M2, B5, B13, N01–N02, A01–A02 [signed fixture loss and recovery](../progress/2026-12-22-native.md#signed-fixture-loss-and-recovery). Test-only helper exits during replacement and idle. No change to normal navigation or gates. |
| 0.20 | 2026-12-22 | [Native delivery and relaunch](../progress/2026-12-22-native.md#native-delivery-and-relaunch) in the signed profile harness. |
| 0.19-broker-review.1 | 2026-12-22 | M4, F03, S04 [trust and dependency review](../progress/2026-12-22-trust.md#broker-trust-review). Three compiled roots have dated distrust rules absent from the anchor data. Public use remains blocked. |
| 0.19-fixture-actions.1 | 2026-12-22 | M2, B11–B12, D01, S01 [offscreen action workflows](../progress/2026-12-22-native.md#offscreen-action-workflows) use the offline Rust model in a separate Mac test executable. No change to product authority. |
| 0.19 | 2026-12-21 | [Signed styled page replay](../progress/2026-12-21-launcher.md#signed-styled-page-replay) through discovery and raster children. |
| 0.18 | 2026-12-21 | [Full-size launch requests](../progress/2026-12-21-launcher.md#full-size-launch-requests) under the existing v2 and worker limits. |
| 0.17 | 2026-12-21 | [Broker trust selection](../progress/2026-12-21-peer-review.md#broker-trust-selection) through the controlled DNS and TLS path. |
| 0.16-address-review.1 | 2026-12-21 | M4, F01–F02, N2 [special-purpose address review](../progress/2026-12-21-peer-review.md#special-purpose-address-review) for literals and supplied DNS answers. |
| 0.16-launch-identity.1 | 2026-12-21 | M4, A03, S01–S03, V03 [launcher identities](../progress/2026-12-21-launcher.md#launcher-identities) for the offline test only. |
| 0.16-relaunch.1 | 2026-12-21 | M2, P01–P04 [signed profile relaunch](../progress/2026-12-21-shell-integration.md#signed-profile-relaunch) checks for same-origin privacy, opt-in tabs, clear, interrupted replacement, uncertain directory sync and invalid records. No change to capture defaults or gates. |
| 0.16-async-shell.1 | 2026-12-21 | M2, B2, B5, A01–A02, N01–N02 [native fixture replacement](../progress/2026-12-21-shell-integration.md#native-fixture-replacement) and cancellation. |
| 0.16 | 2026-12-21 | [Launcher integration](../progress/2026-12-21-launcher.md#launcher-integration) in the complete Mac verification suite. |
| 0.6-launch-study.1 | 2026-12-21 | M4, A03, R08–R09, S02–S03, V03 [offline launch study](../progress/2026-12-21-launcher.md#offline-launch-study). Measure only a dedicated sandboxed launcher and fresh signed children. Existing gates and one-shot checks stand. |
| 0.15a | 2026-12-21 | [Resident memory review](../progress/2026-12-21-launcher.md#resident-memory-review) for S03–S04. |
| 0.15 | 2026-12-21 | [One-shot verification](../progress/2026-12-21-launcher.md#one-shot-signed-renderer). XPC relaunch exceeds the production deadline. |
| 0.6-signed-xpc.2 | 2026-12-21 | B5, A03, S01–S03 [one-shot signed renderer](../progress/2026-12-21-launcher.md#one-shot-signed-renderer) with access denials in each painting process. |
| 0.6-signed-xpc.1 | 2026-12-21 | A03, R08–R09, S02–S03 [signed frame comparison](../progress/2026-12-21-launcher.md#signed-frame-comparison). |
| 0.14 | 2026-12-21 | [Current state and acceptance evidence](../progress/2026-12-21-shell-integration.md#integrated-checkpoint). Reorganized the component contracts without changing the release gates. |
| 0.6-shellrecords.1 | 2026-12-21 | B01–B03, B10, D01, P01–P04 [native offline Library](../progress/2026-12-21-records.md#native-offline-library). |
| 0.6-nav.1 | 2026-12-21 | B2, B5, N01–N02 [provisional reader navigation](../progress/2026-12-21-records.md#provisional-reader-navigation) on bundled fixtures. |
| 0.6-receipts.1 | 2026-12-21 | A03, B06–B09, F01–F04, N01–N02, S01–S03 [controlled broker receipts](../progress/2026-12-21-pipeline.md#controlled-broker-receipts). |
| 0.6-ipc-broker.1 | 2026-12-21 | A03, F01–F04, N01–N02, S01–S03 [controlled broker process](../progress/2026-12-21-pipeline.md#controlled-broker-process). |
| 0.6-trust.3 | 2026-12-21 | F03, S03 [discarded session tickets](../progress/2026-12-21-transport.md#discarded-session-tickets). |
| 0.6-trust.2 | 2026-12-21 | F03 [TLS signature choices](../progress/2026-12-21-transport.md#tls-signature-choices). |
| 0.6-trust.1 | 2026-12-21 | F03, S04 [offline root selection](../progress/2026-12-21-transport.md#offline-root-selection). |
| 0.6-controls.1 | 2026-12-21 | F02–F04, S03 [inert response metadata](../progress/2026-12-21-transport.md#inert-response-metadata) for controlled N2–N3. |
| 0.6-connector.2 | 2026-12-21 | F02–F03, S01–S03 [inactive socket adapter](../progress/2026-12-21-pipeline.md#inactive-socket-adapter). |
| 0.6-connector.1 | 2026-12-21 | F01–F04, N02, S01–S03 [controlled broker I/O](../progress/2026-12-21-pipeline.md#controlled-broker-io). |
| 0.6-containment.1 | 2026-12-21 | A03, S01–S04 [renderer storage assessment](../progress/2026-12-21-containment.md#renderer-storage-assessment). S1 remains blocked. |
| 0.6-interaction.4 | 2026-12-21 | J01–J02, S03 [time, heap and stack probes](../progress/2026-12-21-script.md#script-budget-boundaries). No limit change. |
| 0.6-interaction.3 | 2026-12-21 | J01–J02, S03 [fixture job accounting](../progress/2026-12-21-script.md#fixture-job-accounting). |
| 0.6-limits.3 | 2026-12-21 | S03, A03 [renderer process controls](../progress/2026-12-21-containment.md#renderer-process-controls). |
| 0.6-limits.2 | 2026-12-21 | S03, V03 [signed worker resource samples](../progress/2026-12-21-containment.md#signed-worker-resource-samples) at fixture maxima. |
| 0.6-limits.1 | 2026-12-21 | S01–S03 [worker storage probe](../progress/2026-12-21-containment.md#worker-storage-probe) and file growth restriction. |
| 0.6-authority.2 | 2026-12-21 | B11–B12, P01–P04, S01–S03 [synthetic transfers](../progress/2026-12-21-records.md#synthetic-transfers). |
| 0.6-authority.1 | 2026-12-21 | B12, N01–N02, S01–S03 [offline decisions](../progress/2026-12-21-records.md#foreground-decisions). |
| 0.6-interaction.2 | 2026-12-21 | J03, N04, P01–P04 [silent request comparisons and fixture reopens](../progress/2026-12-21-script.md#silent-request-comparisons). |
| 0.6-interaction.1 | 2026-12-21 | J01–J03, N01–N02, S03 [navigation during a timer](../progress/2026-12-21-script.md#navigation-during-a-timer). |
| 0.6-inline.3 | 2026-12-21 | R07–R08 [pending inline images](../progress/2026-12-21-acceptance.md#pending-inline-images). |
| 0.6-inline.2 | 2026-12-21 | R06–R08 [inline fragments](../progress/2026-12-21-acceptance.md#inline-fragments). |
| 0.6-inline.1 | 2026-12-21 | R06–R08 [block image placement](../progress/2026-12-21-acceptance.md#block-image-placement). |
| 0.6-dns.1 | 2026-12-21 | [Offline DNS messages](../progress/2026-12-21-transport.md#offline-dns-messages) for F02 and S03. |
| 0.6-audit.1 | 2026-12-21 | G1–G4, V01–V04 [M2–M5 evidence review](../progress/2026-12-21-review.md#single-engine-gate-review) and [open checks](../gates.md). No contract change. |
| 0.6-profile.4 | 2026-12-21 | [Interrupted profile save](../progress/2026-12-21-records.md#interrupted-profile-save) for P01–P04 and V01. |
| 0.6-profile.3 | 2026-12-21 | [Profile bridge](../progress/2026-12-21-records.md#profile-bridge) for A01–A03, B10 and P01–P04. |
| 0.6-script.4 | 2026-12-21 | [Offline forms and fetch](../progress/2026-12-21-script.md#offline-forms-and-fetch) for J03 and N04. |
| 0.6-script.3 | 2026-12-21 | [Event and render replay](../progress/2026-12-21-script.md#event-and-render-replay) for J01–J02, R08–R09. |
| 0.6-worker.3 | 2026-12-21 | A03, R05–R09, S01–S03 [raster parity](../progress/2026-12-21-pipeline.md#raster-parity). |
| 0.6-wpt.1 | 2026-12-21 | [Offline CSS color vectors](../progress/2026-12-21-acceptance.md#offline-css-color-vectors) for R05, V02 and X1. |
| 0.6-worker.2 | 2026-12-21 | A03, N01–N02, R05–R09, S01–S03 [raster child](../progress/2026-12-21-pipeline.md#raster-child). |
| 0.6-worker.1 | 2026-12-21 | A03, R08–R09, S01–S03 [raster IPC v2](../progress/2026-12-21-pipeline.md#raster-ipc-v2). |
| 0.6-profile.2 | 2026-12-21 | [Fixture transactions](../progress/2026-12-21-records.md#fixture-transactions) for P01–P04 and S03. |
| 0.6-profile.1 | 2026-12-21 | [Offline record policy](../progress/2026-12-21-records.md#offline-record-policy) for B10 and P01–P04. |
| 0.6-script.2 | 2026-12-21 | [Bounded DOM edits](../progress/2026-12-21-script.md#bounded-dom-edits) for J02, R03 and S03. |
| 0.6-script.1 | 2026-12-21 | [Script worker limits](../progress/2026-12-21-script.md#script-worker-limits) for J01, S01–S04. |
| 0.6-safety.2 | 2026-12-21 | M6 G4, V03 [two Linux baseline runs](../progress/2026-12-21-measurement.md#linux-rendering-baseline) at one revision. |
| 0.6-safety.1 | 2026-12-21 | M6 G4, V03 [offline benchmark](../progress/2026-12-21-measurement.md#offline-benchmark). |
| 0.9c | 2026-12-21 | [Escaped color functions](../progress/2026-12-21-acceptance.md#escaped-color-functions) for R05, X1. |
| 0.9b | 2026-12-21 | [Stream assembly](../progress/2026-12-21-transport.md#stream-assembly) for F03 and S03. |
| 0.6-coding.3 | 2026-12-21 | [Controlled HTTP content coding](../progress/2026-12-21-transport.md#controlled-http-coding) for F01–F04 and S03. |
| 0.6-coding.2 | 2026-12-21 | [Gzip wrapper](../progress/2026-12-21-transport.md#gzip-wrapper) for F03, R07 and S03. |
| 0.6-coding.1 | 2026-12-21 | [Shared streaming zlib decoder](../progress/2026-12-21-transport.md#shared-zlib) for R07, F03 and S03. |
| 0.12b | 2026-12-21 | [Stream-only renderer](../progress/2026-12-21-containment.md#stream-only-renderer) for A03 and S02. |
| 0.6-readiness.1 | 2026-12-21 | A03, F01–F04, N01–N05, S01–S04 [offline M4 readiness review](../progress/2026-12-21-review.md#network-readiness-review). Public loading remains blocked. |
| 0.6-check-m4.1 | 2026-12-21 | M4 · A03, F01–F04, N01–N02, S01–S04 [interpreted renderer and broker review](../progress/2026-12-21-review.md#interpreted-renderer-readiness). Guest storage evidence only. Public gate unchanged. |
| 0.13f | 2026-12-21 | [Resource admission](../progress/2026-12-21-pipeline.md#resource-admission) for F02–F04, S02–S03. |
| 0.13e | 2026-12-21 | [Cross-tab admission](../progress/2026-12-21-pipeline.md#cross-tab-admission) for S03, N01 and F03. |
| 0.13d | 2026-12-21 | [Separate process delivery](../progress/2026-12-21-pipeline.md#separate-process-delivery) for A03, N02 and F02. |
| 0.13c | 2026-12-21 | [Signed host isolation](../progress/2026-12-21-containment.md#signed-host-isolation) with Wasmi for B5 and S1. |
| 0.13b | 2026-12-21 | [Guest storage denial](../progress/2026-12-21-containment.md#guest-storage-denial) with positive native control. |
| 0.13a | 2026-12-21 | [Interpreted worker](../progress/2026-12-21-containment.md#interpreted-worker) for A03 and S01–S04. |
| 0.13 | 2026-12-21 | [Isolation runtime approval](../progress/2026-12-21-review.md#isolation-runtime-approval) for S01–S04. |
| 0.12d | 2026-12-21 | [Signed child lifecycle](../progress/2026-12-21-containment.md#signed-child-lifecycle) for B5 and S1. |
| 0.12c | 2026-12-21 | [Import-free module](../progress/2026-12-21-review.md#import-free-module) experiment for A03, S1–S3. |
| 0.12a | 2026-12-21 | [Signed host checks](../progress/2026-12-21-records.md#signed-host-checks) for S1 host and P1–P2. |
| 0.12-network | 2026-12-21 | [Owner authorization](../progress/2026-12-21-review.md#broker-authorization) limited to the isolated broker. |
| 0.12 | 2026-12-21 | [M3 acceptance](../progress/2026-12-21-acceptance.md#styled-document-acceptance) and [storage limitation](../progress/2026-12-21-containment.md#worker-storage-probe). |
| 0.11b | 2026-12-21 | [Broker DNS lifecycle](../progress/2026-12-21-transport.md#broker-dns-lifecycle) for F01–F03 and N02. |
| 0.11a | 2026-12-21 | [Reader acceptance replay](../progress/2026-12-21-acceptance.md#reader-acceptance-replay) at pinned widths for R4–R6 and N1. |
| 0.11 | 2026-12-21 | [Isolated discovery](../progress/2026-12-21-pipeline.md#isolated-discovery) for N03 and F01–F04. |
| 0.10 | 2026-12-21 | [HTTPS to pixels](../progress/2026-12-21-pipeline.md#https-to-pixels) for F01–F04, R07–R09 and A03. |
| 0.9a | 2026-12-21 | [Evidence index and structural checks](../progress/2026-12-21-review.md#evidence-index). |
| 0.9 | 2026-12-21 | [Controlled HTTPS](../progress/2026-12-21-pipeline.md#controlled-https) across F01–F04. |
| 0.8 | 2026-12-21 | [Design workflow](../progress/2026-12-21-shell.md#design-workflow) and M7 acceptance. |
| 0.7a | 2026-12-21 | [Rust frame presentation](../progress/2026-12-21-rendering.md#rust-frame-presentation) for A02, R07–R09. |
| Earlier | 2026-12-21 | [Detailed revision history](../progress/2026-12-21.md) including parallel components. |

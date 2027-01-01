# Design decisions

| Record | State | Scope |
| --- | --- | --- |
| [006 · Project maintenance](006-maintenance.md) | Accepted | Documentation, module size and comments |
| [009 · Fixture styles](009-styles.md) | Adopted for M3 fixtures | Independent Rust CSS and in-memory lookup |
| [010 · Fixture image decoding](010-image-decoding.md) | Adopted for M3 | Document budgets and safe Rust PNG and DEFLATE |
| [013 · One browser engine](013-one-engine.md) | Accepted | Owner-approved build policy and migration |
| [014 · Pinned font and run positions](014-fonts.md) | Accepted | R07, S03–S04 offline font path |
| [015 · Baseline JPEG](015-baseline-jpeg.md) | Accepted | Single-scan storage, inverse transform and sampling |
| [016 · Offline resource boundary](016-resource-boundary.md) | Accepted | URL subset, origin identity and offline resource policy |
| [019 · Single-use fixture pipes](019-fixture-ipc.md) | Adopted for offline M4 | Versioned layout requests and text geometry |
| [020 · Offline TLS](020-tls.md) | Accepted for M4 component work | TLS 1.3 byte stream and trust boundary |
| [021 · CPU frame replay](021-cpu-paint.md) | Adopted for M3 fixtures | Physical pixels, mask lifetime and sibling faces |
| [022 · Offline static resource broker](022-offline-broker.md) | Accepted | Controlled scheduling, deadlines and static response policy |
| [023 · Compiled scripting experiments](023-script.md) | Adopted for M5 components | Worker isolation, QuickJS and queue budgets |
| [024 · Offline profile](024-offline-profile.md) | Adopted for M2 fixtures | Normal records, user intent and stale writes |
| [025 · Single-use raster exchange](025-raster-ipc.md) | Adopted for offline M4 | Document resources, viewport pixels and inert hit metadata |
| [027 · Offline WPT color observations](027-offline-wpt.md) | Adopted for X1 component checks | Source pin, computed style observations and failure review |
| [028 · Controlled content coding](028-content-coding.md) | Accepted for M4 component tests | Shared DEFLATE, HTTP decoding and cumulative budgets |
| [030 · Paired offline DNS messages](030-offline-dns.md) | Adopted for M4 component tests | Complete A and AAAA replies, alias agreement and endpoint pinning |
| [032 · Resource discovery](032-discovery.md) | Offline | Two isolated passes before rasterization |
| [033 · Offline actions](033-offline-actions.md) | Adopted for M2 fixtures | Foreground identity, revocation and synthetic transfers |
| [034 · Secondary promise budget](034-job-admission.md) | Offline | J01–J02 and S03 fixture admission and VM limits |
| [035 · Renderer limits](035-worker-limits.md) | Adopted for macOS fixtures | Process restrictions and shared storage |
| [036 · Broker authority](036-broker-authority.md) | Owner approved, inactive | Separate restricted network broker |
| [037 · Single-hop broker I/O](037-controlled-connector.md) | Offline | Numeric peers, cancellation and bounded waits |
| [038 · Renderer storage](038-renderer-storage.md) | Assessment only | Native extension limits and import-free WebAssembly |
| [039 · Import-free Wasmi](039-wasmi.md) | Owner approved | Isolation only inside the signed renderer worker |
| [040 · Offline TLS interoperability](040-tls-interop.md) | Offline | Pinned Mozilla anchors, signature policy and discarded tickets |
| [041 · Inert response metadata](041-inert-metadata.md) | Controlled M4 | Static 200 field grammar and threat review |
| [042 · Controlled broker pipes](042-broker-ipc.md) | Offline | Per-document synthetic delivery and cancellation |
| [044 · Native Library](044-native-library.md) | Adopted for M2 | Ordinary windows, manual snapshots and ordered profile edits |
| [046 · Provisional reader navigation](046-reader-navigation.md) | Adopted for M2 fixtures | Per-tab generations, redirects, preparation and cancellation |
| [047 · Controlled broker receipts](047-broker-receipts.md) | Offline | Final URL, role and failure checks on private v2 pipes |
| [049 · Dedicated launch study](049-launch-study.md) | Assessment only | Offline XPC timing with fresh sandbox-inheriting children |
| [050 · Launcher identities](050-launch-identity.md) | Test only | Two XPC signing requirements and per-spawn raster verification |
| [051 · Native fixture replacement](051-native-navigation.md) | Adopted for M2 | Bounded preparation, delivery, cancellation and retained tabs |
| [052 · Special-purpose address exclusions](052-special-addresses.md) | Offline | F01–F02, dated IANA comparison for literals and DNS answers |
| [054 · Broker trust review](054-broker-trust.md) | Assessment only | F03, S04, Mozilla distrust dates, target inventory and updates |
| [055 · Offscreen action controls](055-fixture-actions.md) | Test only | M2 AppKit checks with synthetic gestures and real Rust decisions |
| [056 · Exclude dated root keys](056-trust-filter.md) | Offline | F03, S04, reviewed anchor membership and constraints |
| [057 · Signed host recovery](057-host-recovery.md) | Test only | M2, B5, independent helper exit, native queue delivery and manual recovery |
| [058 · Signed offline broker](058-broker-service.md) | Test only | Mutual XPC signing checks and controlled v2 delivery in a separate sandbox |
| [060 · Document receipts](060-document-receipts.md) | Offline | Redirect address, delivery sequence and checked raster commitment |
| [061 · Broker image receipts](061-broker-pictures.md) | Test only | Fixed image actions, caller and tab selection, service access checks |
| [062 · Signed renderer requests](062-renderer-requests.md) | Test only | Fixed discovery and raster packets through the signed client |
| [063 · Controlled page host](063-controlled-page.md) | Test only | One owner for fixed broker and renderer receipts |
| [064 · Native navigation proof](064-navigation-proof.md) | Test only | Fixed replies and reader counters through native fixture jobs |
| [065 · Image decoder costs](065-image-costs.md) | Assessment only | M4, R07, A03, S03, live RGBA accounting, scratch and whole-raster fuel exhaustion |
| [067 · Bounded renderer pipes](067-bounded-pipes.md) | Test only | Independent length and pipe checks before copying |
| [068 · Interpreted image admission](068-image-admission.md) | Controlled M4 | A03, R07, S03, local fallback before expensive expansion |
| [069 · Signed page resources](069-page-resources.md) | Test only | M4, A03, S03, V03, aggregate CPU, peak RSS, sampled heap and byte counts |
| [070 · Static response review](070-static-response-review.md) | Controlled M4 | F02–F04, R01, redirect declarations, text encoding and pre-dispatch gaps |
| [071 · Disposable paint checkpoint](071-paint-checkpoint.md) | Test only | M4, A03, B13, R08–R09, S03, verified partial fill, stop and explicit recovery |
| [072 · Offline address classification](072-entry-policy.md) | Adopted for M2 fixtures | B06–B09, N03–N05, submitted hosts, fixture precedence and transient search intent |
| [074 · Signed tab recovery](074-tab-recovery.md) | Test only | M2, B5, B13, A01–A03, N01–N02, signed reloads, premature exit and idle owner loss |
| [075 · Reader action controls](075-actions-shell.md) | Test only | M2, B3–B4, scoped synthetic control dispatch and selected fixture lifetime |
| [076 · Remove one ordinary visit](076-history-removal.md) | Adopted for M2 | B03, B10, D01, P04, matching saved tabs and retained navigation |
| [077 · Concurrent signed pages](077-page-pressure.md) | Test only | M4, A03, S03, V03, two admitted document workers and one isolated cancellation |
| [078 · Manual retry](078-manual-retry.md) | M2 fixtures | One-use failure context with original history movement |
| [080 · One compiled MDN page](080-offline-page.md) | Test only | M5, J01–J02, R03, S04, unchanged teaching example and local event dispatch |
| [082 · Controlled broker descriptors](082-broker-stdio.md) | Offline | M4, A03, S01–S03, child stdio, descriptor exclusion and exclusive reaping |
| [083 · Packaged renderer](083-packaged-renderer.md) | Offline development | M4, A03, S01–S03, sealed scans and raster with a probe-free tool |
| [084 · Delegated clicks](084-mdn-delegation.md) | Test only | M5, J01–J02, R03, R05, R08, S04, compiled MDN tiles and propagation stops |
| [085 · Calculated box edges](085-calculated-edges.md) | Offline fixtures | R05–R06, X1, bounded sums and width-dependent padding |
| [086 · Signed launch review](086-production-launch.md) | Assessment only | M4, A03, S01–S04, caller identity, launch integrity and child retirement |
| [087 · Controlled broker stop](087-broker-stop.md) | Offline | M4, A03, F03, N01–N02, S02–S03, bounded pipe waits, terminal status and capacity |
| [088 · Active packaged stop](088-active-stop.md) | Controlled M4 | A03, B13, S02–S03, client deadline and explicit termination receipt |
| [089 · Calculated style memory](089-style-memory.md) | Assessment only | M6, V03, S03, R05–R06, paired native release RSS and value sizes |
| [090 · Signed broker Stop](090-broker-lease.md) | Controlled M4 | A03, F03, N01–N02, S02–S03, shared XPC deadline, checked cleanup and same-service recovery |
| [091 · Compact computed edges](091-compact-edges.md) | Offline fixtures | M6, R05–R06, S03, V01–V03, inline coefficients and grouped unit tags |
| [092 · Page path](092-page-path.md) | Plan | M4, A01–A03, B06–B09, F01–F04, N01–N05, S01–S03, roles, service contracts and activation order |
| [093 · Network child](093-live-broker.md) | Not activated | M4, F01–F04, N01–N05, S01–S04, sockets, system resolver, public intent, clock window and build guard |
| [094 · Page packets](094-page-packets.md) | Controlled M4 | A03, R08–R09, N01–N02, S01–S03, v4 policy and app validation, tall pages, 64 KiB renderer and launcher contract |
| [095 · Page session](095-page-session.md) | Offline | M4, A01–A03, B06–B09, F02–F03, N01–N05, S01–S03, load order, retirement, bands and typed failures |
| [096 · Signed composition](096-signed-pages.md) | Controlled M4 | A03, N01–N05, S01–S03, two XPC services and the session coordinator |
| [097 · Broker service](097-broker-service.md) | Controlled component | M4, A03, F01–F04, N01–N05, S01–S03, public pipe contract, page budgets, response headers and the packaged service |
| [098 · Script session](098-script-session.md) | Test only | M5, J01–J03, S02–S03, fixed inputs, frames per task and document replacement |
| [099 · Page launcher](099-page-launcher.md) | Controlled M4 | A03, B13, N01–N02, S01–S03, bounded v4 calls, child receipts and recovery |
| [100 · Local development identity](100-local-identity.md) | Opt-in offline | A03, S01–S04, authenticated signer and build pairing |
| [101 · Session page packets](101-session-v4.md) | Offline | M4, A03, F04, N01–N02, R05, R08–R09, S02–S03, document policy and window validation across v4 calls |
| [102 · Independent pre-trial review](102-trial-review.md) | Public use blocked | M4, F02–F03, S04, IANA, Mozilla roots, alternate certificates and dependency provenance |
| [103 · Offline certificate exclusions](103-certificate-status.md) | Public use blocked | M4, F03, S04, verified path denials, CRL limits and CT policy |
| [104 · Bind a helper pin at launch](104-launch-binding.md) | Prototype only | M4, A03, S01–S04, parent-enforced launch requirements for synthetic arm64 helpers |
| [105 · Audit coverage](105-audit-scope.md) | Assessment only | M4, A03, F03, S04, original reports, locked target inputs, support and signed build assumptions |
| [106 · Native baseline replay](106-native.md) | Measurements | M6, V03, stage timings and shared-host noise |
| [107 · Composed callers](107-composed-pins.md) | Opt-in offline | M4, A03, S01–S03, one development signer refusal per service |
| [108 · Offline WPT line height](108-line-height.md) | Partial M6 evidence | X1, V01–V02, R05–R06, literal calls, declaration counts, pixel results and known gaps |
| [109 · Five-role isolation matrix](109-isolation-matrix.md) | Assessment only | M4, A03, F02, S01–S03, signed composition versus offline reader, denials, bounds and missing controls |
| [110 · Calculated line height](110-line-calc.md) | Offline fixtures | M6, X1, V01–V02, R05–R06, bounded sums resolved before inheritance |
| [111 · Broker receipt freshness](111-broker-freshness.md) | Offline | M4, A03, N01–N02, S02–S03, Rust session admission before URL and body copies |
| [112 · Synthetic issuer status](112-issuer-status.md) | Test only | M4, F03, S03–S04, complete CRLs, freshness and rollback on one generated path |
| [113 · Embedded CT counts](113-ct-model.md) | Test only | M4, F03, S04, log states, operator diversity, lifetime tiers and list age without authenticated CT |
| [114 · Compiler inputs](114-audit-evidence.md) | Offline evidence | M4, A03, F03, S04, unpacked registry equality and Linux compiler inputs |
| [115 · Container units in line height](115-line-sign.md) | Offline fixtures | M6, X1, V01–V02, R05–R06, typed products, sign and definite container widths |
| [116 · Offline WPT display](116-display-vectors.md) | Partial M6 evidence | X1, V01–V02, R05–R06, paired display calls, declaration rejection and scripted skips |
| [117 · Retained viewport costs](117-viewport-cost.md) | Offline | M6, V03–V04, repeated scroll and width changes on six Linux workloads |
| [118 · Normal flow display aliases](118-display-flow.md) | Offline fixtures | M6, X1, V01–V02, R05–R06, existing block and inline modes, geometry and pixels |
| [119 · Viewport allocation requests](119-viewport-alloc.md) | Opt-in offline | M6, V03–V04, Rust calls and requested bytes per scroll, layout and repaint |
| [120 · Block layout storage](120-layout-storage.md) | Offline | M6, R06, R08–R09, S03, V01–V04, bounded span reuse and suspended inline edges |
| [121 · Historical SCT signatures](121-ct-reference.md) | Linux test only | M4, F03, S04, three pinned keys and OpenSSL controls on the Amazon path |
| [122 · Offline WPT white-space](122-white-space-vectors.md) | Partial M6 evidence | X1, V01–V02, R05–R06, direct keyword and shorthand calls with two prior whitespace states |
| [123 · White-space aliases](123-space-flow.md) | Offline | M6, X1, R05–R06, V01–V02, collapse with wrapping and preserve without wrapping |
| [124 · Collapse whitespace without wrapping](124-nowrap.md) | Offline | M6, X1, R05–R06, R08–R09, S03, V01–V02, nowrap groups, image boundaries and forced breaks |
| [125 · Modern RGB literals](125-modern-rgb.md) | Offline | M6, X1, R05–R06, R08, V01–V02, solid sRGB literals, expression gaps and byte-exact paint |
| [126 · Recovered issuer certificates](126-issuer-review.md) | Offline evidence | M4, F03, S04, eight exact DER matches and two Bayerische issuer paths |
| [127 · DHL issuer archive](127-issuer-seven.md) | Offline evidence | M4, F03, S04, ninth DER match, historical GlobalSign path and SHA-1 refusals |
| [128 · Bound Raster service](128-bound-raster.md) | Opt-in offline | M4, A03, B13, N01–N02, S01–S04, parent launch requirements, Foundation ownership and aggregate accounting limits |
| [129 · Composed access checks](129-composition-access.md) | Test only | M4, A03, S01–S02, external denials on five instrumented roles and two signed receiver checks |
| [130 · Preserve line breaks in collapsed text](130-text-breaks.md) | Offline | M6, X1, R05–R06, R08–R09, S03, V01–V04, pre-line, three shorthand aliases and inline boundaries |
| [131 · Bound broker study](131-bound-broker.md) | Isolated study | M4, A03, S01–S04, signed wire 3 controls, exclusive Foundation wait and ignored termination |
| [132 · Signed access and launch](132-signed-access.md) | Opt-in offline | M4, A03, S01–S03, five instrumented roles and a development-signed bound renderer |
| [133 · Suspended child study](133-owned-launch.md) | Isolated study | M4, A03, S01–S04, dynamic guest identity, sole wait owner and limits of suspension |
| [134 · Broker terminal usage](134-broker-reap.md) | Offline | M4, A03, N01–N02, S02–S03, exclusive wait4, per-child usage and forced Stop |
| [135 · Public certificate admission](135-status-veto.md) | Public use blocked | M4, F03, S04, per-hop TLS refusal without fresh authenticated revocation and CT evidence |
| [137 · Boxless normal flow](137-display-contents.md) | Offline | M6, X1, R04–R09, S03, V01–V02, contents, exceptional elements, descendant targets and guest discovery |
| [138 · Retained paint work](138-paint-work.md) | Offline | M6, R08–R09, S03, V01–V04, validated box exclusion and paired CPU replay |
| [139 · Apple compiler inputs](139-apple-inputs.md) | Offline evidence | M4, A03, F03, S04, release libraries, Wasmi IR, guest and arm64 ring objects |
| [140 · Signed executable evidence](140-signed-evidence.md) | Opt-in offline | M4, A03, S01–S04, arm64 files, module placement and direct dependencies |
| [141 · Bind one image and fork a fixed worker](141-atomic-owner.md) | Isolated study | M4, A03, S01–S04, constrained owner launch, forced worker termination and per-child usage |
| [142 · Cooperative release study](142-release-handshake.md) | Isolated study | M4, A03, S01–S04, one-use grants and page reads after dynamic validation |
| [143 · Revocation evidence for fixed paths](143-status-bundle.md) | Test only | M4, F03, S03–S04, historical issuer refusals and exact path binding for the synthetic review |
| [144 · Dependency self-audit](144-audit-review.md) | Partial offline evidence | M4, A03, F03, S04, downstream delta reviews and pinned source differences for ring, webpki and Wasmi |
| [145 · Block flow list items](145-list-flow.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, explicit list items, outside markers, inherited styles and numbering |
| [146 · Calculated RGB channels](146-rgb-calc.md) | Offline | M6, X1, R05–R06, R08, S03, V01–V02, typed color calculations and font-dependent signs |
| [147 · Wrap preserved spaces](147-preserve-wrap.md) | Offline | M6, X1, R05–R06, R08–R09, S03, V01–V04, pre-wrap, hanging advances and tab stops |
| [148 · Offline Apple trust study](148-offline-trust.md) | Test only | M4, F03, S04, sandboxed status and CT observations after webpki |
| [149 · Personal self-audit](149-personal-audit.md) | Accepted | M4, F02–F03, S01–S04, personal review scope and offline Apple trust permission |
| [150 · Offline Mac signature checks](150-mac-crypto.md) | Test only | M4, F03, S04, webpki path admission, pinned embedded SCT signatures and signed CRL times |
| [151 · Raster wait ownership](151-raster-owner.md) | Controlled M4 | A03, B13, N01–N02, S01–S04, exclusive nonblocking wait, terminal usage, resistant v4 paint and retirement |
| [153 · Document and response self-audit](153-audit-pipeline.md) | Partial offline evidence | M4, A03, B06–B09, F01–F04, N01–N02, P01, S02–S04, HTTP policy through discovery, receipt validation and copy lifetime |
| [154 · RGB custom properties](154-variable-color.md) | Offline fixtures | M6, X1, R05–R06, R08, S03, V01–V04, root selection, bounded substitution and invalid computed colors |
| [155 · Block flow roots](155-flow-root.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, independent block margins, empty siblings, list markers and linked boxes |
| [156 · Whitespace at box edges](156-space-trim.md) | Offline | M6, X1, R05–R06, R08–R09, S03, V01–V04, trim cascade, text ranges, wrapping and link hits |
| [157 · Frame viewport reuse](157-paint-index.md) | Offline | M6, R08–R09, S03, V01–V04, one physical clip per frame with ordered item validation |
| [158 · Verifier linkage audit](158-link-audit.md) | Local checks | M4, F03, S04, direct and static certificate API evidence for signed roles |
| [159 · Offline CRL staging](159-issuer-check.md) | Manual maintenance only | M4, F03, S04, pinned issuer signatures, full list scope, number and times |
| [160 · Manual trial maintenance](160-trial-maintenance.md) | Offline tests only | M4, F03, S04, fixed publishers, freshness and private rollback record |
| [161 · Service signing study](161-service-seal.md) | Opt-in only | M4, A03, S01–S04, responsible app and parent constraints alongside XPC requirements |
| [162 · CT publication bounds](162-ct-age.md) | Superseded in part by 238 | M4, F03, S03–S04, exact list and source identity, seven-day intervals and ordering, no authentication |
| [163 · Breaks in preserved whitespace](163-space-finish.md) | Offline | M6, X1, R05–R06, R08–R09, S03, V01–V04, break-spaces and preserve-breaks with nowrap |
| [164 · Inline flow list items](164-inline-list.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, measured inside markers, shared ordinals, wrapping and linked fragments |
| [165 · Joined text measurement](165-line-speed.md) | Offline | M6, R06–R09, S03, V01–V04, one exact prefix per layout, pair kerning and bounded fallback |
| [166 · Run-in flow](166-run-in.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, nested box fixup, anonymous groups and source-ordered markers |
| [167 · Signed CRL timing](167-crl-time.md) | Manual maintenance | M4, F03, S04, issuer dates, refusal categories and a final clock check |
| [168 · Development launch rules](168-team-seal.md) | Opt-in offline | M4, A03, S01–S04, team and role checks in a separate signed composition |
| [169 · Embedded XPC raster](169-xpc-raster.md) | Opt-in offline | M4, A03, R08–R09, S01–S04, paired XPC identities, static Wasmi guest and one operation per activation |
| [170 · CT snapshot intervals](170-ct-window.md) | Superseded in part by 238 | M4, F03, S03–S04, publication bounds, local review binding and issuer rechecks across restarts |
| [171 · Atomic flow roots](171-atomic-flow.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, intrinsic widths, independent lines, baseline alignment and run-in fixup |
| [172 · Block table flow](172-table-flow.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, structural repair, intrinsic column widths and row group painting |
| [173 · Positioned line prefixes](173-metrics-speed.md) | Offline | M6, R06–R09, S03, V01–V04, short joins, combining marks and fallback glyphs |
| [174 · Horizontal ruby](174-ruby-flow.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, paired text columns, line spacing and linked annotations |
| [175 · Development XPC renderer](175-signed-xpc.md) | Opt-in offline | M4, A03, R08–R09, S01–S04, responsible team, signed caller and exact service preflight |
| [176 · Single-line flex](176-flex-flow.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, blockified children, measured shrink, stretch and atomic flex containers |
| [177 · Implicit grid rows](177-grid-flow.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, blockified items, one auto column, intrinsic sizing and row stretch |
| [178 · Table wrappers and tracks](178-table-roles.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, columns, captions, anonymous repair and inline and run-in tables |
| [179 · Styled layout setup](179-flow-cost.md) | Offline | M6, R05–R09, S03, V01–V04, one computed style scan for trim, source order, table and atomic sizing |
| [180 · Computed normal line height](180-line-normal.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, typed inheritance, used pixels and pinned keyword controls |
| [181 · Nested scene placement](181-nested-cost.md) | Offline | M6, R06, R08–R09, S03, V01–V04, scene ownership, anchor precedence and single-item flex paint |
| [182 · Automatic positioned boxes](182-position-flow.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, absolute and fixed static points, sizing, scroll and hits |
| [183 · Horizontal floats](183-float-flow.md) | Offline fixtures | M6, X1, R04–R09, S03, V01–V04, physical sides, blockification, exclusions and line recovery |
| [184 · Managed service contracts](184-service-contract.md) | Review only | M4, A03, S01–S04, exact launch identity, reuse and terminal evidence |
| [185 · Scene storage](185-scene-storage.md) | Offline | M6, R06, R08–R09, S03, V01–V04, provisional origins and retained viewport ranges |
| [186 · Nested float replay](186-flow-replay.md) | Offline fixtures | M6, R04–R09, S03, V01–V02, shifted static points, image ownership and document windows |
| [187 · HTML attribute selectors](187-attributes.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V02, bounded matching, specificity and style masks |
| [188 · Box sizing](188-box-sizing.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, declared dimensions, edge floors and content queries |
| [189 · Horizontal text alignment](189-text-align.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, inherited LTR alignment, hanging whitespace, line geometry and hits |
| [190 · Short line measurement](190-short-layout.md) | Offline | M6, R06–R09, S03, V01–V04, standalone advances, lazy key admission and paired callback replay |
| [191 · Reader chrome](191-reader-chrome.md) | Design study only | M7, D01, B01–B05, B08–B10, sidebar and ribbon comparison in offline fixtures |
| [192 · Structural selectors](192-structural.md) | Offline fixtures | M6, X1, R03, R05–R06, R08–R09, S03, V01–V04, bounded An+B, element order and restyle |
| [193 · HSL theme colors](193-hsl.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, angle normalization, literal conversion, variables and exact masked frames |
| [194 · Emergency text wrapping](194-overflow-wrap.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, inherited overflow-wrap, bounded cluster fitting and intrinsic minima |
| [195 · Block edge costs](195-row-cost.md) | Offline | M6, R05–R06, R08–R09, S03, V01–V04, automatic dimensions, pixel edges and bottom margins |
| [196 · Field Notes start screen](196-field-notes.md) | Design study only | M7, D01, B01–B05, three offline chapter actions in a separate AppKit study |
| [197 · Functional selector lists](197-selector-lists.md) | Offline fixtures | M6, X1, R03, R05–R06, R08–R09, S03, V01–V04, bounded compounds, specificity, recovery and restyle |
| [198 · Font shorthand](198-font-shorthand.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, five typography choices, element defaults and exact masked frames |
| [199 · Logical margins and padding](199-logical-edges.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, horizontal LTR side mapping, cascade and resize |
| [200 · Independent study tabs](200-study-tabs.md) | Design study only | M7, D01, B01–B05, selection and close with separate local readers |
| [201 · Screen width queries](201-media-width.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, F04, S03, V01–V04, bounded sheet selection and resize invalidation |
| [202 · Reader media widths](202-reader-width.md) | Offline fixtures | M6, X1, B04–B05, N01–N02, R05–R09, S03, logical width during preparation and reflow, image reuse and focus |
| [203 · Width-aware packets](203-width-packets.md) | Offline fixtures | M6, X1, R05–R09, S03, discovery and raster width agreement |
| [204 · Offline DOM actions](204-dom-actions.md) | Compiled fixtures only | M5, J01–J02, R03, R05, R08, S03, listener removal, nested dispatch and live class edits |
| [205 · Virtual timer turns](205-timer-turns.md) | Compiled fixtures | M5, J01–J02, S03, callback arguments, interval cancellation, tie order and shared budgets |
| [206 · Cascade matching storage](206-cascade.md) | Offline | M6, X1, R05–R06, R08–R09, S03, V01–V04, pass-local vectors and paired style costs |
| [207 · Variable box values](207-variable-edges.md) | Offline fixtures | M6, X1, R05–R09, S03, computed spacing, sizing and borders |
| [208 · Scoped DOM lists](208-dom-lists.md) | Compiled fixtures only | M5, J01–J02, R03, R05, R08, S03, static queries, live dataset and element moves |
| [209 · Synthetic keyboard and input events](209-key-events.md) | Compiled fixtures only | M5, J01–J03, S03, checked edits, event prevention and job order across nested timeouts |
| [210 · Static form controls](210-form-paint.md) | Offline fixtures | M6, X1, R04–R09, S03, intrinsic dimensions, state marks, password masking and clipped text |
| [211 · Directional gradients](211-gradients.md) | Offline fixtures | M6, R05–R09, S03, X1, bounded two-stop background images |
| [212 · Block overflow](212-overflow.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, padding clips, bounded element offsets and nested hits |
| [213 · Basic block transforms](213-basic-transforms.md) | Offline fixtures | M6, X1, R04–R09, S03, center scaling, ordered translation, clips, hits and text replay |
| [214 · Sticky block flow](214-sticky-flow.md) | Offline fixtures | M6, R05–R06, R08–R09, S03, X1, page scroll, containing bounds and stacking order |
| [215 · Rounded borders](215-rounded-borders.md) | Offline fixtures | M6, R05–R09, X1, S03, per-side border colors and rounded paint and hits |
| [216 · Packed PNG](216-packed-png.md) | Offline fixtures | M6, X1, R07–R08, S03, V01–V02, grayscale and palette expansion after byte filtering |
| [217 · Reader traversal](217-reader-restore.md) | Offline fixtures | M2, M6, B06–B10, N01–N02, P01–P04, R05–R09, V01–V04, one previous layout with fresh input identities |
| [218 · Bookmarked reading catalog](218-script-catalog.md) | Compiled fixtures only | M5, J01–J03, R03, R05, R08, S02–S03, fixed clicks, virtual previews and stale delivery |
| [219 · Reader text projection](219-reader-projection.md) | Bundled reader | B04–B05, R08–R09, V04, selection, search and accessible link geometry |
| [220 · Progressive JPEG](220-progressive-jpeg.md) | Offline fixtures | M6, X1, R07–R08, S03, V01–V02, scan validation, bounded coefficient storage and image admission |
| [221 · Bundled font faces](221-bundled-faces.md) | Offline fixtures | M6, X1, R05–R09, F04, S03, V01–V02, document aliases for eight pinned TrueType files |
| [222 · GIF frame selection](222-gif-frames.md) | Offline fixtures | M6, X1, R07, S03, V01–V02, one composited screen by frame or elapsed centiseconds |
| [223 · Bookmark actions](223-bookmark-actions.md) | Bundled reader | B10, P01–P04, keyboard opening and stale action rejection |
| [224 · Native job reservation](224-vm-queue.md) | Offline study | M5, J02, S03, atomic insertion budget and terminal refusal |
| [225 · Local image codecs](225-local-codecs.md) | Offline Mac study | M6, R07–R09, S03, signed WebP and AVIF fixture decoder |
| [226 · Font cascade storage](226-font-cascade-cost.md) | Offline | M6, X1, R05–R09, F04, S03, V01–V04, inheritance widths, single rule buffer and borrowed family keys |
| [227 · Positioned RTL glyphs](227-positioned-glyphs.md) | Offline | M6, R07, S03, V01–V02, validated design-unit positions and in-house mask coverage |
| [228 · Offline document study](228-offline-document.md) | Offline study | M5, A03, J01–J03, S01–S03, R08, V01, one supplied synthetic page and one exact frame |
| [229 · Pinned complex shaping](229-pinned-shaper.md) | Offline comparison | M6, R05–R09, S03, local HarfBuzz positions replayed through Rust masks |
| [230 · Box limits](230-box-limits.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, minimum and maximum sizes across existing layout modes |
| [231 · Text spacing and case](231-text-spacing.md) | Offline fixtures | M6, X1, R05–R09, B04–B05, S03, V01–V04, source-preserving runs, tracking after kerning and first-line indentation |
| [232 · Flexible box layout](232-flex-layout.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, gaps, alignment and source-ordered placement |
| [233 · Table spans](233-table-spans.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V02, bounded cell spans and shared track growth |
| [233 · Table spans](233-table-spans.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V02, bounded cell spans, shared track growth and cell alignment |
| [233 · Table spans](233-table-spans.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V02, bounded cell spans, shared track growth, cell alignment and spacing |
| [233 · Table spans](233-table-spans.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V02, bounded cell spans, shared track growth, cell alignment, spacing and collapsed borders |
| [234 · Field Notes in the app](234-field-notes-app.md) | Replaced by 246 | M7, D01, B01–B05, B08–B10, P01–P02, tab rail, address row, start page and Library in one native window |
| [235 · Picked local file](235-local-file.md) | Owner approved, separate package | M5, A03, B12, J01–J03, S01–S04, one read-only HTML file and a disposable script worker |
| [236 · Worker launch contract](236-worker-contract.md) | **Proposed** | M4, M5, A03, S01–S04, parent confirmation of a held worker, forced stop and per-worker accounting |
| [236 · Worker launch contract](236-worker-contract.md) | Accepted, offline | M4, M5, A03, S01–S04, parent confirmation of a held worker, forced stop and per-worker accounting for the renderer and broker |
| [237 · CT publication statement search](237-ct-statement.md) | No qualifying source | M4, F03, S03–S04, candidate Apple statements, what each binds and the closest alternative |
| [238 · CT list freshness](238-ct-freshness.md) | Owner decision, offline code | M4, F03, S03–S04, seven days from our own verified fetch, version rollback refusal and the reviewer record |
| [239 · Embedded timestamp verifier](239-sct-verifier.md) | Offline component | M4, F03, S03–S04, precertificate rebuild, ring signature checks and a log set no ordinary build can construct |
| [240 · Trial evidence bundle](240-trial-evidence.md) | Offline component, empty | M4, F03, S03–S04, strict CT list reader, two CRLs rechecked at use and one compiled page |
| [241 · M04 as the leaf issuer](241-issuer-m04.md) | Owner decision, offline code | M4, F03, S03–S04, M04 pin replacing M03, leaf rules, allowed page types and open trial problems |
| [242 · Generated content and box effects](242-generated-content.md) | Offline fixtures | M6, X1, R05–R09, B04–B05, B10, S03, V01–V04, pseudo-element boxes in a layout overlay, scoped counters, marked generated text, hidden boxes, opacity groups and outer shadows |
| [243 · Explicit grid tracks](243-grid-tracks.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, bounded track lists, sparse placement, track sizing and alignment on both axes |
| [244 · Trial app for the page session](244-live-path-app.md) | Offline, network recipe locked | M4, A03, B06–B09, F02–F03, N01–N05, S01–S04, address bar and tabs, three broker children, exact request ledger and the lock before any network grant |
| [247 · HTML defaults](247-html-defaults.md) | Offline fixtures | M6, X1, R05–R09, S03, V01–V04, UA styles for tables and common elements, legacy table attributes as hints and the default cell alignment |
| [245 · Replacing the Field Notes look](245-design-directions.md) | Accepted, option B | M7, D01, B01–B05, P01–P02, audit of the shipped window and three static directions |
| [246 · Galley](246-galley.md) | Owner decision | M7, D01, B01–B05, B10, P01–P04, tabs as page miniatures, hidden rulers, full-length start page and one reading position |
| [248 · HTML tree construction](248-html-tree.md) | Offline fixtures | M6, R01–R05, R08–R09, X1, S03, V01–V04, insertion modes, implied tags, scopes, active formatting, foster parenting and bounded work |
| [249 · Sharp web pages](249-crisp-pages.md) | Offline | M4, M5, M7, D01, B01–B05, R03–R05, S02–S03, V01, frames at display density, stated fallback, background over the whole canvas and what page text would need |
| [250 · Foreign content and quirks](250-foreign-content.md) | Offline fixtures | M6, R01–R05, R07–R09, X1, S01, S03, V01–V04, SVG and MathML parsing, one empty box per drawing, text-only elements, frames that never load and named quirks |
| [251 · Stay on Rust 1.88.0](251-rust.md) | Lead decision | M4, S01–S04, V01–V04, advisories since 1.88, open compiler errors in newer releases and when to look again |
| [252 · Lists and inline text](252-list-inline.md) | Offline fixtures | M6, R05–R09, X1, S03, V01–V04, default markers, lines along text, moved inline boxes, legacy box alignment and case in quirks selectors |
| [253 · Script engine memory safety](253-script-engine.md) | Adopted | M5, J01–J03, S01–S04, RUSTSEC-2026-0709, four later fixes, fewer globals and a version floor |
| [254 · Joined margins](254-joined-margins.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, margins shared by parents and children, clearing and reading ahead once |
| [255 · Boxes beside floats](255-beside-floats.md) | Offline fixtures | M4, M6, R05–R06, R08–R09, X1, N03, S03, V01–V04, room next to floats, clearing one side and pages with more than 64 pictures |
| [256 · Table widths](256-table-widths.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, percentage, declared and flexible columns, surplus, column groups and wide cells |
| [257 · Page details](257-page-details.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, baselines, breaks inside words, stretched contents, form groups and character references |
| [258 · First-load answers](258-first-load-answers.md) | Owner decision | M4, F03, S03–S04, revocation lists until their own expiry, one policy source fewer and a kept policy copy |
| [259 · Static form boxes](259-form-boxes.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, closed choices, lists, hints and clipped multiline text |
| [260 · Fixed tables](260-fixed-tables.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, first-row widths, column priority, spans and percentages |
| [261 · Automatic spanning cells](261-automatic-spans.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, empty columns, overlapping percentage spans and flexible heading widths |
| [262 · Image fitting](262-image-fitting.md) | Offline fixtures | M6, R05–R09, X1, S03, V01–V04, fit modes, source positioning, crop clips, focus and link geometry |
| [263 · Preferred aspect ratios](263-aspect-ratio.md) | Offline fixtures | M6, R05–R09, X1, S03, V01–V04, card sizing, automatic sides and reserved image shapes |
| [264 · Item order](264-item-order.md) | Offline fixtures | M6, R05–R06, R08–R09, B04–B05, X1, S03, V01–V04, stable visual placement with source-order text and links |
| [265 · Relative blocks](265-relative-blocks.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, physical insets, retained flow slots and stack order |
| [266 · Absolute insets](266-absolute-insets.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, padding boxes, paired insets, automatic margins and clipped overlays |
| [267 · Relative flex and grid items](267-relative-items.md) | Offline fixtures | M6, R05–R06, R08–R09, X1, S03, V01–V04, final areas and badge placement after alignment |
| [268 · Logical sizes and insets](268-logical-sizing.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, shared physical size limits and side priorities in horizontal LTR |
| [269 · Calculated dimensions](269-calculated-dimensions.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, additive width and height rules and percentage dependence across reflow |
| [270 · Responsive size comparisons](270-size-comparisons.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, min, max and clamp on physical and logical axes |
| [271 · Responsive box limits](271-responsive-limits.md) | Offline fixtures | M6, X1, R05–R06, R08–R09, S03, V01–V04, comparisons in minimum and maximum dimensions |
| [272 · Public script approval and inline response policy](272-inline-script-policy.md) | Owner approved, activation blocked | M4, M5, F01–F04, J01–J03, S01–S04, V01–V04, current HTML response restrictions and isolation gates |
| [273 · Inline script document checks](273-script-document.md) | Offline checks | M5, J01–J03, R01–R03, S01–S04, V01–V04, bounded source snapshot and tree agreement before execution |
| [274 · Inline script handoff](274-script-handoff.md) | Offline exchange | M5, J01–J03, F02, S01–S04, V01–V04, one final response, readiness and exact opening |
| [275 · One-shot script worker](275-inline-worker.md) | Offline study | M5, J01–J03, R03, R08–R09, S01–S04, V01–V04, reserved VM and one bounded frame after all inline tasks |
| [276 · Signed inline worker study](276-signed-inline-study.md) | Offline Mac study | M5, J01–J03, S01–S04, R08–R09, V01–V04, synthetic pipes, readiness, termination and fresh frames |
| [277 · Inline script pipeline](277-inline-pipeline.md) | Offline synthetic responses | M5, F02, J01–J03, S01–S04, R08–R09, V01–V04, complete response-to-frame checks and stale delivery refusal |
| [278 · Full trial signing identity](278-trial-identity.md) | Offline verification | M4, A03, S01–S04, V01–V04, full CodeDirectory SHA-256, active CDHash agreement and post-confirmation inspection |
| [279 · Signed network build inventory](279-trial-inventory.md) | Offline tool | M4, A03, S01–S04, V01–V04, five signed files, exact guest and signing digest |
| [280 · Trial evidence lifetime](280-trial-lifetime.md) | Offline verification | M4, F03, S03–S04, V01–V04, checked CRL and CT lifetime at the build lock and manual confirmation |
| [281 · Inline startup timers](281-inline-startup-timers.md) | Offline study | M5, J01–J03, R03, R08–R09, S01–S04, V01–V04, first-frame timer order and bounded firing |
| [282 · Inline document readiness](282-document-ready.md) | Offline study | M5, J01–J03, R03, R08–R09, S01–S04, V01–V04, DOMContentLoaded and document state before timer dispatch |
| [283 · Live document roots](283-document-roots.md) | Offline study | M5, J01–J03, R03, R05, S03, V01–V04, current HTML, head and body wrappers |
| [284 · Element matching and closest](284-element-ancestors.md) | Offline workers | M5, J01–J03, R03, R05, S03, V01–V04, inclusive matching and live ancestor lookup |
| [285 · Document event delegation](285-document-delegation.md) | Offline study | M5, J01–J03, R03, R05, S03, V01–V04, document capture, bubbling, cancellation and detached roots |
| [286 · Live identity before inline delivery](286-inline-identity.md) | Offline study | M5, J01–J03, S01–S04, V01–V04, live role and code hash before synthetic delivery |
| [287 · Account for the inline worker at exit](287-inline-usage.md) | Offline study | M5, J01–J03, S02–S03, V01–V04, per-child CPU and peak resident bytes before release |
| [288 · Stop during an inline opening](288-inline-stop.md) | Offline study | M5, J01–J03, S02–S03, V01–V04, bounded writes and forced stop before request EOF |
| [289 · Stop during an inline reply](289-frame-stop.md) | Offline study | M5, J01–J03, S02–S03, V01–V04, bounded reads, partial frame discard and forced stop before reply EOF |
| [290 · A destination for each inline frame](290-inline-destination.md) | Offline study | M5, J01–J03, S02–S03, V01–V04, retire transfers and reject stale pixels across view replacement |
| [291 · Three dedicated pipes per script study child](291-inline-pipes.md) | Offline study | M5, J01–J03, S01–S03, V01–V04, explicit stream inheritance and exclusive wait ownership |
| [292 · Inspect standard streams before inline readiness](292-inline-streams.md) | Offline study | M5, J01–J03, S01–S03, V01–V04, check FIFO type, blocking mode and direction before readiness |
| [293 · Keep inline script code out of the static trial](293-static-script-guard.md) | Offline checks | M4, M5, J01–J03, S01–S04, V01–V04, reserved target and five-role exclusion checks |
| [294 · Stop the inline worker on owner loss](294-inline-owner.md) | Offline study | M5, J01–J03, S01–S03, V01–V04, original parent and reply pipe continuity under the existing watchdog |
| [295 · Constrain a script worker copy to the test owner](295-inline-parent.md) | Proposed offline study | M5, J01–J03, S01–S04, V01–V04, direct parent identifier and code hash on a separate worker copy |
| [296 · Remove and toggle HTML attributes](296-attribute-presence.md) | Offline workers | M5, J01–J03, R03, R05, S03, V01–V04, attribute presence, edit budgets and restyling |
| [297 · Settle the selected tab's notice](297-selection-notice.md) | M2 recovery | D01, B5, B13, N01–N02, S02, V01, resolve the trusted row and viewport together after selection |
| [298 · Reflected ID and hidden state](298-reflected-attributes.md) | Offline workers | M5, J01–J03, R03, R05, S03, V01–V04, live element identity, visibility and checked property writes |
| [299 · Live tree membership during dispatch](299-tree-membership.md) | Offline workers | M5, J01–J03, R03, S03, V01–V04, current containment, document ownership and attachment |
| [300 · Ordered replacement in the live class list](300-class-replacement.md) | Offline workers | M5, J01–J03, R03, R05, S03, V01–V04, live items, raw class value and atomic replacement |
| [301 · Trial signing consent](301-trial-signing-consent.md) | Owner approved conditionally | M4, A03, F03, S01–S04, V01–V04, prepare after checks and obtain separate approval before opening |
| [302 · M01 list scope and one retry](302-m01-scope.md) | Owner approved one conditional retry | M4, F03, S01–S04, V01–V04, direct URI and end-entity status, exact failed reservation |
| [303 · Add three revoked intermediates](303-ccadb-december.md) | Offline review | M4, F03, S04, V01–V04, exact V5 comparison and preservation of all prior denials |
| [304 · CT schema identity and state revisions](304-ct-state-revisions.md) | Offline review | M4, F03, S04, V01–V04, exact v5 identifier and bounded per-state revisions |
| [305 · Require confirmed broker release](305-confirmed-release.md) | Offline correction | M4, A03, S02–S03, N01–N02, V01, refuse drawing until this document's broker exit is confirmed |
| [306 · Restart the same signed app](306-signed-restart.md) | Offline checks | M2, M4, B5, B13, A01–A03, S02–S03, V01, worker loss and unclean exits with the same app and service pins |
| [307 · Private preparation review](307-preparation-review.md) | Conditional, one snapshot | M4, A03, F03, S01–S04, V01–V04, distinguish offline readiness from the signed artifact and permission to open |
| [308 · Require DNS completion](308-dns-completion.md) | M4 correction | F02–F03, A03, S02, V01–V04, explicit negative callbacks and refusal on silence |
| [309 · One document per reviewed attempt](309-trial-operator.md) | Owner decision | M4, A03, F02–F03, S01–S04, V01–V04, operator confirmation and single-use admission |
| [310 · Finish outgoing layout before attaching a retained tab](310-tab-resize-order.md) | M2 recovery | B01–B03, B5, B13, D01, V01, preserve exact scroll on a foreground tab's close |
| [311 · Reusable HTTPS](311-reusable-https.md) | Product direction | M4, A03, F03, S01–S04, shared issuer data and independent site verification |
| [312 · Wide pages](312-wide-pages.md) | M4 | R03–R05, B01, S02–S03, horizontal movement with unchanged zoom and frame limits |
| [313 · Compact revocation data](313-compact-revocations.md) | Offline evaluation | M4, F03, S03–S04, Mozilla content signatures and complete filter sets |
| [314 · Early Hints](314-early-hints.md) | Public pages | M4, F02–F04, inert HTTP 103 blocks before final headers |
| [315 · macOS trust](315-macos-trust.md) | Private HTTPS app | M4, F03, S01–S04, same-path validation in the network worker |
| [316 · Public page typography](316-public-type.md) | Implemented | R05, R07–R09, P03, pinned sans-serif type and private link styling |
| [317 · Deliberate site search](317-site-search.md) | Site search sheet | M4, B06–B09, F01–F02, P01, single-field GET |
| [318 · Load ordinary sites](318-ordinary-sites.md) | Ordinary sites | M4, F01–F04, R01, S03, cross-host moves and parts, larger pages |
| [319 · Page appearance](319-page-appearance.md) | Ordinary sites | M4, B06–B09, R02–R09, S03, modern CSS, vector drawings, WebP |
| [320 · Recent pages in memory](320-recent-pages.md) | Ordinary sites | M4, B06–B09, F02, Back and Forward without a request |
| [321 · Back and search](321-back-and-search.md) | Ordinary sites | M4, D01, B06–B09, F01–F02, P01, queries in history, words in the address field |
| [322 · Page sections](322-sections.md) | Ordinary sites | M4, R02, B06–B09, S03, closed sections open on a press |
| [323 · Kept connections](323-kept-connections.md) | Ordinary sites | M4, N01–N05, F01, S01–S04, one verified connection serves the parts of a page |
| [324 · Renderer cost](324-renderer-cost.md) | Ordinary sites | M4, R02–R09, F03, S03, cheaper decoding and styles, pictures within a budget |
| [325 · Whole sheets and floats](325-whole-sheets.md) | Ordinary sites | M4, R02, R05–R06, S03, sheet allowance, intrinsic float widths, negative layers, inset paths |
| [326 · Imported sheets](326-imported-sheets.md) | Ordinary sites | M4, R02, R05, B06, S03, `@import` in bounded rounds, large pictures dropped first |
| [331 · Described files](331-described-files.md) | Ordinary sites | M4, R02, R05, F03, J01, S01–S02, `integrity` digests for sheets and scripts |
| [330 · Presses](330-presses.md) | Ordinary sites | M4, M5, B06–B09, J01–J03, S01–S04, numbered elements, repeated runs, no requests |
| [329 · Side by side](329-side-by-side.md) | Ordinary sites | M4, N01–N05, F01–F03, S01–S04, announced parts, six transfers, one scheduler |
| [328 · Page scripts](328-page-scripts.md) | Ordinary sites | M4, M5, F01–F04, J01–J03, S01–S04, V01–V04, script worker, same-site data, whole-run tasks |
| [327 · News fronts](327-news-fronts.md) | Ordinary sites | M4, R02–R09, F03, S03, layer conflicts, page weight, `picture` sources |

[Superseded records](https://github.com/ayan-goel/browser-engine/tree/ff739d5/docs/decisions)
remain available at the original revision. Numbers 009–012 were reserved for
parallel work. Preserve IDs, state, rationale, alternatives and costs. Update
the [spec](../../SPEC.md) and [log](../progress.md) with each change.

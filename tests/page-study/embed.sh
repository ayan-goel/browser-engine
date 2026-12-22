# Sourced only from the signed launcher build. Install the broker before
# sealing the outer client, with its own service and executable pins.
embed_broker() (
    set -eu
    source_dir=tests/broker-study
    broker="$app/Contents/XPCServices/Broker.xpc"
    controlled="$broker/Contents/MacOS/Controlled"
    broker_id=local.browser-engine.broker-study.service
    mkdir -p "$broker/Contents/MacOS"
    cargo build --locked --offline --release -p broker -p resources --lib
    cp target/release/examples/checked-broker "$controlled"
    sh tests/network-child.sh target/release/libbroker.rlib "$controlled"
    rustc --edition 2024 -O -Dwarnings --cfg page_study --crate-type staticlib \
        "$source_dir/service/bridge.rs" -L dependency=target/release/deps \
        --extern broker=target/release/libbroker.rlib --extern resources=target/release/libresources.rlib \
        -o "$work/libservice.a"
    swiftc -swift-version 5 -warnings-as-errors -O -D PAGE_STUDY \
        -import-objc-header "$source_dir/service/Study.h" "$source_dir/BrokerStudy.swift" \
        tests/page-study/PageMeter.swift crates/platform-macos/Renderer/Identity.swift crates/platform-macos/Renderer/MessagePipe.swift \
        tests/macos/AccessChecks.swift "$source_dir/service/main.swift" "$source_dir/service/Lease.swift" \
        "$work/libservice.a" -o "$broker/Contents/MacOS/Broker"
    info="$broker/Contents/Info.plist"
    cp tests/macos/xpc/Info.plist "$info"
    plutil -replace CFBundleIdentifier -string "$broker_id" "$info"
    plutil -replace CFBundleExecutable -string Broker "$info"
    plutil -replace ClientBuild -string "$build" "$info"
    plutil -replace AccessRoot -string "$STUDY_ROOT" "$info"
    plutil -replace AccessPort -string "$STUDY_PORT" "$info"
    # Only the nested tool inherits. The parent service owns a distinct
    # App Sandbox identity with no outbound entitlement.
    sign_study "$controlled" "$broker_id.controlled" "$work/tool.plist"
    plutil -replace NestedCDHash -string "$(code_hash "$controlled")" "$info"
    sign_study "$broker" "$broker_id" "$sandbox"
    plutil -replace BrokerCDHash -string "$(code_hash "$broker")" "$app/Contents/Info.plist"
)

# Sourced by the two-service build, the nested broker build and the trial app.
# Ad hoc tests and locally developer-signed tests never share containers.
select_signer() {
    identity=-
    identifier=local.browser-engine.rust
    case "$1" in
        --composition) ;;
        --live-path) identifier=local.browser-engine.livepath ;;
        --signed-composition|--signed-live-path|--live-trial|--https-browser)
            case "$1" in
                --signed-composition) identifier=local.browser-engine.rust.signedpages ;;
                --signed-live-path) identifier=local.browser-engine.livepath.signed ;;
                --https-browser) identifier=local.browser-engine.https ;;
                --live-trial) identifier=local.browser-engine.livepath.trial ;;
            esac
            identity=$(security find-identity -v -p codesigning |
                awk '/"Apple Development:/ {print toupper($2)}')
            test "${#identity}" = 40 && printf '%s' "$identity" | grep -Eq '^[0-9A-F]{40}$' || exit 1
            ;;
        *) exit 2 ;;
    esac
}

# Keep pins inside signed bundles only. A development build must refuse
# a missing team, an unexpected certificate type or a mixed signing chain.
seal() {
    codesign --force --sign "$identity" --options runtime --timestamp=none \
        -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
    codesign -dvvv "$1" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
    if test "$identity" != -; then
        team=$(sed -n 's/^TeamIdentifier=//p' "$work/signature")
        test "${#team}" = 10 && printf '%s' "$team" | grep -Eq '^[A-Z0-9]{10}$' || exit 1
        grep -q '^Authority=Apple Development:' "$work/signature"
        rule="anchor apple generic and certificate leaf = H\"$identity\" and certificate leaf[subject.OU] = \"$team\" and certificate 1[field.1.2.840.113635.100.6.2.1] exists"
        codesign --verify --strict -R="$rule" "$1"
    fi
}

pin_child() {
    info="$1/Contents/Info.plist"
    plutil -replace NestedCDHash -string "$hash" "$info"
    if test "$identity" != -; then
        plutil -replace DevelopmentLeaf -string "$identity" "$info"
        plutil -replace DevelopmentTeam -string "$team" "$info"
    fi
}

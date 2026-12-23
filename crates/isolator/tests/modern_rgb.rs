//! Modern color syntax must respect the existing inline style restrictions.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window};

#[test]
fn modern_rgb_reaches_the_guest_frame_only_from_permitted_styles() {
    let html = b"<style>body{background:rgb(100% 0 0 / 50%)}</style>\
        <body style='background:rgba(0 0% 255 / .5);background:rgb(0,0,0/.5)'><br>";
    check_masks(html);
}

#[test]
fn calculated_channels_obey_policy_and_the_winning_font_in_wasm() {
    let html = b"<style>body{background:rgb(calc(infinity),0,calc(NaN),calc(50%))}</style>\
        <body style='background:rgba(0 calc(0/0) calc(255*sign(15px - 1em))/calc(1/2));\
        font-size:14px;background:rgb(0,calc(2%),0)'><br>";
    check_masks(html);
}

#[test]
fn the_guest_accepts_the_depth_limit_and_rejects_one_more_level() {
    // Keep the same expected pixels at the limit. A dropped blue or an
    // accepted green would expose an incorrect depth check in the guest.
    let nested = format!("{}1em{}", "sign(".repeat(32), ")".repeat(32));
    let html = format!(
        "<style>body{{background:rgb(255 0 0 / .5)}}</style>\
        <body style='background:rgb(0 0 calc(255*{nested}) / .5);\
        background:rgb(0 calc(255*sign({nested})) 0)'><br>"
    );
    check_masks(html.as_bytes());
}

#[test]
fn custom_channels_obey_each_source_mask_in_native_and_guest_frames() {
    // Both style sources set a variable. The attribute can survive without
    // the root number, and the sheet can survive without the attribute.
    let html = b"<style>:root{--r:500}body{margin:0;height:32px;\
        background:rgb(var(--r) 0 0)}</style>\
        <body style='margin:0;height:32px;--b:var(--cycle,255);--cycle:var(--cycle);\
        background:rgb(var(--r,0) 0 var(--b))'>";
    for (bits, expected) in [
        (0, [255, 0, 255, 255]),
        (1, [0, 0, 255, 255]),
        (2, [255, 0, 0, 255]),
        (3, [255, 255, 255, 255]),
    ] {
        let pixels = render(html, bits);
        assert_eq!(pixels, expected.repeat(32 * 32), "mask {bits}");
    }
}

#[test]
fn expanded_math_and_a_doubling_chain_stay_bounded_in_the_guest() {
    let mut chain = String::from("--v0:1;");
    for i in 1..31 {
        chain.push_str(&format!("--v{i}:var(--v{0})var(--v{0});", i - 1));
    }
    // The nested value takes the final slot. An over-budget expansion
    // must use the blue fallback before executing the 32 nested signs.
    let nested = format!("{}1em{}", "sign(".repeat(32), ")".repeat(32));
    let html = format!(
        "<style>body{{background:rgb(255 0 0 / .5)}}</style>\
        <body style='{chain}--sign:{nested};background:blue;\
        background:rgb(0 0 calc(var(--v30,255)*var(--sign)) / .5)'><br>"
    );
    check_masks(html.as_bytes());
}

fn render(html: &[u8], bits: u8) -> Vec<u8> {
    let window = Window {
        width: 32,
        height: 32,
        offset: 0,
    };
    let request = PageRequest {
        window,
        style_blocks: bits,
        html: html.to_vec(),
        resources: Default::default(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let result = isolator::serve(8, id.ids(), &bytes).unwrap();
    let frame = PageFrame::read(&result[..], id, window).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(protocol::render::Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(result == native, "native mismatch for mask {bits}");
    frame.rgba
}

fn check_masks(html: &[u8]) {
    // Blocking the attribute exposes the element rule. Blocking both leaves white.
    for (bits, expected) in [
        (0, [127, 127, 255, 255]),
        (1, [127, 127, 255, 255]),
        (2, [255, 127, 127, 255]),
        (3, [255, 255, 255, 255]),
    ] {
        let frame = render(html, bits);
        let offset = (10 * 32 + 10) * 4;
        assert_eq!(&frame[offset..offset + 4], expected, "mask {bits}");
    }
}

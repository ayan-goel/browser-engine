use super::*;

#[test]
fn shifted_image_and_transparent_parent_keep_each_document_row_under_style_masks() {
    let html = "<link rel=stylesheet href=base><style>#layer{position:fixed}</style>\
        <i></i><main style='float:left'><div id=layer>\
        <a href=pic><img src=icon></a></div></main><a href=back id=back></a>";
    let css = "body{margin:0}i{float:left;width:52px;height:12px}\
        main{float:right;width:42px;padding:3px;margin:2px}\
        #layer{position:absolute;width:32px}img{float:right;width:24px}\
        #back{display:block;height:26px;background:blue}";
    for mask in 0..4 {
        let mut req = request(html, mask);
        req.resources
            .insert("base".into(), Resource::Sheet(css.into()));
        req.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../../tests/fixtures/pattern.png").to_vec()),
        );
        // Neither 52 px margin box fits beside the other in 96 px. After
        // dropping 12 px the content starts another 5 px inside the float.
        let left = if mask & 2 == 0 { 5 } else { 49 };
        let height = if mask & 1 == 0 { 26 } else { 29 };
        let full = page(&req).unwrap();
        assert_eq!(full.content_height, height);
        req.window.offset = 20;
        req.window.height = 32;
        let band = page(&req).unwrap();
        assert_eq!(band.content_height, height);
        assert!(band.rgba == full.rgba[20 * 96 * 4..52 * 96 * 4]);
        for y in 0..52 {
            for x in 0..96 {
                let expected = if (17..29).contains(&y) && (left..left + 32).contains(&x) {
                    // The gap beside the image is inert even above the blue link.
                    (x >= left + 8).then_some("pic")
                } else {
                    (y < 26).then_some("back")
                };
                // The 120 × 60 fixture has three equal horizontal stripes.
                let color = match (expected, y) {
                    (Some("pic"), 17..=20) => [239, 106, 68, 255],
                    (Some("pic"), 21..=24) => [249, 200, 78, 255],
                    (Some("pic"), _) => [30, 118, 138, 255],
                    (_, 0..=25) => [0, 0, 255, 255],
                    _ => [255; 4],
                };
                let start = usize::from(y * 96 + x) * 4;
                assert_eq!(
                    &full.rgba[start..start + 4],
                    &color,
                    "mask {mask} at {x},{y}"
                );
                assert_eq!(full.hit_test(x, y), expected, "mask {mask} at {x},{y}");
                if y >= 20 {
                    assert_eq!(band.hit_test(x, y - 20), expected);
                }
            }
        }
    }
}

#[test]
fn shifted_absolute_float_overflow_reaches_the_last_permitted_row() {
    // The first float sets the origin of the second. Only the latter's
    // positioned child can extend document height beyond row 12.
    let limit = 1 << 20;
    let draw = |height| {
        let html = format!(
            "<body style='margin:0'><i style='float:left;width:60px;height:12px'></i>\
             <div style='float:right;width:50px'><div style='position:absolute;width:20px'>\
             <a href=last style='float:right;width:10px;height:{height}px;background:red'></a>\
             </div></div>"
        );
        let mut req = request(&html, 0);
        req.window.offset = limit - 2;
        page(&req)
    };
    for bottom in [limit - 1, limit] {
        let frame = draw(bottom - 12).unwrap();
        assert_eq!(frame.content_height, bottom);
        assert_eq!(frame.hit_test(56, 0), Some("last"));
        assert_eq!(frame.hit_test(56, 1), (bottom == limit).then_some("last"));
        assert_eq!(frame.hit_test(56, 2), None);
    }
    assert!(matches!(
        draw(limit - 11),
        Err(Error::Rejected(Failure::Layout))
    ));
    assert_eq!(draw(limit - 12).unwrap().content_height, limit);
}

//! A wide desktop layout observed one viewport at a time.
use protocol::render::{self, Mode};
use protocol::{Error, Operation, PageFrame, PageRequest, Scale, Window};

fn id() -> Operation {
    Operation::new(3, 9, 11).unwrap()
}

const WIDE: &[u8] = br#"<style>
body{margin:0}
div{width:300px;height:40px;background:#ffeedd}
a{display:block;margin-left:260px;width:40px;height:20px;background:#00ff00}
@media(min-width:201px){a{background:#ff0000}}
</style><div><a href="next"></a></div>"#;

fn request(html: &[u8], width: u16, offset: u32) -> PageRequest {
    PageRequest {
        window: Window {
            width,
            height: 80,
            offset,
        },
        style_blocks: 0,
        html: html.to_vec(),
        resources: Default::default(),
    }
}

fn packet(page: &PageRequest, density: u8, left: u32) -> Vec<u8> {
    let mut input = vec![];
    page.write_panned(&mut input, id(), Scale::new(density).unwrap(), left)
        .unwrap();
    input
}

fn paint(page: &PageRequest, density: u8, left: u32) -> Vec<u8> {
    let mut out = vec![];
    render::serve(
        Mode::PagePanned,
        id(),
        packet(page, density, left).as_slice(),
        &mut out,
    )
    .unwrap();
    assert!(out.len() <= PageFrame::max_reply(page.window).unwrap());
    out
}

fn frame(page: &PageRequest, density: u8, left: u32) -> PageFrame {
    let bytes = paint(page, density, left);
    PageFrame::read_panned(&bytes[..], id(), page.window, left).unwrap()
}

#[test]
fn right_edge_keeps_media_query_and_hit_regions_at_every_density() {
    for density in [5, 10, 13, 20, 30] {
        let width = u16::from(density) * 20;
        let page = request(WIDE, width, 0);
        let start = frame(&page, density, 0);
        let end = frame(&page, density, 4096);
        let last = width - 1;
        assert_eq!(start.hit_test(last, 3), None);
        assert_eq!(end.hit_test(last, 3), Some("next"));
        assert_eq!(end.pan.unwrap().limit, u32::from(width / 2));
        let boundary = width - u16::from(density) * 4;
        assert_eq!(end.hit_test(boundary - 1, 3), None);
        assert_eq!(end.hit_test(boundary, 3), Some("next"));
        assert_eq!(
            &end.rgba[4 * usize::from(boundary)..][..4],
            &[0, 255, 0, 255]
        );
        assert_eq!(end.content_height, start.content_height);
    }
}

#[test]
fn pan_never_exposes_a_clipped_child_or_moves_a_fixed_control() {
    let html = br#"<style>body{margin:0}div{width:300px;height:40px;background:white}
        section{width:50px;overflow:hidden}
        a{display:block;width:900px;height:20px;background:red}
        b{position:fixed;left:0;top:0;width:20px;height:20px;background:blue}
        </style><div><section><a href="hidden">word</a></section></div><b></b>"#;
    let page = request(html, 200, 0);
    let result = frame(&page, 10, 900);
    assert_eq!(result.pan.unwrap().limit, 100);
    assert_eq!(&result.rgba[..4], &[0, 0, 255, 255]);
    assert_eq!(result.hit_test(25, 4), None);
}

#[test]
fn wire_binds_offsets_and_cannot_cross_modes() {
    let page = request(WIDE, 200, 0);
    let input = packet(&page, 10, 20);
    assert!(PageRequest::read_scaled(&input[..], id()).is_err());
    let mut reply = paint(&page, 10, 20);
    assert!(PageFrame::read(&reply[..], id(), page.window).is_err());
    assert!(PageFrame::read_panned(&reply[..], id(), page.window, 21).is_err());
    for index in [40, 44] {
        let mut bad = reply.clone();
        bad[index..index + 4].fill(255);
        assert!(PageFrame::read_panned(&bad[..], id(), page.window, 20).is_err());
    }
    reply.push(1);
    assert!(PageFrame::read_panned(&reply[..], id(), page.window, 20).is_err());
    assert_eq!(
        page.write_panned(&mut vec![], id(), Scale::ONE, (1 << 20) + 1),
        Err(Error::Limit)
    );
}

#[test]
fn vertical_bands_keep_the_same_shifted_background_and_clip() {
    let html = br#"<style>
        body{margin:0;background:linear-gradient(to right,red,blue)}
        div{height:160px;width:300px}
        a{display:block;margin-left:250px;width:50px;height:160px;background:green}
        </style><div><a href="more"></a></div>"#;
    let page = request(html, 200, 0);
    let start = frame(&page, 10, 0);
    let shifted = frame(&page, 10, 100);
    let lower = frame(&request(html, 200, 80), 10, 100);
    assert_eq!(shifted.hit_test(199, 79), Some("more"));
    assert_eq!(lower.hit_test(199, 0), Some("more"));
    assert_eq!(shifted.pan, lower.pan);
    assert!(shifted.rgba == lower.rgba);
    assert_eq!(&shifted.rgba[..400], &start.rgba[400..800]);
}

#[test]
fn checked_page_links_can_name_https_stories_and_local_discussion_pages() {
    for (link, eligible) in [
        ("https://www.example.org/read/post.html", true),
        ("https://example.org/", true),
        ("item?id=42", true),
        ("item?id=3&part=2", true),
        ("user?id=reader#bio", true),
        ("next", true),
        ("//other.example/post", true),
        ("http://example.org", true),
        ("/a,b/c%20d e", true),
        // Only the click decides that no such destination is allowed.
        ("https://user@example.org/", true),
        ("javascript:void(0)", false),
        ("mailto:a@example.org", false),
        ("data:text/html,x", false),
        ("file:///etc/hosts", false),
    ] {
        let html = std::str::from_utf8(WIDE)
            .unwrap()
            .replace("href=\"next\"", &format!("href=\"{link}\""));
        let page = request(html.as_bytes(), 200, 0);
        let start = frame(&page, 10, 0);
        assert_eq!(start.hit_test(181, 10), None);
        let end = frame(&page, 10, 2000);
        assert_eq!(end.hit_test(181, 10), eligible.then_some(link), "{link}");
    }
}

#[test]
fn a_visible_field_and_submit_button_offer_the_same_empty_search() {
    let html = b"<form action='//index.example.org/' method=GET><input name=q type=search size=8><button>Search</button></form>";
    for density in [10, 20] {
        let width = u16::from(density) * 28;
        let page = frame(&request(html, width, 0), density, 0);
        let field = page.hit_test(width / 10, u16::from(density) * 2).unwrap();
        assert_eq!(field, "\u{1f}get:q://index.example.org/");
        assert!(
            page.hits
                .iter()
                .any(|h| h.left > width / 4 && h.target.as_deref() == Some(field))
        );
    }
}

#[test]
fn a_page_keeps_its_own_values_to_itself() {
    let html = b"<form action=/w><input type=hidden name=title value=secret><input name=search>\
        <label><input type=checkbox name=all checked>All</label><a href=/help>Help</a>\
        <button name=go value=1>Go</button><button name=fulltext>Search</button></form>";
    let page = frame(&request(html, 400, 0), 10, 0);
    let mut targets: Vec<_> = page
        .hits
        .iter()
        .filter_map(|h| h.target.as_deref())
        .collect();
    targets.sort_unstable();
    targets.dedup();
    assert_eq!(targets, ["\u{1f}get:search:/w", "/help"]);
}

#[test]
fn other_controls_cannot_make_search_targets() {
    for html in [
        "<input name=q>",
        "<form method=post><input name=q></form>",
        "<form><input name=q disabled></form>",
        "<form><input name=q style='display:none'></form>",
        "<form><input type=password name=q></form>",
        "<form><input name=q><input type=email name=mail></form>",
        "<form><input name=q><textarea name=note></textarea></form>",
        "<form><input name=q><button formaction='else'>Go</button></form>",
        "<form><input name=q autocomplete=cc-number></form>",
        "<form><input name=q><input name=q></form>",
        "<form><input name=q form=other></form>",
        "<a href='&#31;get:q:/find'>Link</a>",
    ] {
        let page = frame(&request(html.as_bytes(), 300, 0), 10, 0);
        assert!(page.hits.iter().all(|h| h.target.is_none()), "{html}");
    }
}

#[test]
fn a_closed_section_shows_its_summary_and_offers_to_open() {
    let closed = "<body style='margin:0'><details><summary>Question</summary>\
        <a href=answer>Answer</a><img src=x.png></details>after";
    let page = frame(&request(closed.as_bytes(), 200, 0), 10, 0);
    let opens = |page: &PageFrame| page.hit_test(40, 5).map(str::to_owned);
    assert_eq!(opens(&page).as_deref(), Some("\u{1f}open:0"));
    let names = |page: &PageFrame| {
        page.hits
            .iter()
            .any(|h| h.target.as_deref() == Some("answer"))
    };
    assert!(!names(&page));
    let mut html = closed.as_bytes().to_vec();
    assert!(protocol::toggle_section(&mut html, 0));
    let open = frame(&request(&html, 200, 0), 10, 0);
    assert!(names(&open) && open.content_height > page.content_height);
    assert_eq!(opens(&open), opens(&page));
}

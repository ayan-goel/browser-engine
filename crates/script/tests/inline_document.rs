//! No VM or I/O. The document must pass as a unit before its first task.
#[path = "../src/public/document.rs"]
mod document;

use document::Prepared;
use engine::{css, html::NodeKind};
use resources::broker::InlineScripts::{Blocked, Candidate};

fn prepare(text: &str) -> Option<Prepared> {
    Prepared::read(text.as_bytes(), Candidate, 0)
}

#[test]
fn snapshot_matches_source_order_and_ignores_later_edits() {
    let source = "\u{feff}<!doctype html><head><meta charset=UTF-8><SCRIPT>\r\nlet a = 2 < 4;\r</SCRIPT></head>\
        <body><div><script type='text/javascript'>const s = '&amp;';</script></div>\
        <script type=\"application/javascript\">let end = true;</script></body>";
    let mut page = prepare(source).unwrap();
    assert_eq!(
        page.scripts,
        [
            "\nlet a = 2 < 4;\n",
            "const s = '&amp;';",
            "let end = true;"
        ]
    );
    let added = page.document.create_element("script").unwrap();
    page.document.set_text_content(added, "late()").unwrap();
    let root = page.document.root();
    let html = *page.document.get(root).unwrap().children.last().unwrap();
    page.document.append_child(html, added).unwrap();
    assert_eq!(page.scripts.len(), 3);
    assert_eq!(page.scripts[2], "let end = true;");
}

#[test]
fn any_unsupported_element_rejects_the_entire_batch() {
    for bad in [
        "<base href='/'>",
        "<meta http-equiv=content-security-policy>",
        "<meta charset=windows-1252>",
        "<noscript>no</noscript>",
        "<template><script>x</script></template>",
        "<svg><script>x</script></svg>",
        "<math></math>",
        "<iframe></iframe>",
        "<div onload='x()'></div>",
        "<script src='app.js'></script>",
        "<script type=module>x</script>",
        "<script nonce=n>x</script>",
        "<script nomodule>x</script>",
        "<script type='' type='module'>x</script>",
        "<script/>x</script>",
        "<script><!-- legacy --></script>",
        "<script>x",
        "<script>x</script",
        "<script>x</script extra>",
        "<script",
        "<meta http-equiv=",
        "</script>",
        "<script>\0</script>",
    ] {
        assert!(
            prepare(&format!("<script>first()</script>{bad}")).is_none(),
            "{bad:?}"
        );
    }
}

#[test]
fn raw_text_comments_and_quoted_attributes_never_supply_tasks() {
    for source in [
        "<div>static</div>",
        "<!--<script>x</script>-->",
        "<textarea><script>x</script></textarea>",
        "<p title='<script>x</script>'></p>",
        "<style>/* <script>x</script> */</style>",
        "<title><script>x</script></title>",
    ] {
        assert!(prepare(source).is_none(), "{source}");
    }
}

#[test]
fn document_policy_and_utf8_fail_before_admission() {
    let source = b"<script>1</script>";
    for mask in 0..=255 {
        assert!(Prepared::read(source, Blocked, mask).is_none());
        assert_eq!(Prepared::read(source, Candidate, mask).is_some(), mask <= 3);
    }
    for input in [
        b"\xff<script>1</script>".as_slice(),
        b"<script>\xed\xa0\x80</script>",
        b"<script>1</script>\xe2",
    ] {
        assert!(Prepared::read(input, Candidate, 0).is_none());
    }
}

#[test]
fn eligibility_keeps_each_inline_style_restriction() {
    let html = b"<style>p{width:50px}</style><p style='height:10px'></p><script>1</script>";
    for mask in 0..4 {
        let page = Prepared::read(html, Candidate, mask).unwrap();
        let map = css::compute_with_policy(&page.document, &|_| None, page.styles);
        let (_,p)=map.iter().find(|(id,_)| matches!(&page.document.get(**id).unwrap().kind, NodeKind::Element{name,..} if name=="p")).unwrap();
        assert_eq!(p.width() == css::Length::Px(50.), mask & 1 == 0);
        assert_eq!(p.height() == css::Length::Px(10.), mask & 2 == 0);
    }
}

#[test]
fn byte_counts_and_element_count_stop_at_the_exact_limits() {
    let tag = |n| format!("<script>{}</script>", "x".repeat(n));
    for n in [15, 16, 17] {
        assert_eq!(prepare(&tag(1).repeat(n)).is_some(), n <= 16);
    }
    for n in [16383, 16384, 16385] {
        assert_eq!(prepare(&tag(n)).is_some(), n <= 16384);
    }
    for n in [32767, 32768, 32769] {
        let source = format!("{}{}{}", tag(12000), tag(12000), tag(n - 24000));
        assert_eq!(prepare(&source).is_some(), n <= 32768);
    }
    for n in [65535, 65536, 65537] {
        let mut source = tag(1);
        source.push_str(&" ".repeat(n - source.len()));
        assert_eq!(prepare(&source).is_some(), n <= 65536);
    }
}

#[test]
fn response_and_markup_must_both_pass_on_the_same_live_generation() {
    use resources::{
        Url,
        broker::{Broker, Completion, Intent},
    };
    let url = Url::parse("https://docs.example.org/").unwrap();
    let mut broker = Broker::public();
    for (policy, body, eligible) in [
        ("script-src 'none'", "<script>1</script>", false),
        (
            "script-src 'unsafe-inline'",
            "<script>1</script><base href='/'>",
            false,
        ),
        ("style-src 'none'", "<script>1</script>", true),
    ] {
        let id = broker
            .navigate(None, Intent::Live, url.clone())
            .unwrap()
            .document();
        let ticket = broker.dispatch().unwrap().ticket;
        broker
            .pin(ticket, &["93.184.216.34".parse().unwrap()])
            .unwrap();
        let response = format!(
            "HTTP/1.1 200 Test\r\nContent-Type: text/html\r\nContent-Security-Policy: {policy}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        broker.push(ticket, response.as_bytes()).unwrap();
        let Completion::Loaded(resource) = broker.finish(ticket).unwrap() else {
            panic!("expected HTML")
        };
        let prepare = |broker: &Broker| {
            let current = resource.request.document();
            Prepared::read(
                &resource.body,
                broker.inline_script_policy(current).ok()?,
                broker.style_blocks(current).ok()?,
            )
        };
        let page = prepare(&broker);
        assert_eq!(page.is_some(), eligible);
        if let Some(page) = page {
            assert!(page.styles.block_elements && page.styles.block_attributes);
        }
        let replacement = broker
            .navigate(Some(id), Intent::Live, url.clone())
            .unwrap();
        broker.cancel(replacement).unwrap();
        assert!(prepare(&broker).is_none());
        assert!(broker.dispatch().is_none());
    }
}

//! Whether scripts see what the page's own sheets hide, and which pages are
//! worth their scripts at all.
use page_script::{Limits, run};
use protocol::{ScriptReply, ScriptRequest};
use resources::{MediaType, Subresource};
use std::time::Duration;

const SHEET: &str = ".slide,.menu{display:none}.js .menu.open{display:flex}\
    @media print{#p{display:none}}@media (min-width:500px){.wide{display:none}}";

fn page(html: String) -> ScriptRequest {
    ScriptRequest {
        address: "https://a.test/".into(),
        width: 1000,
        height: 700,
        opened: 1_798_775_000_000,
        inline: true,
        last: false,
        presses: vec![],
        html: html.into_bytes(),
        files: vec![],
    }
}

fn reply(request: &ScriptRequest) -> ScriptReply {
    let time = Duration::from_secs(5);
    run(
        request,
        Limits {
            task: time,
            run: time,
        },
    )
    .0
}

#[test]
fn a_sheet_of_the_page_decides_what_is_hidden() {
    let mut request = page(
        "<!doctype html><html class=js><head><link rel=stylesheet href=a.css></head><p id=p>-</p>\
         <i class=slide></i><i class='menu open'></i><div class=wide><b></b></div>\
         <i class=slide style=display:block></i><script>\
         const seen = (s) => [...document.querySelectorAll(s)].map(n => getComputedStyle(n).display + n.offsetWidth);\
         const said = [seen('.slide'), seen('.menu'), seen('b'), seen('#p')];\
         document.querySelector('.slide').style.display = 'block';\
         document.querySelector('.menu').className = 'menu';\
         said.push(seen('.slide'), seen('.menu'));\
         document.getElementById('p').textContent = said.join(' ');</script>"
            .into(),
    );
    // The renderer needs the sheet too, so it is fetched before the scripts.
    let sheet = (Subresource::Style, "https://a.test/a.css".to_owned());
    assert_eq!(reply(&request), ScriptReply::Needs(vec![sheet.clone()]));
    request
        .files
        .push((sheet, Some((MediaType::Css, SHEET.as_bytes().to_vec()))));
    let ScriptReply::Document(html) = reply(&request) else {
        panic!("no document")
    };
    let html = String::from_utf8(html).unwrap();
    let said = "none0,block1000 flex1000 inline0 block1000 block1000,block1000 none0";
    assert!(html.contains(&format!("<p id=\"p\">{said}</p>")), "{html}");
}

#[test]
fn a_page_that_reads_without_its_scripts_waits_for_few_of_them() {
    let scripts = |count| {
        (0..count)
            .map(|n| format!("<script src={n}.js></script>"))
            .collect::<String>()
    };
    let words = "A page that came with its words. ".repeat(40);
    let asks = |html| matches!(reply(&page(html)), ScriptReply::Needs(_));
    assert!(asks(format!("<p>{words}</p>{}", scripts(16))));
    assert!(!asks(format!("<p>{words}</p>{}", scripts(17))));
    assert!(asks(format!("<p>Loading</p>{}", scripts(17))));
}

#[test]
fn pictures_that_only_count_visits_are_left_out() {
    let html = "<p>Seen<img src=a.png><script>\
        const pixel = document.createElement('img');\
        pixel.src = 'https://sb.scorecardresearch.com/p?c1=2'; document.body.append(pixel);</script>";
    let ScriptReply::Document(html) = reply(&page(html.into())) else {
        panic!("no document")
    };
    let html = String::from_utf8(html).unwrap();
    assert!(
        html.contains("a.png") && !html.contains("scorecard"),
        "{html}"
    );
}

#[test]
fn rules_for_readers_without_scripts_do_not_hold() {
    let html = "<noscript><style>p{display:none}</style></noscript><p>Text</p><script>\
        const p = document.querySelector('p'); p.textContent = getComputedStyle(p).display;</script>";
    let ScriptReply::Document(html) = reply(&page(html.into())) else {
        panic!("no document")
    };
    assert!(String::from_utf8(html).unwrap().contains("<p>block</p>"));
}

#[test]
fn a_robot_check_keeps_its_own_message() {
    let html = "<p>Checking</p><script>window._cf_chl_opt = {}; document.body.innerHTML = '<p>Another text'</script>";
    assert_eq!(reply(&page(html.into())), ScriptReply::Unchanged);
}

#[test]
fn later_sections_stand_lower_and_still_in_view() {
    let html = "<!doctype html><section id=a>1</section><section id=b>2</section><section id=c>3</section>\
        <section id=d>4</section><p id=p></p><script>\
        const tops = [...document.querySelectorAll('section')].map(s => s.getBoundingClientRect().top);\
        new IntersectionObserver(all => {\
          document.getElementById('p').textContent = tops + ' ' + all.map(e => e.target.id + e.isIntersecting);\
        }).observe(document.getElementById('a'));</script>";
    let ScriptReply::Document(html) = reply(&page(html.into())) else {
        panic!("no document")
    };
    let html = String::from_utf8(html).unwrap();
    assert!(
        html.contains("<p id=\"p\">0,280,560,560 atrue</p>"),
        "{html}"
    );
}

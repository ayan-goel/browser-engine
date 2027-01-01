//! Presses, each answered by a new run that repeats the ones before it.
use page_script::{Limits, run};
use protocol::{ScriptReply, ScriptRequest};
use std::time::Duration;

fn page(html: &str) -> ScriptRequest {
    ScriptRequest {
        address: "https://a.test/".into(),
        width: 1000,
        height: 700,
        opened: 1_798_775_000_000,
        inline: true,
        last: true,
        presses: vec![],
        html: html.into(),
        files: vec![],
    }
}

fn shown(request: &ScriptRequest) -> String {
    let time = Duration::from_secs(5);
    let limits = Limits {
        task: time,
        run: time,
    };
    match run(request, limits) {
        (ScriptReply::Document(html), _) => String::from_utf8(html).unwrap(),
        other => panic!("{other:?}"),
    }
}

/// The number that the finished page gives the element with this text.
fn number(html: &str, text: &str) -> Option<u32> {
    let at = html.find(&format!(">{text}<"))?;
    let tag = &html[html[..at].rfind('<')?..at];
    let digits = tag.split("data-be-press=\"").nth(1)?;
    digits.split('"').next()?.parse().ok()
}

fn press(request: &mut ScriptRequest, text: &str) -> String {
    let html = shown(request);
    let number = number(&html, text).unwrap_or_else(|| panic!("{text} in {html}"));
    request.presses.push(number);
    shown(request)
}

#[test]
fn a_menu_opens_closes_and_its_entries_answer_too() {
    let mut request = page(
        "<button id=b aria-expanded=false>Menu</button><ul id=m hidden></ul><p id=p>none</p><script>\
         const b = document.getElementById('b'), m = document.getElementById('m');\
         b.addEventListener('click', () => { m.hidden = !m.hidden;\
           b.setAttribute('aria-expanded', !m.hidden); });\
         const item = document.createElement('li'); item.textContent = 'First'; m.append(item);\
         m.addEventListener('click', (e) => setTimeout(() => {\
           document.getElementById('p').textContent = 'chose ' + e.target.textContent; }, 300));</script>",
    );
    let html = shown(&request);
    assert!(html.contains("hidden") && number(&html, "First").is_none());
    let html = press(&mut request, "Menu");
    assert!(
        html.contains("aria-expanded=\"true\"") && !html.contains("hidden"),
        "{html}"
    );
    // The list listens for its entries and is told which one was pressed.
    assert!(press(&mut request, "First").contains("chose First"));
    request.presses.pop();
    assert!(press(&mut request, "Menu").contains("hidden"));
}

#[test]
fn labels_boxes_and_choices_change_without_any_listener() {
    let mut request = page(
        "<label for=c>Box</label><input id=c type=checkbox><label>One<input type=radio name=r checked></label>\
         <label for=two>Two</label><input id=two type=radio name=r><script>1</script>",
    );
    let html = press(&mut request, "Box");
    let html = html.replace(" data-be-press", "\ndata");
    assert!(
        html.contains("checked=\"\" id=\"c\"")
            || html.contains("id=\"c\" type=\"checkbox\" checked"),
        "{html}"
    );
    let html = press(&mut request, "Two");
    assert_eq!(html.matches("checked=\"\"").count(), 2, "{html}");
    let html = press(&mut request, "Box");
    assert_eq!(html.matches("checked=\"\"").count(), 1, "{html}");
}

#[test]
fn links_that_lead_somewhere_and_large_listeners_are_left_alone() {
    let filler = "<i></i>".repeat(50);
    let html = shown(&page(&format!(
        "<a href=/next>Next</a><a href=#>Here</a><a href=#part>Part</a><div id=d>{filler}</div>\
         <button disabled>Off</button><b data-be-press=7>Fake</b><script>\
         for (const el of document.querySelectorAll('a,div')) el.onclick = () => {{}};</script>"
    )));
    assert!(
        number(&html, "Here").is_some() && number(&html, "Part").is_some(),
        "{html}"
    );
    for text in ["Next", "Off", "Fake"] {
        assert_eq!(number(&html, text), None, "{html}");
    }
    assert!(
        !html.contains("id=\"d\" data-be") && !html.contains("<div data-be"),
        "{html}"
    );
}

#[test]
fn a_press_that_names_nothing_changes_nothing() {
    let mut request = page("<button>A</button><script>1</script>");
    request.presses.push(900);
    let time = Duration::from_secs(5);
    let limits = Limits {
        task: time,
        run: time,
    };
    assert_eq!(run(&request, limits).0, ScriptReply::Unchanged);
}

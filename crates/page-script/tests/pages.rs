//! Small pages that do what real ones do, from their bytes to new markup.
use page_script::{Limits, Notes, run};
use protocol::{Body, ScriptReply, ScriptRequest};
use resources::{MediaType, Subresource};
use std::time::Duration;

const LIMITS: Limits = Limits {
    task: Duration::from_secs(5),
    run: Duration::from_secs(5),
};

fn page(html: &str) -> ScriptRequest {
    ScriptRequest {
        address: "https://a.test/dir/page?q=1".into(),
        width: 1000,
        height: 700,
        opened: 1_798_775_000_000,
        inline: true,
        last: false,
        presses: vec![],
        html: html.into(),
        files: vec![],
    }
}

fn outcome(request: &ScriptRequest) -> (ScriptReply, Notes) {
    run(request, LIMITS)
}

/// The body of the finished document.
fn body(request: &ScriptRequest) -> String {
    let (reply, notes) = outcome(request);
    let ScriptReply::Document(html) = reply else {
        panic!("{reply:?} {notes:?}")
    };
    let html = String::from_utf8(html).unwrap();
    // The marks for presses have tests of their own.
    let mut parts = html.split(" data-be-press=\"");
    let first = parts.next().unwrap().to_owned();
    let html = parts.fold(first, |all, part| all + part.split_once('"').unwrap().1);
    let start = html.find("<body>").unwrap() + 6;
    html[start..html.rfind("</body>").unwrap()]
        .trim()
        .to_owned()
}

fn write(script: &str) -> String {
    body(&page(&format!(
        "<!doctype html><p id=out>-</p><script>const say = (v) => out_.textContent = String(v);\
         const out_ = document.getElementById('out');{script}</script>"
    )))
}

fn script(name: &str, text: &str) -> ((Subresource, String), Body) {
    let file = (MediaType::Script, text.as_bytes().to_vec());
    ((Subresource::Script, name.into()), Some(file))
}

#[test]
fn scripts_edit_the_document_and_leave_no_trace_of_themselves() {
    let html = "<!doctype html><title>t</title><ul></ul><noscript>Turn it on</noscript><script>\
        const list = document.querySelector('ul');\
        for (const [i, word] of ['a<b', 'c'].entries()) {\
          const li = document.createElement('li');\
          li.className = 'x'; li.classList.add('n' + i); li.dataset.myKey = i;\
          li.style.marginTop = '2px'; li.append(word); list.append(li);\
        }\
        list.insertAdjacentHTML('beforeend', '<li><b>d</b>');</script>";
    assert_eq!(
        body(&page(html)),
        "<ul><li class=\"x n0\" data-my-key=\"0\" style=\"margin-top: 2px;\">a&lt;b</li>\
         <li class=\"x n1\" data-my-key=\"1\" style=\"margin-top: 2px;\">c</li><li><b>d</b></li></ul>"
    );
}

#[test]
fn events_timers_and_jobs_run_in_a_browser_s_order() {
    let trace = write(
        "const t = []; const on = (o, e) => o.addEventListener(e, () => t.push(e));\
         on(document, 'DOMContentLoaded'); on(window, 'load');\
         setTimeout(() => { t.push('late'); say(t); }, 900); setTimeout(() => t.push('soon'));\
         Promise.resolve().then(() => t.push('job')); queueMicrotask(() => t.push('micro'));\
         requestAnimationFrame(() => t.push('frame')); t.push(document.readyState);",
    );
    assert_eq!(
        trace,
        "<p id=\"out\">loading,job,micro,DOMContentLoaded,load,soon,frame,late</p>"
    );
}

#[test]
fn clicks_bubble_and_a_cancelled_one_says_so() {
    let trace = write(
        "const t = []; document.body.addEventListener('click', (e) => t.push('up', e.target.id), false);\
         document.addEventListener('click', () => t.push('down'), true);\
         out_.onclick = (e) => { t.push('at'); return false; };\
         t.push(out_.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }))); say(t);",
    );
    assert_eq!(trace, "<p id=\"out\">down,at,up,out,false</p>");
}

#[test]
fn selectors_addresses_and_forms_read_as_in_a_browser() {
    for (code, value) in [
        (
            "document.querySelectorAll('body > p:not(.x), script[src]').length",
            "1",
        ),
        (
            "out_.matches('p#out:first-child') && !out_.matches('.a .b')",
            "true",
        ),
        ("new URL('../x?y#z', location).href", "https://a.test/x?y#z"),
        ("new URLSearchParams(location.search).get('q')", "1"),
        (
            "(() => { const a = document.createElement('a'); a.href = 'z'; return a.pathname; })()",
            "/dir/z",
        ),
        ("matchMedia('(min-width: 900px)').matches", "true"),
        (
            "new Intl.NumberFormat('en-US').format(1234567.5)",
            "1,234,567.5",
        ),
        ("new Date(0).toISOString()", "1970-01-01T00:00:00.000Z"),
        (
            "typeof eval + typeof WebSocket + typeof indexedDB",
            "undefinedundefinedundefined",
        ),
        (
            "(() => { try { return Function('return 1')(); } catch { return 'refused'; } })()",
            "refused",
        ),
        (
            "(localStorage.setItem('k', 1), localStorage.k + document.cookie)",
            "1",
        ),
    ] {
        assert_eq!(
            write(&format!("say({code})")),
            format!("<p id=\"out\">{value}</p>"),
            "{code}"
        );
    }
}

#[test]
fn custom_elements_show_what_is_in_their_shadow() {
    let html = "<!doctype html><x-card><i>light</i></x-card><script>\
        customElements.define('x-card', class extends HTMLElement {\
          static observedAttributes = ['k'];\
          constructor() { super(); this.attachShadow({ mode: 'open' }).innerHTML = '<h2>Top</h2><slot>none</slot>'; }\
          connectedCallback() { this.setAttribute('k', 'v'); }\
          attributeChangedCallback(name, old, now) { this.shadowRoot.querySelector('h2').append(name + now); }\
        });</script>";
    assert_eq!(
        body(&page(html)),
        "<x-card k=\"v\"><h2>Topkv</h2><slot><i>light</i></slot></x-card>"
    );
}

#[test]
fn files_are_asked_for_first_and_run_in_order() {
    let html = "<!doctype html><p id=p></p><script defer src=/late.js></script>\
        <script src=https://cdn.test/lib.js></script><script>p.append = null; document.querySelector('p').textContent += 'inline ';</script>\
        <script src=https://www.googletagmanager.com/gtag/js></script>";
    let mut request = page(html);
    let (reply, _) = outcome(&request);
    let wanted = ["https://a.test/late.js", "https://cdn.test/lib.js"];
    let needs = wanted.map(|name| (Subresource::Script, name.to_owned()));
    assert_eq!(reply, ScriptReply::Needs(needs.into()));
    let add = |word: &str| {
        format!("globalThis.p = {{}}; document.querySelector('p').textContent += '{word} ';")
    };
    request.files = vec![
        script(wanted[0], &add("late")),
        script(wanted[1], &add("lib")),
    ];
    assert_eq!(body(&request), "<p id=\"p\">lib inline late </p>");
}

#[test]
fn modules_bring_the_files_they_name_and_nothing_from_elsewhere() {
    let html = "<!doctype html><p>-</p><script type=importmap>{\"imports\":{\"lib\":\"https://cdn.test/lib.js\"}}</script>\
        <script type=module>import { name } from 'lib';\
        import('https://other.test/x.js').catch(() => { document.querySelector('p').textContent = name; });</script>";
    let mut request = page(html);
    let lib = (Subresource::Script, "https://cdn.test/lib.js".to_owned());
    assert_eq!(outcome(&request).0, ScriptReply::Needs(vec![lib.clone()]));
    request.files = vec![script(&lib.1, "export * from './part.js';")];
    let part = (Subresource::Script, "https://cdn.test/part.js".to_owned());
    assert_eq!(outcome(&request).0, ScriptReply::Needs(vec![part.clone()]));
    request
        .files
        .push(script(&part.1, "export const name = 'found';"));
    assert_eq!(body(&request), "<p>found</p>");
}

#[test]
fn data_comes_only_from_the_same_site_and_only_by_get() {
    let html = "<!doctype html><p>-</p><script>(async () => {\
        const t = []; const ask = async (...a) => { try { t.push((await (await fetch(...a)).json()).v); } catch (e) { t.push(e.name); } };\
        await ask('https://other.test/d'); await ask('/d', { method: 'POST' }); await ask('https://api.a.test/d');\
        document.querySelector('p').textContent = t; })();</script>";
    let mut request = page(html);
    let data = (Subresource::Data, "https://api.a.test/d".to_owned());
    assert_eq!(outcome(&request).0, ScriptReply::Needs(vec![data.clone()]));
    request.files = vec![(data, Some((MediaType::Json, b"{\"v\":7}".to_vec())))];
    assert_eq!(body(&request), "<p>TypeError,TypeError,7</p>");
    // On the last run a file that never came is a failed one.
    request.files.clear();
    request.last = true;
    assert_eq!(body(&request), "<p>TypeError,TypeError,TypeError</p>");
}

#[test]
fn a_policy_in_the_page_or_its_headers_stops_inline_scripts() {
    let html = "<!doctype html><head><meta http-equiv=Content-Security-Policy content=\"script-src https://cdn.test\"></head>\
        <p>kept</p><script>document.querySelector('p').textContent = 'changed and longer';</script>";
    assert_eq!(body(&page(html)), "<p>kept</p>");
    let mut headers =
        page("<p>kept</p><script>document.querySelector('p').textContent = 'changed'</script>");
    headers.inline = false;
    assert_eq!(body(&headers), "<p>kept</p>");
}

#[test]
fn a_page_that_breaks_or_runs_too_long_stays_as_it_came() {
    let text = "Words that a reader came for. ".repeat(20);
    for code in [
        "for (;;) {}",
        "const keep = []; for (;;) keep.push(new Array(1000).fill('x'));",
        "document.body.textContent = '';",
        "const again = () => { Promise.resolve().then(again); }; again();",
    ] {
        let request = page(&format!(
            "<!doctype html><p>{text}</p><script>{code}</script>"
        ));
        let short = Limits {
            task: Duration::from_millis(300),
            run: Duration::from_millis(600),
        };
        assert_eq!(run(&request, short).0, ScriptReply::Unchanged, "{code}");
    }
    // One broken script does not stop the next one.
    let html = "<!doctype html><p>a</p><script>nothing.here();</script>\
        <script>document.querySelector('p').textContent = 'b';</script>";
    assert_eq!(body(&page(html)), "<p>b</p>");
}

#[test]
fn a_repeated_run_gives_the_same_answer() {
    let html = "<!doctype html><p></p><script>document.querySelector('p').textContent =\
        [Math.random(), Date.now(), new Date().getTime(), crypto.randomUUID(), performance.now()];</script>";
    let first = body(&page(html));
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(body(&page(html)), first);
}

#[test]
fn a_library_learns_which_selectors_it_has_to_answer_itself() {
    let tried = write(
        "const out = []; for (const s of ['p:visible', 'p:eq(0)', 'p:hover', 'p:-webkit-autofill', 'p:not(:first)']) {\
           try { out.push(out_.matches(s)); } catch (e) { out.push(e.name); } } say(out);",
    );
    assert_eq!(
        tried,
        "<p id=\"out\">SyntaxError,SyntaxError,false,false,SyntaxError</p>"
    );
}

#[test]
fn a_described_script_runs_only_if_it_is_that_file() {
    let code = "out_.textContent = 'ran'";
    for (digest, text) in [
        (
            "QEW9Riid/piBa4pSzIfBd40WVrRaD8VGeaStnSnnrmBkTZYkgABB5FHoZoL11ZDc",
            "ran",
        ),
        (
            "cDZ11LoZoHF5BBAgkYZTkBmrnnSntSaeGV8DaRrVW04dBfIzSp4aBip/diiR9WEQ",
            "-",
        ),
    ] {
        let mut request = page(&format!(
            "<p id=out>-</p><script>const out_ = document.getElementById('out')</script>\
             <script src=a.js integrity=sha384-{digest}></script>"
        ));
        request.files.push(script("https://a.test/dir/a.js", code));
        assert_eq!(body(&request), format!("<p id=\"out\">{text}</p>"));
    }
}

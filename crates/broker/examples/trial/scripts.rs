//! Pages whose scripts run in the worker, for the package that has one.
use super::site::{Act, Step, page, part};
use resources::Subresource::{Data, Script};

const SCRIPTED: &[u8] = b"<title>Before scripts</title><p id=p>The server's text stands here\
    <script src=app.js></script>";
const APP: &[u8] = b"fetch('/words.json').then(r => r.json()).then(words => {\
    document.title = words.title;\
    document.getElementById('p').textContent = words.text;\
    document.body.style.background = '#123456' })";
const WORDS: &[u8] =
    br#"{"title":"After scripts","text":"The script wrote this from its own data"}"#;
/// One press turns the whole page another color.
const PRESSED: &[u8] = b"<title>Pressed</title><style>body{margin:0;background:#123456}\
    button{display:block;width:100%;height:300px;border:0;background:#fff}</style>\
    <button>Press</button><script>document.querySelector('button').onclick =\
    (e) => { e.target.style.background = '#a02040' }</script>";
/// Ends only when the worker stops it.
const ENDLESS: &[u8] = b"<title>Endless</title><p>The server's text\
    <script>document.title = 'Never'; for (;;) {}</script>";

pub fn plan(first: &str) -> Option<Vec<Step>> {
    let file = |media, body: &'static [u8]| Act::Padded(media, body, body.len());
    match first {
        "/scripted" => Some(vec![
            page("/scripted", Act::Html(SCRIPTED)),
            part("/app.js", Script, file("text/javascript", APP)),
            part("/words.json", Data, file("application/json", WORDS)),
        ]),
        "/pressed" => Some(vec![page("/pressed", Act::Html(PRESSED))]),
        "/endless" => Some(vec![page("/endless", Act::Html(ENDLESS))]),
        _ => None,
    }
}

//! A synthetic page shaped like the first candidate, and what goes wrong
//! around it. No byte here came from that site.
use resources::Subresource::{self, Image, Style};

pub const ORIGIN: &str = "https://fixture.test";
pub const PAGE: &[u8] = include_bytes!("../../../../tests/live-path/fixture/index.html");
pub const SHEET: &[u8] = include_bytes!("../../../../tests/live-path/fixture/style.css");
pub const LOGO: &[u8] = include_bytes!("../../../../tests/live-path/fixture/logo.png");

/// One more than wire 3 admits for a document or a sheet.
const HEAVY: usize = resources::page::HTML + 1;

const FOREIGN: &[u8] = b"<title>Foreign parts</title>\
    <link rel=stylesheet href=https://10.0.0.1/a.css><link rel=stylesheet href=moved.css>\
    <p>Only the logo belongs here<img src=//printer.local/b.png><img src=ftp://fixture.test/c.png>\
    <img src=logo.png>";
/// One wide translucent gradient. Its pixels are mixed one by one, which a
/// plain frame can afford and a dense one cannot.
const COSTLY: &[u8] = b"<title>Costly</title><style>body{margin:0;background:#e8efe9}\
    div{height:400px;--g:repeating-conic-gradient(rgba(9,9,9,.02),rgba(200,9,9,.02) 9deg);\
    background:var(--g),var(--g),var(--g),var(--g),var(--g),var(--g),var(--g),var(--g),var(--g)}\
    </style>\
    <div></div><p>Drawn with less detail";
const HELD: &[u8] = b"<title>Held</title><p>Waiting<img src=held.png>";
const EXTRA: &[u8] = b"<title>Extra</title><p>One image too many<img src=logo.png>";

#[derive(Clone, Copy)]
pub enum Act {
    Html(&'static [u8]),
    Css(&'static [u8]),
    Png(&'static [u8]),
    /// A success with this media type, padded with spaces to a length.
    Padded(&'static str, &'static [u8], usize),
    /// A success with these extra or replaced header lines.
    Fields(&'static str),
    Redirect(&'static str),
    Status(u16),
    /// Another authority signed the certificate.
    Certificate,
    /// The right authority signed it, but it expired in 2001.
    Expired,
    /// One public and one loopback answer.
    PrivateAnswer,
    /// The connection reports another address than the checked one.
    OtherPeer,
    /// One byte every 400 ms, until the 10 s header limit ends it.
    Trickle,
    /// No answer at all. Only the owner ends this one.
    Hold,
}

#[derive(Clone, Copy)]
pub struct Step {
    pub target: &'static str,
    pub kind: Option<Subresource>,
    pub act: Act,
}

pub fn page(target: &'static str, act: Act) -> Step {
    Step {
        target,
        kind: None,
        act,
    }
}

pub fn part(target: &'static str, kind: Subresource, act: Act) -> Step {
    Step {
        target,
        kind: Some(kind),
        act,
    }
}

pub fn plan(first: &str) -> Option<Vec<Step>> {
    use Act::*;
    let logo = part("/logo.png", Image, Png(LOGO));
    let parts = [part("/style.css", Style, Css(SHEET)), logo];
    let alone = |target, act| Some(vec![page(target, act)]);
    match first {
        "/" => Some([&[page("/", Html(PAGE))][..], &parts].concat()),
        // Where the page's own link leads.
        "/again.html" => Some([&[page("/again.html", Html(PAGE))][..], &parts].concat()),
        "/moved" => {
            let hops = [page("/moved", Redirect("/")), page("/", Html(PAGE))];
            Some([&hops[..], &parts].concat())
        }
        "/heavy" => Some(vec![
            page("/heavy", Html(PAGE)),
            part("/style.css", Style, Padded("text/css", b"", HEAVY)),
            logo,
        ]),
        "/foreign" => Some(vec![
            page("/foreign", Html(FOREIGN)),
            part("/moved.css", Style, Redirect("https://10.0.0.1/a.css")),
            logo,
        ]),
        "/held" => Some(vec![
            page("/held", Html(HELD)),
            part("/held.png", Image, Hold),
        ]),
        "/wide" => alone(
            "/wide",
            Html(include_bytes!(
                "../../../../tests/live-path/fixture/wide.html"
            )),
        ),
        "/costly" => alone("/costly", Html(COSTLY)),
        // Each redirect here is its own request. The sixth is refused.
        "/loop" => {
            let steps = [
                ("/loop", "/loop?1"),
                ("/loop?1", "/loop?2"),
                ("/loop?2", "/loop?3"),
                ("/loop?3", "/loop?4"),
                ("/loop?4", "/loop?5"),
                ("/loop?5", "/loop?6"),
            ];
            Some(steps.map(|(from, to)| page(from, Redirect(to))).to_vec())
        }
        "/away" => alone("/away", Redirect("https://10.0.0.1/")),
        "/plain" => alone("/plain", Redirect("ftp://fixture.test/")),
        "/private" => alone("/private", PrivateAnswer),
        "/peer" => alone("/peer", OtherPeer),
        "/certificate" => alone("/certificate", Certificate),
        "/expired" => alone("/expired", Expired),
        "/large" => alone("/large", Padded("text/html", b"", HEAVY)),
        "/download" => alone("/download", Fields("Content-Disposition: attachment")),
        "/archive" => alone("/archive", Padded("application/zip", b"PK", 9)),
        "/status" => alone("/status", Status(503)),
        "/trickle" => alone("/trickle", Trickle),
        "/hold" => alone("/hold", Hold),
        // A control. Its image is not planned, so the ledger must object.
        "/extra" => alone("/extra", Html(EXTRA)),
        _ => super::scripts::plan(first).or_else(|| super::limits::plan(first)),
    }
}

impl Act {
    /// Null when the peer must never get far enough to answer.
    pub fn response(self) -> Option<Vec<u8>> {
        let whole = |media: &str, fields: &str, body: &[u8]| {
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {media}\r\n{fields}Content-Length: {}\r\n\r\n",
                body.len()
            );
            Some([head.as_bytes(), body].concat())
        };
        match self {
            Self::Html(body) => whole("text/html; charset=utf-8", "", body),
            Self::Css(body) => whole("text/css", "", body),
            Self::Png(body) => whole("image/png", "", body),
            Self::Padded(media, start, length) => {
                let mut body = start.to_vec();
                body.resize(length, b' ');
                whole(media, "", &body)
            }
            Self::Fields(line) => whole("text/html", &format!("{line}\r\n"), b"<p>refused"),
            Self::Redirect(to) => Some(
                format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\n\r\n").into(),
            ),
            Self::Status(code) => {
                Some(format!("HTTP/1.1 {code} Refused\r\nContent-Length: 0\r\n\r\n").into())
            }
            _ => None,
        }
    }
}

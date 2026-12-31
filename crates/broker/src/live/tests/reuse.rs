//! Several requests of one page over one connection.
use super::*;
use resources::Subresource;
use resources::broker::DocumentId;
use std::io::{Read, Write};
use std::thread::JoinHandle;

const PAGE: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\nok";
const PART: &str = "HTTP/1.1 200 OK\r\nContent-Type: image/gif\r\nContent-Length: 6\r\n\r\nGIF89a";

/// Serve each inner list over one connection and then close it. Return the
/// request lines that every connection carried.
fn serve_lists(
    listener: TcpListener,
    peers: Vec<Peer>,
    lists: Vec<Vec<String>>,
) -> JoinHandle<Vec<Vec<String>>> {
    std::thread::spawn(move || {
        let mut seen = vec![];
        for (mut peer, replies) in peers.into_iter().zip(lists) {
            let (mut socket, _) = listener.accept().unwrap();
            let mut lines = vec![];
            let mut replies = replies.into_iter();
            let mut next = replies.next();
            let mut bytes = [0; 8192];
            while let Some(reply) = &next {
                let n = socket.read(&mut bytes).unwrap_or(0);
                if n == 0 {
                    break;
                }
                peer.deliver(&bytes[..n]);
                let mut plain = [0; 8192];
                if !peer.server.is_handshaking()
                    && let Ok(n) = peer.server.reader().read(&mut plain)
                    && n > 0
                {
                    let text = String::from_utf8(plain[..n].to_vec()).unwrap();
                    assert!(text.ends_with("Connection: keep-alive\r\n\r\n"));
                    lines.push(text.lines().next().unwrap().to_owned());
                    peer.server.writer().write_all(reply.as_bytes()).unwrap();
                    next = replies.next();
                }
                for record in peer.outgoing() {
                    socket.write_all(&record).unwrap();
                }
            }
            seen.push(lines);
        }
        seen
    })
}

struct Page<'a> {
    broker: Broker,
    document: Option<DocumentId>,
    kept: Kept,
    io: local::Local<'a>,
    root: Vec<u8>,
}

impl Page<'_> {
    /// Load the page first and then its parts.
    fn get(&mut self, name: &str) -> Result<Vec<u8>, Error> {
        let request = match self.document {
            None => {
                let url = Url::parse(name).unwrap();
                self.broker.navigate(None, Intent::Live, url).unwrap()
            }
            Some(page) => self.broker.enqueue(page, Subresource::Image, name).unwrap(),
        };
        self.document.get_or_insert(request.document());
        let ticket = self.broker.dispatch().unwrap().ticket;
        let stop = AtomicBool::new(false);
        let outcome = super::super::drive_with(
            &mut self.broker,
            ticket,
            clocks(&Duration::default, &stop),
            &mut self.io,
            Ok(tls::Trust::Explicit(&self.root)),
            Some(&mut self.kept),
        );
        match outcome.result? {
            Completion::Loaded(part) => Ok(part.body),
            other => panic!("Expected content, not {other:?}"),
        }
    }
}

/// Load a page and three parts. Return the bodies' success, the requests of
/// every connection and how many names were looked up.
fn load(lists: &[&[&str]], names: &[&str]) -> (Vec<bool>, Vec<Vec<String>>, usize) {
    let listener = listen();
    let [a, b, c, d] = Peer::matching(tls_peer::Profile::default());
    let mut page = Page {
        broker: Broker::public(),
        document: None,
        kept: Kept::default(),
        io: local(&listener, &|| false),
        root: a.root.clone(),
    };
    let lists: Vec<Vec<_>> = lists
        .iter()
        .map(|list| list.iter().map(|reply| (*reply).to_owned()).collect())
        .collect();
    let server = serve_lists(listener, vec![a, b, c, d], lists);
    let loaded = names.iter().map(|name| page.get(name).is_ok()).collect();
    let lookups = page.io.lookups.len();
    drop(page);
    (loaded, server.join().unwrap(), lookups)
}

const NAMES: [&str; 4] = ["https://fixture.test/", "a.gif", "b.gif", "c.gif"];

#[test]
fn a_page_and_its_parts_share_one_verified_connection() {
    let (loaded, seen, lookups) = load(&[&[PAGE, PART, PART, PART]], &NAMES);
    assert_eq!(loaded, [true; 4]);
    let gets = ["/", "/a.gif", "/b.gif", "/c.gif"].map(|path| format!("GET {path} HTTP/1.1"));
    assert_eq!(seen, [gets]);
    assert_eq!(lookups, 1);
}

#[test]
fn a_closed_connection_is_replaced_without_losing_the_request() {
    // The server closes after two replies and never sees the third request
    // on that connection.
    let (loaded, seen, lookups) = load(&[&[PAGE, PART], &[PART, PART]], &NAMES);
    assert_eq!(loaded, [true; 4]);
    assert_eq!(seen[1], ["GET /b.gif HTTP/1.1", "GET /c.gif HTTP/1.1"]);
    assert_eq!(lookups, 2);
}

#[test]
fn a_doubtful_end_never_carries_another_request() {
    let doubtful = [
        // The server announces the end itself.
        PART.replace("\r\n\r\n", "\r\nConnection: close\r\n\r\n"),
        PART.replace("HTTP/1.1", "HTTP/1.0"),
        // Two framings, or one with bytes behind it.
        PART.replace(
            "Content-Length: 6\r\n\r\nGIF89a",
            "Content-Length: 6\r\nTransfer-Encoding: chunked\r\n\r\n6\r\nGIF89a\r\n0\r\n\r\n",
        ),
        PART.replace(
            "Content-Length: 6",
            "Content-Length: 6\r\nContent-Length: 6",
        ),
    ];
    for reply in &doubtful {
        let (loaded, seen, lookups) = load(&[&[PAGE, reply], &[PART]], &NAMES[..3]);
        assert_eq!(loaded, [true; 3], "{reply}");
        assert_eq!(seen[1], ["GET /b.gif HTTP/1.1"], "{reply}");
        assert_eq!(lookups, 2, "{reply}");
    }
}

#[test]
fn a_cut_answer_fails_and_is_not_asked_again() {
    let cut = "HTTP/1.1 200 OK\r\nContent-Type: image/gif\r\nContent-Length: 60\r\n\r\nGIF89a";
    let (loaded, seen, _) = load(&[&[PAGE, cut], &[PART]], &NAMES[..3]);
    assert_eq!(loaded, [true, false, true]);
    // The next part starts over. The cut one was sent exactly once.
    assert_eq!(seen[0], ["GET / HTTP/1.1", "GET /a.gif HTTP/1.1"]);
    assert_eq!(seen[1], ["GET /b.gif HTTP/1.1"]);
}

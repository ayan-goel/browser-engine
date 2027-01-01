pub(super) fn fixture(path: &str) -> Option<Vec<u8>> {
    let (media, bytes): (&str, &[u8]) = match path {
        "/old/start" => return Some(redirect("/color.html")),
        "/unsupported-redirect" => {
            return Some(b"HTTP/1.1 302 Found\r\nLocation: /color.html\r\nContent-Type: text/plain\r\nContent-Length: 0\r\n\r\n".to_vec());
        }
        "/utf16" => ("text/html", b"\xff\xfe<\0p\0>\0"),
        "/late-policy" => (
            "text/html",
            b"<link rel=stylesheet href=color.css><meta http-equiv=Content-Security-Policy content=none>",
        ),
        "/late-encoding" => (
            "text/html",
            b"<link rel=stylesheet href=color.css><meta charset=windows-1252>",
        ),
        "/protected" => (
            "text/html",
            b"<link rel=stylesheet href=color.css integrity=sha256-AAAA><p>Offline text",
        ),
        "/partial" => (
            "text/html",
            b"<link rel=stylesheet href=pattern.gif><link rel=stylesheet href=color.css>\
              <p>Offline<img src=policy alt=blocked><img src=status alt=status>\
              <img src=wrong-cert alt=certificate><img src=transport alt=transport>\
              <img src=absent.png alt=absent><img src=pattern.png alt=ok>\
              <a href=guide.html>Guide</a>",
        ),
        "/stalled" => ("text/html", b"<img src=stall.png><img src=pattern.png>"),
        "/cancelled" => ("text/html", b"<img src=cancel.png><img src=pattern.png>"),
        "/broken" => ("text/html", b"<img src=protocol><img src=pattern.png>"),
        "/old/sheet" => return Some(redirect("/color.css")),
        "/cross-origin" => return Some(redirect("https://other.test/color.html")),
        "/query-redirect" => return Some(redirect("/color.html?private")),
        "/status" => {
            return Some(b"HTTP/1.1 503 Unavailable\r\nContent-Length: 0\r\n\r\n".to_vec());
        }
        "/protocol" => return Some(b"invalid status\r\n\r\n".to_vec()),
        "/csp" => {
            return Some(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\
                Content-Security-Policy: default-src 'none'\r\nContent-Length: 1\r\n\r\nx".to_vec());
        }
        "/policy" => {
            return Some(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nSet-Cookie: x=y\r\nContent-Length: 0\r\n\r\n".to_vec());
        }
        "/color.html" => (
            "text/html",
            include_bytes!("../../../../tests/fixtures/color.html"),
        ),
        "/color.css" => (
            "text/css",
            include_bytes!("../../../../tests/fixtures/color.css"),
        ),
        "/pattern.png" => (
            "image/png",
            include_bytes!("../../../../tests/fixtures/pattern.png"),
        ),
        "/pattern.gif" => (
            "image/gif",
            include_bytes!("../../../../tests/fixtures/pattern.gif"),
        ),
        "/pattern.jpg" => (
            "image/jpeg",
            include_bytes!("../../../../tests/fixtures/pattern.jpg"),
        ),
        "/absent.png" | "/cancel.png" | "/stall.png" | "/wrong-cert" | "/transport" => {
            return Some(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n".to_vec());
        }
        _ => return None,
    };
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {media}\r\nContent-Length: {}\r\n\r\n",
        bytes.len()
    )
    .into_bytes();
    response.extend_from_slice(bytes);
    Some(response)
}

pub(super) fn redirect(destination: &str) -> Vec<u8> {
    format!("HTTP/1.1 302 Found\r\nLocation: {destination}\r\nContent-Length: 0\r\n\r\n")
        .into_bytes()
}

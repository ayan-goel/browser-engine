//! Pages exactly at a ceiling of wire 3 and one step past it.
use super::site::{Act, LOGO, PAGE, SHEET, Step, page, part};
use resources::Subresource::{Image, Style};
use resources::page::{HTML, PACKET, SHEET as CSS};

/// The first image is one byte too large on its own. The second still loads.
const BROAD: &[u8] =
    b"<title>Broad</title><p>One picture is too large<img src=broad.png><img src=logo.png>";
/// The first image fills the document's total. The second has no room left.
const BRIM: &[u8] =
    b"<title>Brim</title><p>No room for another<img src=half.png><img src=brim.png><img src=logo.png>";
/// One response holds at most this much, so a full page needs two.
const HALF: usize = 8 << 20;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Fetches that one document may ask for.
const PARTS: usize = 128;

fn crowd(target: &'static str, count: usize, fetched: usize) -> Vec<Step> {
    let mut html = String::from("<title>Crowd</title><p>Many small pictures");
    let mut steps = Vec::new();
    for n in 0..count {
        html += &format!("<img src={n}.png>");
        if n < fetched {
            // The child serves one document and ends with it.
            let target: &'static str = format!("/{n}.png").leak();
            steps.push(part(target, Image, Act::Png(LOGO)));
        }
    }
    steps.insert(0, page(target, Act::Html(html.leak().as_bytes())));
    steps
}

pub fn plan(first: &str) -> Option<Vec<Step>> {
    use Act::*;
    let logo = part("/logo.png", Image, Png(LOGO));
    Some(match first {
        "/full" => vec![
            page("/full", Padded("text/html", PAGE, HTML)),
            part("/style.css", Style, Padded("text/css", SHEET, CSS)),
            logo,
        ],
        "/broad" => vec![
            page("/broad", Html(BROAD)),
            part("/broad.png", Image, Padded("image/png", b"", PACKET + 1)),
            logo,
        ],
        "/brim" => vec![
            page("/brim", Html(BRIM)),
            part("/half.png", Image, Padded("image/png", PNG, HALF)),
            part(
                "/brim.png",
                Image,
                Padded("image/png", PNG, PACKET - HALF - BRIM.len()),
            ),
            logo,
        ],
        "/crowd" => crowd("/crowd", PARTS, PARTS),
        // The last picture is left out and never asked for.
        "/crush" => crowd("/crush", PARTS + 1, PARTS),
        _ => return None,
    })
}

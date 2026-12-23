use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn draw(mode: &str, text: &str, width: usize) -> (Scene, Result<Vec<u8>, PaintError>) {
    let page = format!(
        "<body style='margin:0;line-height:20px;white-space:{mode}'>\
         <a href=x style='background:blue;color:white'>{text}</a>"
    );
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let scene = layout(&doc, &styles, width as f64, &|s, f| painter.measure(s, f));
    let view = View {
        width,
        height: 160,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let images = Images::default();
    let frame = painter.render(&scene, &images, view);
    if frame.is_ok() {
        assert_eq!(
            painter
                .render_with_cancel(&scene, &images, view, || true)
                .unwrap_err(),
            PaintError::Cancelled
        );
    }
    (scene, frame)
}

#[test]
fn pinned_pixels_and_link_hits_match_literal_breaks() {
    for width in [32, 320] {
        // Each pinned regular space is 4 px. At 32 px the ninth blank
        // starts a new line. An adjacent tab must then reach the next stop.
        let explicit = if width == 32 {
            "        <br> \t<br>B<br><br>C"
        } else {
            "         \tB<br><br>C"
        };
        let expected = draw("pre", explicit, width);
        assert!(expected.1.is_ok());
        for mode in ["break-spaces", "wrap break-spaces", "break-spaces wrap"] {
            let actual = draw(mode, "         \tB\r\n\nC", width);
            assert_eq!(actual.0, expected.0, "{mode} at {width}");
            assert!(actual.1 == expected.1);
        }
        let expected = draw("nowrap", "AB CD<br><br>EF GH", width);
        assert!(expected.1.is_ok());
        for mode in ["preserve-breaks nowrap", "nowrap preserve-breaks"] {
            let actual = draw(mode, "  AB\t CD \r\n\n EF GH ", width);
            assert_eq!(actual.0, expected.0, "{mode} at {width}");
            assert!(actual.1 == expected.1);
        }
    }
}

#[test]
fn preserved_breaks_do_not_split_unbreakable_words_at_the_font_budget() {
    for mode in ["preserve-breaks nowrap", "break-spaces"] {
        for count in [4095, 4096, 4097] {
            let word = "x".repeat(count);
            let (scene, frame) = draw(mode, &format!("{word}\nA"), 80);
            assert_eq!(scene.runs.len(), 2);
            assert_eq!(scene.runs[0].text, word);
            if count == 4097 {
                assert_eq!(frame.err(), Some(PaintError::InvalidGeometry));
            } else {
                assert!(frame.unwrap().iter().any(|&b| b != 255));
            }
        }
    }
}

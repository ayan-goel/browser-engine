//! Frames drawn for a dense display, inside the ceilings of a plain frame.
use protocol::render::{self, Mode};
use protocol::{Error, Operation, PageFrame, PageRequest, PageScan, Phase, Scale, Window};

const LINKS: &[u8] = b"<title>Dense</title><style>body{margin:0;background:#eef}\
    a{display:block;height:20.5px;width:50%;background:#dde}</style><a href=one>One</a><a href=two>Two</a>\
    <p style='width:33.3px;height:10px;background:#a40'></p>";

fn id() -> Operation {
    Operation::new(1, 2, 3).unwrap()
}

fn request(html: &[u8], width: u16, height: u16, offset: u32) -> PageRequest {
    PageRequest {
        window: Window {
            width,
            height,
            offset,
        },
        style_blocks: 0,
        html: html.to_vec(),
        resources: Default::default(),
    }
}

fn scaled(request: &PageRequest, tenths: u8) -> PageFrame {
    let (mut packet, mut reply) = (vec![], vec![]);
    let scale = Scale::new(tenths).unwrap();
    request.write_scaled(&mut packet, id(), scale).unwrap();
    render::serve(Mode::PageScaled, id(), &packet[..], &mut reply).unwrap();
    assert!(reply.len() <= PageFrame::max_reply(request.window).unwrap());
    PageFrame::read(&reply[..], id(), request.window).unwrap()
}

fn plain(request: &PageRequest) -> PageFrame {
    let (mut packet, mut reply) = (vec![], vec![]);
    request.write(&mut packet, id()).unwrap();
    render::serve(Mode::Page, id(), &packet[..], &mut reply).unwrap();
    PageFrame::read(&reply[..], id(), request.window).unwrap()
}

#[test]
fn unit_scale_is_the_ordinary_frame() {
    let request = request(LINKS, 301, 90, 7);
    assert_eq!(scaled(&request, 10), plain(&request));
}

#[test]
fn a_dense_frame_keeps_the_layout_and_doubles_its_geometry() {
    let one = plain(&request(LINKS, 300, 120, 0));
    let two = scaled(&request(LINKS, 600, 240, 0), 20);
    assert_eq!(two.title, "Dense");
    assert!(two.content_height.abs_diff(one.content_height * 2) <= 1);
    // The second link starts at 20.5 CSS pixels, which is row 41 here.
    assert_eq!(two.hit_test(10, 40), Some("one"));
    assert_eq!(two.hit_test(10, 41), Some("two"));
    assert_eq!(
        (two.hit_test(299, 5), two.hit_test(300, 5)),
        (Some("one"), None)
    );
    // More detail, not the same pixels repeated.
    let row = |frame: &PageFrame, width: usize, x: usize, y: usize| {
        <[u8; 4]>::try_from(&frame.rgba[(y * width + x) * 4..][..4]).unwrap()
    };
    let repeated =
        (0..240).all(|y| (0..600).all(|x| row(&two, 600, x, y) == row(&one, 300, x / 2, y / 2)));
    assert!(!repeated);
    // Below the page both show its own background.
    assert_eq!(row(&two, 600, 599, 239), [0xee, 0xee, 255, 255]);
    assert_eq!(row(&one, 300, 299, 119), [0xee, 0xee, 255, 255]);
}

#[test]
fn dense_bands_join_as_one_painting() {
    for tenths in [5, 13, 15, 20, 45, 60] {
        let whole = scaled(&request(LINKS, 400, 200, 0), tenths);
        let mut rows = vec![];
        for offset in [0, 57, 121] {
            let height = [57, 64, 79][usize::from(offset > 0) + usize::from(offset > 57)];
            rows.extend(scaled(&request(LINKS, 400, height, offset), tenths).rgba);
        }
        assert!(rows == whole.rgba, "scale {tenths}");
    }
}

#[test]
fn scans_and_frames_agree_on_the_width_of_a_media_query() {
    let html = b"<style>body{margin:0;background:#0f0}img{display:none}\
        @media(max-width:512px){body{background:#00f}img{display:inline}}</style><img src=small.png>";
    for (frame, tenths) in [
        (1024, 20),
        (1025, 20),
        (1026, 20),
        (1331, 26),
        (768, 15),
        (770, 15),
    ] {
        let scale = Scale::new(tenths).unwrap();
        let columns = scale.columns(frame) as u16;
        let scan = PageScan {
            phase: Phase::Images,
            request: request(html, columns, 40, 0),
        };
        let (mut packet, mut reply) = (vec![], vec![]);
        scan.write(&mut packet, id()).unwrap();
        render::serve(Mode::PageImages, id(), &packet[..], &mut reply).unwrap();
        let names = PageScan::read_names(&reply[..], id(), Phase::Images).unwrap();
        let shown = scaled(&request(html, frame, 40, 0), tenths).rgba[..3] == [0, 0, 255];
        assert_eq!(names.names.len() == 1, shown, "{frame} at {tenths}");
        assert_eq!(shown, columns <= 512);
    }
}

#[test]
fn scale_moves_no_ceiling_and_has_its_own_tag() {
    for tenths in [0, 4, 61, 255] {
        assert!(Scale::new(tenths).is_none());
    }
    let two = Scale::new(20).unwrap();
    for (width, height) in [(2049, 1), (1, 2049), (0, 1)] {
        let request = request(b"x", width, height, 0);
        assert!(request.write_scaled(&mut vec![], id(), two).is_err());
    }
    let request = request(b"x", 20, 20, 0);
    let (mut dense, mut plain) = (vec![], vec![]);
    request.write_scaled(&mut dense, id(), two).unwrap();
    request.write(&mut plain, id()).unwrap();
    assert_eq!((dense[3], dense[32]), (9, 20));
    assert_eq!(dense[33..], plain[32..]);
    let (read, scale) = PageRequest::read_scaled(&dense[..], id()).unwrap();
    assert_eq!((read, scale), (request, two));
    // Neither side can be handed the other kind.
    let mut output = vec![];
    for (mode, packet) in [(Mode::Page, &dense), (Mode::PageScaled, &plain)] {
        let refused = render::serve(mode, id(), &packet[..], &mut output);
        assert_eq!(refused, Err(Error::Unauthorized));
    }
    for tenths in [0, 4, 61, 255] {
        dense[32] = tenths;
        let refused = render::serve(Mode::PageScaled, id(), &dense[..], &mut output);
        assert_eq!(refused, Err(Error::Limit));
    }
    dense.pop();
    assert!(render::serve(Mode::PageScaled, id(), &dense[..], &mut output).is_err());
    assert!(output.is_empty());
}

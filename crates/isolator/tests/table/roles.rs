use super::*;
use protocol::Resource;

fn window() -> Window {
    Window {
        width: 160,
        height: 96,
        offset: 0,
    }
}

fn draw(request: PageRequest) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let data = compare(Mode::Page, 8, &bytes);
    PageFrame::read(&data[..], id, window()).unwrap()
}

#[test]
fn moved_caption_column_and_image_follow_policy() {
    let html =
        b"<style>body{margin:0;line-height:20px}k{display:table-column;width:40px;background:blue}\
        j{display:table-column-group}a{display:run-in table}t{display:table-caption;height:20px}\
        c{display:table-cell;height:24px;width:20px}div{padding-left:12px}</style>\
        <a href=x><j><k style='background:red'><img src=ignored></k><img src=other></j>\
        <c></c><c></c><t><img src=icon width=20 height=20></t></a><div>Y</div>";
    for bits in 0..4 {
        let mut request = PageRequest {
            window: window(),
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let scan = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        let phase = Phase::Images;
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, scan)
        .unwrap();
        let data = compare(Mode::PageImages, 7, &bytes);
        let names = PageScan::read_names(&data[..], scan, phase).unwrap().names;
        let active = bits & 1 == 0;
        let expected = if active {
            &["icon"][..]
        } else {
            &["ignored", "other", "icon"][..]
        };
        assert_eq!(names, expected);
        request.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../../tests/fixtures/pattern.png").to_vec()),
        );
        let frame = draw(request);
        assert!(frame.rgba.chunks_exact(4).any(|p| p == [239, 106, 68, 255]));
        assert_eq!(frame.hit_test(12, 9), Some("x"));
        assert_eq!(frame.hit_test(71, 43), active.then_some("x"));
        assert_eq!(frame.hit_test(72, 43), None);
        assert_eq!(frame.hit_test(71, 44), None);
        let color = match bits {
            0 => [255, 0, 0, 255],
            2 => [0, 0, 255, 255],
            _ => [255; 4],
        };
        let pixel = 4 * (40 * 160 + 51);
        assert_eq!(&frame.rgba[pixel..][..4], color);
    }
}

#[test]
fn repeated_inline_tables_use_one_grid_per_depth() {
    let render = |depth: usize| {
        let html = format!(
            "<style>body{{margin:0;line-height:20px}}s{{display:inline-table}}k{{display:table-column;width:40px}}a{{display:table-cell;height:28px}}</style>{}<k></k><a href=go>X</a>",
            "<s>".repeat(depth)
        );
        draw(PageRequest {
            window: window(),
            style_blocks: 0,
            html: html.into_bytes(),
            resources: Default::default(),
        })
    };
    let reference = render(1);
    let deep = render(253);
    assert_eq!(deep.content_height, 28);
    assert!(reference.rgba == deep.rgba);
    assert_eq!(deep.hit_test(39, 27), Some("go"));
    assert_eq!(deep.hit_test(40, 27), None);
    assert_eq!(deep.hit_test(39, 28), None);
}

#[test]
fn wrapped_inline_table_has_the_same_link_on_both_wires() {
    use protocol::{RasterFrame, RasterRequest};
    let window = window();
    let request = PageRequest {
        window,
        style_blocks: 0,
        html: b"<body style='margin:0;line-height:20px'><img width=120 height=20>\
            <a href=go style='display:inline-table'><k style='display:table-column;width:48px'></k>\
            <c style='display:table-cell;height:26px;background:blue'>X</c></a>"
            .to_vec(),
        resources: Default::default(),
    };
    let page = draw(request.clone());
    let id = Operation::new(1, 1, 2).unwrap();
    let mut bytes = Vec::new();
    RasterRequest {
        width: window.width,
        height: window.height,
        html: request.html,
        resources: request.resources,
    }
    .write(&mut bytes, id)
    .unwrap();
    let data = compare(Mode::Raster, 2, &bytes);
    let raster = RasterFrame::read(&data[..], id, window.width, window.height).unwrap();
    assert!(page.rgba == raster.rgba);
    for (x, y, expected) in [
        (0, 19, None),
        (0, 20, Some("go")),
        (47, 45, Some("go")),
        (48, 45, None),
        (0, 46, None),
    ] {
        assert_eq!(page.hit_test(x, y), expected);
        assert_eq!(raster.hit_test(x, y), expected);
    }
}

use super::{Drawing, paint::Window};

/// Paint at one pixel per unit over white and return the rows as letters:
/// `.` for paper, `#` for solid ink and `+` for anything between.
fn picture(markup: &str, width: usize, height: usize) -> Vec<String> {
    pixels(markup, width, height)
        .chunks(width)
        .map(|row| {
            row.iter()
                .map(|p| match p {
                    [255, 255, 255] => '.',
                    [0, 0, 0] => '#',
                    _ => '+',
                })
                .collect()
        })
        .collect()
}

fn pixels(markup: &str, width: usize, height: usize) -> Vec<[u8; 3]> {
    let drawing = Drawing::file(markup.as_bytes()).unwrap();
    let mut out = vec![[255; 3]; width * height];
    let window = Window {
        columns: 0..width,
        rows: 0..height,
    };
    let size = (width as f64, height as f64);
    drawing.paint((0., 0.), size, &window, None, |x, y, [r, g, b, a]| {
        let pixel = &mut out[y * width + x];
        for (dst, src) in pixel.iter_mut().zip([r, g, b]) {
            let (s, d, a) = (u32::from(src), u32::from(*dst), u32::from(a));
            *dst = ((s * a + d * (255 - a) + 127) / 255) as u8;
        }
    });
    out
}

#[test]
fn shapes_rules_and_reuse_cover_the_expected_pixels() {
    let square = ["......", ".####.", ".####.", ".####.", ".####.", "......"];
    for body in [
        "<path d='M1 1h4v4H1z'/>",
        "<path d='m1,1 4,0 0,4-4,0'/>",
        "<rect x=1 y=1 width=4 height=4 />",
        "<polygon points='1,1 5,1 5,5 1,5'/>",
        "<path fill=none stroke=black stroke-width=4 d='M1 3h4'/>",
        "<g transform='translate(1 1) scale(2)'><rect width=2 height=2 /></g>",
        "<defs><path id=a d='M0 0h4v4h-4z'/></defs><use href=#a x=1 y=1 />",
        "<symbol id=s viewBox='0 0 2 2'><rect width=2 height=2 /></symbol>\
         <use xlink:href=#s x=1 y=1 width=4 height=4 />",
        "<style>.k{fill:#000}rect{fill:red}</style><rect class=k x=1 y=1 width=4 height=4 />",
        "<clipPath id=c><rect x=1 y=1 width=4 height=4 /></clipPath>\
         <rect width=6 height=6 clip-path='url(#c)'/>",
        "<rect width=6 height=6 fill=none /><path d='M1 1h4v4h-4zM9 9h1v1z'/>",
    ] {
        let markup = format!("<?xml version='1.0'?><svg viewBox='0 0 6 6'>{body}</svg>");
        assert_eq!(picture(&markup, 6, 6), square, "{body}");
    }
}

#[test]
fn fill_rules_differ_only_where_outlines_overlap_the_same_way() {
    let ring = |rule: &str| {
        let markup = format!(
            "<svg viewBox='0 0 4 4'><path fill-rule={rule} d='M0 0h4v4h-4zM1 1h2v2h-2z'/></svg>"
        );
        picture(&markup, 4, 4)
    };
    assert_eq!(ring("nonzero"), ["####"; 4]);
    assert_eq!(ring("evenodd"), ["####", "#..#", "#..#", "####"]);
}

#[test]
fn a_view_keeps_its_shape_and_centers_in_a_wider_box() {
    let markup = "<svg viewBox='0 0 2 2'><rect width=2 height=2 /></svg>";
    assert_eq!(picture(markup, 6, 2), ["..##..", "..##.."]);
    let stretched = markup.replace("viewBox", "preserveAspectRatio=none viewBox");
    assert_eq!(picture(&stretched, 6, 2), ["######", "######"]);
}

#[test]
fn gradients_run_across_the_shape_and_borrow_their_stops() {
    let markup = "<svg viewBox='0 0 4 1'>
        <linearGradient id=a><stop offset=0 stop-color=#000 /><stop offset=100% stop-color=#fff />
        </linearGradient><linearGradient id=b xlink:href=#a gradientUnits=userSpaceOnUse
        x1=0 x2=4 /><rect width=4 height=1 fill='url(#b)'/></svg>";
    let row = pixels(markup, 4, 1);
    let grays: Vec<_> = row.iter().map(|p| p[0]).collect();
    assert_eq!(grays, [32, 96, 159, 223]);
    let missing = "<svg viewBox='0 0 1 1'><rect width=1 height=1 fill='url(#x) red'/></svg>";
    assert_eq!(pixels(missing, 1, 1), [[255, 0, 0]]);
}

#[test]
fn hostile_drawings_end_without_a_picture_or_a_panic() {
    let deep = format!("<svg viewBox='0 0 1 1'>{}</svg>", "<g>".repeat(200));
    for markup in [
        "<svg viewBox='0 0 1 1'><g id=a><use href=#a /></g></svg>",
        "<svg viewBox='0 0 0 0'><rect width=1 height=1 /></svg>",
        "<svg viewBox='0 0 1e300 1e300'><circle r=1e300 /></svg>",
        "<svg viewBox='0 0 1 1'><path stroke=red d='M0 0A1 1 0 1 1 1e-300 0L1e308 1e308'/></svg>",
        "<svg viewBox='0 0 9 9'><path stroke=red stroke-dasharray='1e-9' d='M0 0h9'/></svg>",
        "<svg width=1 height=1><path d='M0 0L nan 3'/><path d='x'/><path/></svg>",
        &deep,
    ] {
        pixels(markup, 3, 3);
    }
    assert!(Drawing::file(b"not a drawing").is_none());
}

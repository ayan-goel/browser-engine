use engine::image::Images;
use engine::paint::{Painter, View};
use engine::{css, html, styled};

/// Paint a script-free document in the host. It shares no state or VM with
/// the worker, so matching bytes show that the expected DOM was painted.
pub fn frame(source: &str) -> Vec<u8> {
    let document = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&document, &|_| None);
    let mut painter = Painter::new().unwrap();
    let scene = styled::layout(&document, &styles, 320., &|text, font| {
        painter.measure(text, font)
    });
    let view = View {
        width: 320,
        height: 100,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    painter.render(&scene, &Images::default(), view).unwrap()
}

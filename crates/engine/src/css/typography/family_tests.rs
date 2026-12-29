use crate::css::tests::style;

#[test]
fn generic_sans_and_common_sans_families_use_the_same_pinned_faces() {
    use crate::layout::Typeface;
    for family in [
        "sans-serif",
        "Arial",
        "Helvetica",
        "Verdana",
        "Geneva",
        "system-ui",
        "ui-sans-serif",
        "'Liberation Sans'",
    ] {
        let html = format!(
            "<style>p{{font:italic bold 10pt Missing,{family},serif}}</style><p><span id=x>abc</span></p>"
        );
        let font = style(&html, "x").font;
        assert_eq!(font.face, Typeface::Sans, "{family}");
        assert!(font.bold && font.italic);
        assert!((font.size - 40. / 3.).abs() < 1e-9);
    }
    assert_eq!(
        style("<p id=x style='font-family:Georgia,Arial'>", "x")
            .font
            .face,
        Typeface::Serif
    );
}

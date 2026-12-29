use super::*;

#[test]
fn measures_the_pinned_face_in_fractional_pixels() {
    let font = Font::bundled().unwrap();
    // The fixture's hhea, hmtx and kern tables give exact multiples of 1/128 px here.
    let metrics = font.metrics(16.).unwrap();
    assert_eq!(metrics.ascent, 1825. / 128.);
    assert_eq!(metrics.descent, 443. / 128.);
    assert_eq!(metrics.line_gap, 87. / 128.);
    let run = font.shape("AV", 16.).unwrap();
    assert_eq!(run.glyphs[0].id, 36);
    assert_eq!(run.glyphs[1].x, (1479. - 264.) / 128.);
    assert_eq!(run.advance, (2. * 1479. - 264.) / 128.);
    assert_eq!(font.measure("AV", 16.), Ok(run.advance));
    assert_eq!(font.measure("", 16.), Ok(0.));
    assert_eq!(font.measure(" ", 16.), Ok(4.));
}

#[test]
fn preserves_source_offsets_across_marks_and_fallback() {
    let font = Font::bundled().unwrap();
    let run = font.shape("ée\u{301}q\u{302}😀", 19.).unwrap();
    let glyphs = &run.glyphs;
    assert_eq!(
        glyphs.iter().map(|g| g.cluster).collect::<Vec<_>>(),
        [0, 2, 5, 5, 8]
    );
    assert_eq!(glyphs[0].id, 171);
    assert_eq!(glyphs[1].id, 171);
    assert_eq!(glyphs[4].id, font.shape("□", 19.).unwrap().glyphs[0].id);
    assert_ne!(glyphs[4].id, 0);
    assert_eq!(font.measure("q", 19.), font.measure("q\u{302}", 19.));
}

#[test]
fn rejects_bad_directory_offsets_and_invalid_metrics() {
    for len in [0, 1, 10, 300, 317, 1024, 16384, 337684] {
        assert!(Font::parse(&SERIF[..len]).is_err());
    }
    let mut data = SERIF.to_vec();
    data[316 + 18..316 + 20].fill(0);
    assert!(matches!(Font::parse(&data), Err(FontError::Malformed)));
    data.copy_from_slice(SERIF);
    data[12 + 8..12 + 12].fill(255);
    assert!(matches!(Font::parse(&data), Err(FontError::Malformed)));
}

#[test]
fn refuses_oversize_faces_runs_and_invalid_scales() {
    let mut data = SERIF.to_vec();
    for size in [8 * 1024 * 1024 - 1, 8 * 1024 * 1024] {
        data.resize(size, 0);
        Font::parse(&data).unwrap();
    }
    data.push(0);
    assert!(matches!(Font::parse(&data), Err(FontError::Limit)));
    let font = Font::bundled().unwrap();
    for size in [0., -1., f64::NAN, f64::INFINITY, 513.] {
        assert_eq!(font.measure("a", size), Err(FontError::InvalidSize));
    }
    for n in [4095, 4096] {
        assert!(font.measure(&"é".repeat(n), 512.).is_ok());
    }
    assert_eq!(font.measure(&"é".repeat(4097), 511.), Err(FontError::Limit));
}

#[test]
fn prefers_full_unicode_and_rejects_overflowing_group_ids() {
    let mut data = vec![
        0, 0, 0, 2, 0, 3, 0, 1, 0, 0, 0, 48, 0, 3, 0, 10, 0, 0, 0, 20, 0, 12, 0, 0,
    ];
    for n in [28u32, 0, 1, 0x1f600, 0x1f602, 17] {
        data.extend(n.to_be_bytes());
    }
    data.extend([0, 4]);
    let map = Cmap::new(&data).unwrap();
    assert_eq!(map.lookup('😁'), Ok(18));
    assert_eq!(map.lookup('A'), Ok(0));
    data[44..48].fill(255);
    assert_eq!(
        Cmap::new(&data).unwrap().lookup('😁'),
        Err(FontError::Malformed)
    );
    data.truncate(47);
    assert!(Cmap::new(&data).is_err());
}

#[test]
fn handles_indirect_format_four_and_missing_entries() {
    let words: [u16; 21] = [
        0, 1, 3, 1, 0, 12, 4, 30, 0, 2, 2, 0, 0, 67, 0, 65, 5, 2, 1, 0, 3,
    ];
    let mut data: Vec<_> = words.into_iter().flat_map(u16::to_be_bytes).collect();
    let map = Cmap::new(&data).unwrap();
    assert_eq!(map.lookup('A'), Ok(6));
    assert_eq!(map.lookup('B'), Ok(0));
    assert_eq!(map.lookup('C'), Ok(8));
    data[34] = 255;
    assert_eq!(
        Cmap::new(&data).unwrap().lookup('A'),
        Err(FontError::Malformed)
    );
}

#[test]
fn short_metrics_reuse_the_last_full_advance() {
    let mut data = SERIF.to_vec();
    // Set numberOfHMetrics to one. Glyph zero advances 1593 design units.
    data[372 + 34..372 + 36].copy_from_slice(&1u16.to_be_bytes());
    assert_eq!(
        Font::parse(&data).unwrap().measure("A", 16.),
        Ok(1593. / 128.)
    );
}

#[test]
fn every_way_to_measure_a_line_agrees() {
    let texts = [
        "A café — déjà vu, ÄV xy. Καφές",
        "AVATAR To. We Yo, P.A. 'Tis fly",
        "na\u{ef}ve e\u{301}a\u{302} \u{301}x e\u{301}",
        "tab\tand\u{a0}\u{2603}\u{2014}",
    ];
    let mono = include_bytes!("fixture/LiberationMono-Regular.ttf");
    for font in [Font::bundled().unwrap(), Font::parse(mono).unwrap()] {
        for text in texts {
            // Shaping always uses the general lookup and never the tables.
            let whole = font.shape(text, 13.7).unwrap().advance;
            assert_eq!(font.measure(text, 13.7), Ok(whole));
        }
        for left in ' '..='~' {
            let pairs: String = (' '..='~').flat_map(|right| [left, right]).collect();
            let advance = font.shape(&pairs, 13.7).unwrap().advance;
            assert_eq!(font.measure(&pairs, 13.7), Ok(advance));
        }
        assert_eq!(font.measure(&"A".repeat(4097), 16.), Err(FontError::Limit));
    }
}

#[test]
fn standalone_table_misses_preserve_the_boundary_kern_and_full_fallback() {
    let font = Font::bundled().unwrap();
    // U+001F, DEL and multibyte leads all miss the printable table. A late
    // mark may still recompose the last printable base, even at the limit.
    for head in ["", "AV", &"A".repeat(4095)] {
        for suffix in ["é", "éA", "\u{7f}", "\u{1f}", "\u{301}", "😀", "éAV"] {
            let text = format!("{head}{suffix}");
            assert_eq!(
                font.measure(&text, 13.7),
                font.shape(&text, 13.7).map(|run| run.advance)
            );
        }
    }
}

#[test]
fn only_measured_faces_build_the_ascii_table() {
    let font = Font::bundled().unwrap();
    let idle = Font::bundled().unwrap();
    let expected = font.shape("AV To", 14.).unwrap().advance;
    assert!(font.ascii.get().is_none());
    assert_eq!(font.measure("AV To", 14.), Ok(expected));
    let original = font.ascii.get().unwrap();
    assert_eq!(font.measure("AV To", 14.), Ok(expected));
    assert!(std::ptr::eq(original, font.ascii.get().unwrap()));
    assert!(idle.ascii.get().is_none());
}

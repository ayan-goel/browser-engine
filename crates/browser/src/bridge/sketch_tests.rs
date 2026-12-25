use super::sketch::*;
use super::*;

fn picture(sketch: *mut Sketch) -> (Picture, Vec<u8>) {
    let mut out = std::mem::MaybeUninit::uninit();
    // SAFETY: The test owns the sketch and copies its pixels before the free.
    unsafe {
        assert!(sketch_picture(sketch, out.as_mut_ptr()));
        let out = out.assume_init();
        let pixels = std::slice::from_raw_parts(out.pixels, out.width * out.height * 4);
        let copy = pixels.to_vec();
        (out, copy)
    }
}

#[test]
fn a_miniature_shows_the_whole_page_without_disturbing_the_reader() {
    let reader = reader_new();
    // SAFETY: Every handle has one owner and is released once. The worker
    // thread is joined before its sketch is read.
    unsafe {
        let frame = reader_event(reader, c"resize".as_ptr(), 904., 737.);
        let generation = (*frame).generation;
        let before = {
            let pixels = reader_pixels(reader, generation, 904, 737, 1.);
            std::slice::from_raw_parts(pixels, 904 * 737 * 4).to_vec()
        };
        let counts = (*reader).reader.fixture_counts();
        let sketch = reader_sketch(reader, generation, 232, 960, 0.) as usize;
        assert_ne!(sketch, 0);
        // The tab scrolls and closes while its picture is still painting.
        let moved = reader_event(reader, c"scroll".as_ptr(), 90., 0.);
        std::thread::spawn(move || sketch_paint(sketch as *mut Sketch))
            .join()
            .unwrap();
        assert_eq!((*reader).reader.fixture_counts(), counts);
        let sketch = sketch as *mut Sketch;
        let (out, pixels) = picture(sketch);
        assert_eq!((out.page_width, out.top), (904., 0.));
        let scene = (*reader).reader.snapshot().scene;
        assert_eq!(out.page_height, scene.height);
        let scale = 232. / 904.;
        assert_eq!(out.height, (out.page_height * scale).ceil() as usize);
        // Text appears at the scaled position of the page's own heading.
        let ink = |row: usize| {
            let line = &pixels[row * 232 * 4..(row + 1) * 232 * 4];
            line.iter().step_by(4).any(|&red| red < 128)
        };
        let heading = scene.runs[1].y;
        let rows = (heading * scale) as usize..;
        assert!(rows.take(12).any(ink));
        assert!(!(0..(40. * scale) as usize).any(ink));
        sketch_free(sketch);
        reader_release(moved);
        let back = reader_event(reader, c"scroll".as_ptr(), -90., 0.);
        let after = reader_pixels(reader, (*back).generation, 904, 737, 1.);
        assert_eq!(before, std::slice::from_raw_parts(after, before.len()));
        reader_release(back);
        reader_release(frame);
        reader_free(reader);
    }
}

#[test]
fn a_band_matches_the_same_rows_of_the_whole_picture() {
    let reader = reader_new();
    // SAFETY: Calls are synchronous and each sketch is freed once.
    unsafe {
        let frame = reader_event(reader, c"resize".as_ptr(), 464., 700.);
        let now = (*frame).generation;
        let paint = |height, top| {
            let sketch = reader_sketch(reader, now, 232, height, top);
            sketch_paint(sketch);
            let (out, pixels) = picture(sketch);
            sketch_free(sketch);
            (out, pixels)
        };
        let (whole, all) = paint(960, 0.);
        let (band, rows) = paint(300, 400.);
        assert_eq!((band.top, band.height), (400., 300));
        assert_eq!(whole.page_height, band.page_height);
        assert_eq!(rows, all[200 * 232 * 4..500 * 232 * 4]);
        // The last band ends with the page and never repeats a blank tail.
        let (last, _) = paint(300, whole.page_height - 20.);
        assert_eq!(last.height, 10);
        reader_release(frame);
        reader_free(reader);
    }
}

#[test]
fn stale_oversized_and_unknown_requests_get_nothing() {
    let reader = reader_new();
    // SAFETY: Null handles and refused requests are explicit cases.
    unsafe {
        // A page that was never measured has no layout to copy.
        assert!(reader_sketch(reader, 0, 232, 960, 0.).is_null());
        let frame = reader_event(reader, c"resize".as_ptr(), 640., 400.);
        let now = (*frame).generation;
        assert!(reader_sketch(ptr::null(), now, 232, 960, 0.).is_null());
        assert!(reader_sketch(reader, now - 1, 232, 960, 0.).is_null());
        for (width, height, top) in [
            (0, 960, 0.),
            (232, 0, 0.),
            (1024, 1025, 0.),
            (usize::MAX, 2, 0.),
            (232, 960, -1.),
            (232, 960, f64::NAN),
        ] {
            assert!(reader_sketch(reader, now, width, height, top).is_null());
        }
        for page in [0, 4, u32::MAX] {
            assert!(sketch_bundled(page, 600., 528, 900).is_null());
        }
        for width in [0., 199., 2001., f64::INFINITY] {
            assert!(sketch_bundled(1, width, 528, 900).is_null());
        }
        let sketch = reader_sketch(reader, now, 232, 960, 0.);
        let mut out = std::mem::MaybeUninit::uninit();
        assert!(!sketch_picture(sketch, out.as_mut_ptr()));
        assert_eq!(sketch_place(sketch, 40.).characters, 0);
        // A repeated call keeps the finished picture.
        sketch_paint(sketch);
        sketch_paint(sketch);
        assert!(sketch_picture(sketch, out.as_mut_ptr()));
        sketch_free(sketch);
        sketch_paint(ptr::null_mut());
        sketch_free(ptr::null_mut());
        reader_release(frame);
        reader_free(reader);
    }
}

#[test]
fn bundled_pages_give_one_place_at_any_width() {
    let places: Vec<_> = [600., 904.]
        .map(|width| {
            let sketch = sketch_bundled(2, width, 528, 1900);
            // SAFETY: This test is the only owner of the sketch.
            unsafe {
                sketch_paint(sketch);
                let (out, _) = picture(sketch);
                let end = sketch_place(sketch, out.page_height);
                // Search for the row where the same paragraph begins.
                let row = (0..out.page_height as usize)
                    .find(|&y| sketch_place(sketch, y as f64).characters > 170)
                    .unwrap() as f64;
                let mark = sketch_place(sketch, row - 5.).row;
                sketch_free(sketch);
                (out.page_height, end.characters, row, mark)
            }
        })
        .into();
    let (narrow, wide) = (&places[0], &places[1]);
    assert!(narrow.0 > wide.0);
    assert_eq!(narrow.1, wide.1);
    assert!(narrow.2 > wide.2);
    for place in places {
        // A mark inside a line moves below it, and by less than one line.
        assert!(place.3 >= place.2 && place.3 < place.2 + 10.);
    }
}

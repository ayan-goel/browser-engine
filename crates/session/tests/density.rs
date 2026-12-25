//! Frames for a dense display, and the one step down when they do not fit.
mod support;
use protocol::Phase;
use session::{Band, Counter, Effect, Event, Painted, Reason, Scale, Tab, View, Viewport};
use support::{painted, received, size};

/// A page 40 CSS pixels tall at any density.
fn frame(band: Band) -> Painted {
    let tenths = u32::from(band.viewport.scale().tenths());
    Painted {
        content_height: 40 * tenths / 10,
        ..painted(band)
    }
}

fn dense(width: u16, height: u16, tenths: u8) -> Viewport {
    Viewport::scaled(width, height, Scale::new(tenths).unwrap()).unwrap()
}

struct Page {
    tab: Tab,
    /// Whether a frame drawn at more than one pixel per CSS pixel fits.
    fits: bool,
    rasters: Vec<Band>,
    scans: Vec<(u16, u16)>,
    view: View,
    held: Vec<Band>,
    failed: Option<Reason>,
    document: u64,
}

impl Page {
    fn new(viewport: Viewport, fits: bool) -> Self {
        Self {
            tab: Tab::new(1, viewport, Counter::default(), Counter::default()).unwrap(),
            fits,
            rasters: vec![],
            scans: vec![],
            view: View {
                scroll: 0,
                height: 0,
            },
            held: vec![],
            failed: None,
            document: 0,
        }
    }

    /// Send one event and answer everything it causes.
    fn send(&mut self, event: Event) {
        let mut effects = self.tab.handle(event);
        while !effects.is_empty() {
            for effect in std::mem::take(&mut effects) {
                let answer = match effect {
                    Effect::Open { ticket, url } => Event::Broker {
                        ticket,
                        result: Ok(received(
                            url.document_key(),
                            resources::MediaType::Html,
                            b"<p>x",
                        )),
                    },
                    Effect::Scan {
                        ticket,
                        phase: Phase::Sheets | Phase::Images,
                        packet,
                    } => {
                        let window = packet.request().window;
                        self.scans.push((window.width, window.height));
                        Event::Scanned {
                            ticket,
                            result: Ok(protocol::References { names: vec![] }),
                        }
                    }
                    Effect::Raster { ticket, band, .. } => {
                        self.rasters.push(band);
                        let one = band.viewport.scale() <= Scale::ONE;
                        Event::Painted {
                            ticket,
                            result: (self.fits || one)
                                .then(|| frame(band))
                                .ok_or(Reason::Renderer),
                        }
                    }
                    Effect::Commit {
                        document,
                        view,
                        frame,
                        ..
                    } => {
                        (self.document, self.view, self.held) = (document, view, vec![frame.band]);
                        continue;
                    }
                    Effect::Show { view, frame, .. } => {
                        self.view = view;
                        self.held.push(frame.band);
                        continue;
                    }
                    Effect::Move { view, .. } => {
                        self.view = view;
                        continue;
                    }
                    Effect::Fail { reason, .. } => {
                        self.failed = Some(reason);
                        continue;
                    }
                    _ => continue,
                };
                effects.extend(self.tab.handle(answer));
            }
        }
    }

    fn go(&mut self, path: &str) {
        self.send(Event::Navigate {
            address: format!("https://fixture.test{path}"),
        });
    }

    fn scroll(&mut self, offset: u32) {
        let document = self.document;
        self.send(Event::Scroll { document, offset });
    }
}

#[test]
fn scans_carry_css_pixels_and_frames_carry_the_display_s() {
    let mut page = Page::new(dense(40, 20, 20), true);
    page.go("/a");
    assert_eq!(page.scans, [(20, 10), (20, 10)]);
    assert_eq!(page.rasters[0].viewport, dense(40, 20, 20));
    assert_eq!((page.view.scroll, page.view.height), (0, 80));
    page.scroll(u32::MAX);
    assert_eq!(page.held.last().unwrap().offset, 60);
    assert_eq!(page.failed, None);
}

#[test]
fn the_place_and_the_history_survive_a_move_between_displays() {
    let mut page = Page::new(dense(40, 20, 20), true);
    page.go("/a");
    page.scroll(30);
    page.go("/b");
    page.scroll(10);
    // The same window on a display with single pixels.
    page.send(Event::Resize(size((20, 10))));
    assert_eq!((page.view.scroll, page.view.height), (5, 40));
    page.send(Event::Back);
    assert_eq!((page.view.scroll, page.view.height), (15, 40));
    page.send(Event::Resize(dense(40, 20, 20)));
    assert_eq!(page.view.scroll, 30);
    page.send(Event::Forward);
    assert_eq!((page.view.scroll, page.view.height), (10, 80));
}

#[test]
fn a_page_that_does_not_fit_is_lowered_once_and_stays_there() {
    let mut page = Page::new(dense(40, 20, 20), false);
    page.go("/a");
    let sizes = |page: &Page| -> Vec<_> {
        let bands = page.rasters.iter();
        bands
            .map(|b| (b.viewport.width(), b.viewport.scale().tenths()))
            .collect()
    };
    assert_eq!(sizes(&page), [(40, 20), (20, 10)]);
    // The caller keeps its own units and sees the narrower frame.
    assert_eq!((page.view.height, page.held[0].viewport.width()), (80, 20));
    page.scroll(30);
    assert_eq!(page.view.scroll, 30);
    assert_eq!(page.held.last().unwrap().offset, 20);
    page.send(Event::Resize(dense(60, 20, 20)));
    page.send(Event::Resize(dense(40, 20, 20)));
    // No second dense attempt for this page, but the next one gets its own.
    assert!(
        page.rasters[1..]
            .iter()
            .all(|b| b.viewport.scale() == Scale::ONE)
    );
    let before = page.rasters.len();
    page.go("/b");
    assert_eq!(sizes(&page)[before..], [(40, 20), (20, 10)]);
    assert_eq!(page.failed, None);
}

#[test]
fn a_plain_frame_that_fails_is_not_tried_again() {
    for (viewport, tries) in [
        (size((20, 10)), 1),
        (dense(40, 20, 20), 2),
        (dense(10, 5, 5), 1),
    ] {
        let mut tab = Tab::new(1, viewport, Counter::default(), Counter::default()).unwrap();
        let mut effects = tab.handle(Event::Navigate {
            address: "https://fixture.test/a".into(),
        });
        let (mut rasters, mut failed) = (0, 0);
        while let Some(effect) = effects.pop() {
            let answer = match effect {
                Effect::Open { ticket, url } => Event::Broker {
                    ticket,
                    result: Ok(received(url.as_str(), resources::MediaType::Html, b"x")),
                },
                Effect::Scan { ticket, .. } => Event::Scanned {
                    ticket,
                    result: Ok(protocol::References { names: vec![] }),
                },
                Effect::Raster { ticket, .. } => {
                    rasters += 1;
                    Event::Painted {
                        ticket,
                        result: Err(Reason::Renderer),
                    }
                }
                Effect::Fail { reason, .. } => {
                    assert_eq!(reason, Reason::Renderer);
                    failed += 1;
                    continue;
                }
                _ => continue,
            };
            effects.extend(tab.handle(answer));
        }
        assert_eq!((rasters, failed), (tries, 1));
    }
}

#[test]
fn density_opens_no_larger_frame() {
    let scale = |n| Scale::new(n).unwrap();
    assert!(Viewport::scaled(2048, 2048, scale(60)).is_some());
    assert!(Viewport::scaled(2049, 1, scale(20)).is_none());
    // Half density would lay out more CSS pixels than a scan can carry.
    assert!(Viewport::scaled(1024, 1024, scale(5)).is_some());
    assert!(Viewport::scaled(1025, 1024, scale(5)).is_none());
}

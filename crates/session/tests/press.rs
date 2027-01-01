//! Presses on a page whose scripts ran.
mod support;
use protocol::{References, ScriptReply, ScriptRequest};
use resources::MediaType;
use session::{Counter, Effect, Event, Reason, Tab, Ticket, Viewport};
use support::effects::kinds;
use support::{painted, received};

struct Page {
    tab: Tab,
    /// The frame that the person sees.
    frame: Ticket,
}

impl Page {
    fn raster(&mut self, effects: &[Effect]) -> String {
        let [
            Effect::Raster {
                ticket,
                band,
                packet,
            },
        ] = effects
        else {
            panic!("{:?}", kinds(effects))
        };
        let html = String::from_utf8(packet.request().html.clone()).unwrap();
        let mut frame = painted(*band);
        frame.hits[0].target = Some("\u{1f}press:7".into());
        self.frame = *ticket;
        self.tab.handle(Event::Painted {
            ticket: *ticket,
            result: Ok(frame),
        });
        html
    }

    fn press(&mut self) -> Vec<Effect> {
        self.tab.handle(Event::Activate {
            document: self.frame.document,
            operation: self.frame.operation,
            x: 15,
            y: 0,
        })
    }

    fn answer(&mut self, ticket: Ticket, result: Result<ScriptReply, Reason>) -> Vec<Effect> {
        self.tab.handle(Event::Scripted { ticket, result })
    }
}

fn run(effects: &[Effect]) -> (Ticket, &ScriptRequest) {
    match effects {
        [Effect::Script { ticket, request }] => (*ticket, request),
        other => panic!("{:?}", kinds(other)),
    }
}

fn document(html: &str) -> Result<ScriptReply, Reason> {
    Ok(ScriptReply::Document(html.into()))
}

fn open(reply: ScriptReply) -> Page {
    let view = Viewport::new(20, 10).unwrap();
    let mut tab = Tab::new(3, view, Counter::default(), Counter::default()).unwrap();
    tab.run_scripts(true);
    let address = "https://a.test/".to_owned();
    let effects = tab.handle(Event::Navigate { address });
    let [Effect::Open { ticket, .. }] = effects[..] else {
        panic!("{:?}", kinds(&effects))
    };
    let html = b"<button>1</button><script>1</script>";
    let effects = tab.handle(Event::Broker {
        ticket,
        result: Ok(received("https://a.test/", MediaType::Html, html)),
    });
    let (ticket, request) = run(&effects);
    assert!(request.presses.is_empty());
    let mut effects = tab.handle(Event::Scripted {
        ticket,
        result: Ok(reply),
    });
    while let [Effect::Scan { ticket, .. }] = effects[..] {
        effects = tab.handle(Event::Scanned {
            ticket,
            result: Ok(References::default()),
        });
    }
    let mut page = Page { tab, frame: ticket };
    page.raster(&effects);
    page
}

#[test]
fn a_press_runs_the_page_again_and_draws_what_came_of_it() {
    let mut page = open(ScriptReply::Document(b"closed".to_vec()));
    let effects = page.press();
    let (ticket, request) = run(&effects);
    assert_eq!(request.presses, [7]);
    assert!(request.last && request.html.starts_with(b"<button>"));
    // The first answer could move what a second press means.
    assert!(page.press().is_empty());
    let effects = page.answer(ticket, document("open"));
    assert_eq!(page.raster(&effects), "open");
    // The next one repeats both, from the page as the server sent it.
    let effects = page.press();
    let (ticket, request) = run(&effects);
    assert_eq!(request.presses, [7, 7]);
    let effects = page.answer(ticket, document("closed"));
    assert_eq!(page.raster(&effects), "closed");
    assert!(page.answer(ticket, document("late")).is_empty());
}

#[test]
fn a_press_that_fails_or_changes_nothing_is_forgotten() {
    let mut page = open(ScriptReply::Document(b"closed".to_vec()));
    for result in [
        Ok(ScriptReply::Unchanged),
        Err(Reason::Renderer),
        Err(Reason::TimedOut),
    ] {
        let effects = page.press();
        let (ticket, request) = run(&effects);
        assert_eq!(request.presses, [7]);
        assert!(page.answer(ticket, result).is_empty());
    }
    // The same document needs no frame. The press still counts.
    let effects = page.press();
    let (ticket, _) = run(&effects);
    assert!(page.answer(ticket, document("closed")).is_empty());
    assert_eq!(run(&page.press()).1.presses, [7, 7]);
}

#[test]
fn a_page_without_its_scripts_has_nothing_to_press() {
    let mut page = open(ScriptReply::Unchanged);
    assert!(page.press().is_empty());
}

#[test]
fn an_answer_for_a_page_that_was_left_is_dropped() {
    let mut page = open(ScriptReply::Document(b"closed".to_vec()));
    let effects = page.press();
    let (ticket, _) = run(&effects);
    page.tab.handle(Event::Close);
    assert!(page.answer(ticket, document("open")).is_empty());
}

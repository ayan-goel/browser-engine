//! The stage that runs a page's scripts, and every way back to the page.
mod support;
use protocol::{ScriptReply, ScriptRequest};
use resources::{MediaType, Subresource};
use session::{BrokerFailure, Counter, Effect, Event, Reason, Received, Tab, Ticket, Viewport};
use support::effects::kinds;
use support::received;

const HTML: &[u8] = b"<p>server</p><script src=a.js></script>";

struct Load {
    tab: Tab,
    effects: Vec<Effect>,
}

impl Load {
    fn new(on: bool, html: &[u8], flags: u8) -> Self {
        let view = Viewport::new(400, 300).unwrap();
        let mut tab = Tab::new(3, view, Counter::default(), Counter::default()).unwrap();
        tab.run_scripts(on);
        let opened = tab.handle(Event::Navigate {
            address: "https://a.test/x".into(),
        });
        let [Effect::Open { ticket, .. }] = opened[..] else {
            panic!("{:?}", kinds(&opened))
        };
        let mut page = received("https://a.test/x", MediaType::Html, html);
        page.style_blocks = flags;
        let effects = tab.handle(Event::Broker {
            ticket,
            result: Ok(page),
        });
        Self { tab, effects }
    }

    fn request(&self) -> (Ticket, &ScriptRequest) {
        match &self.effects[..] {
            [Effect::Script { ticket, request }] => (*ticket, request),
            other => panic!("{:?}", kinds(other)),
        }
    }

    fn run(&mut self, result: Result<ScriptReply, Reason>) {
        let (ticket, _) = self.request();
        self.effects = self.tab.handle(Event::Scripted { ticket, result });
    }

    fn needs(&mut self, names: &[(Subresource, &str)]) {
        let names = names.iter().map(|(kind, name)| (*kind, (*name).into()));
        self.run(Ok(ScriptReply::Needs(names.collect())));
    }

    /// Answer fetches until something else comes, and list what was asked.
    fn fetch(
        &mut self,
        mut reply: impl FnMut(&str) -> Result<Received, BrokerFailure>,
    ) -> Vec<(u64, String)> {
        let mut asked = vec![];
        while let [Effect::Fetch { ticket, name, .. }] = &self.effects[..] {
            let (ticket, name) = (*ticket, name.clone());
            let result = reply(&name);
            asked.push((ticket.operation, name));
            self.effects = self.tab.handle(Event::Broker { ticket, result });
        }
        asked
    }

    /// The document that goes on to be styled.
    fn gathered(&self) -> String {
        match &self.effects[..] {
            [Effect::Scan { packet, .. }] => {
                let request = packet.request();
                assert_eq!(request.style_blocks & !3, 0);
                String::from_utf8(request.html.clone()).unwrap()
            }
            other => panic!("{:?}", kinds(other)),
        }
    }
}

fn code(_: &str) -> Result<Received, BrokerFailure> {
    Ok(received("https://a.test/a.js", MediaType::Script, b"1"))
}

const SCRIPT: (Subresource, &str) = (Subresource::Script, "https://a.test/a.js");
const DATA: (Subresource, &str) = (Subresource::Data, "https://a.test/d");

#[test]
fn files_come_between_runs_and_the_last_document_is_drawn() {
    let mut load = Load::new(true, HTML, resources::page::INLINE | 1);
    let (_, first) = load.request();
    assert!(first.inline && first.files.is_empty() && !first.last);
    assert_eq!((&first.address[..], first.width), ("https://a.test/x", 400));
    let opened = first.opened;
    load.needs(&[SCRIPT, DATA]);
    // Data is another kind of request, so the first one cannot announce it.
    assert!(matches!(&load.effects[..], [Effect::Fetch { later, .. }] if later.is_empty()));
    let asked = load.fetch(|name| match name {
        "https://a.test/a.js" => code(name),
        _ => Err(BrokerFailure::Status(500)),
    });
    let names = asked
        .iter()
        .map(|(n, name)| (*n, &name[..]))
        .collect::<Vec<_>>();
    assert_eq!(names, [(2, SCRIPT.1), (3, DATA.1)]);
    // The second run has both, one of them as a failure, and the same time.
    let (_, second) = load.request();
    assert_eq!(second.opened, opened);
    assert_eq!(
        second
            .files
            .iter()
            .map(|(_, file)| file.is_some())
            .collect::<Vec<_>>(),
        [true, false]
    );
    load.run(Ok(ScriptReply::Document(b"<p>scripted".to_vec())));
    assert_eq!(load.gathered(), "<p>scripted");
}

#[test]
fn the_server_s_page_is_drawn_whenever_scripts_do_not_work_out() {
    let html = std::str::from_utf8(HTML).unwrap();
    for result in [
        Ok(ScriptReply::Unchanged),
        Err(Reason::Renderer),
        Err(Reason::TimedOut),
        Err(Reason::Garbled),
    ] {
        let mut load = Load::new(true, HTML, 0);
        load.run(result);
        assert_eq!(load.gathered(), html);
    }
    // Nothing runs without a worker or without a script.
    assert_eq!(Load::new(false, HTML, 0).gathered(), html);
    assert_eq!(Load::new(true, b"<p>plain", 0).gathered(), "<p>plain");
}

#[test]
fn a_page_that_keeps_asking_gets_a_last_run_and_keeps_most_of_the_broker() {
    let mut load = Load::new(true, HTML, 0);
    let (mut runs, mut asked) = (0, vec![]);
    while let [Effect::Script { request, .. }] = &load.effects[..] {
        runs += 1;
        assert_eq!(request.last, runs == 5 || request.files.len() >= 48);
        let names: Vec<_> = (0..40)
            .map(|i| format!("https://a.test/{runs}/{i}.js"))
            .collect();
        let needs: Vec<_> = names
            .iter()
            .map(|name| (Subresource::Code, &name[..]))
            .collect();
        load.needs(&needs);
        asked.extend(load.fetch(code));
        assert!(runs <= 5);
    }
    assert_eq!(asked.len(), 48);
    assert_eq!(asked.last().unwrap().0, 49);
    assert_eq!(load.gathered(), std::str::from_utf8(HTML).unwrap());
}

#[test]
fn a_late_answer_and_a_lost_broker_are_not_mistaken_for_progress() {
    let mut load = Load::new(true, HTML, 0);
    let (ticket, _) = load.request();
    let late = Ticket {
        operation: ticket.operation + 1,
        ..ticket
    };
    let reply = |ticket| Event::Scripted {
        ticket,
        result: Ok(ScriptReply::Document(b"<p>late".to_vec())),
    };
    assert!(load.tab.handle(reply(late)).is_empty());
    load.needs(&[SCRIPT]);
    assert!(load.tab.handle(reply(ticket)).is_empty());
    load.fetch(|_| Err(BrokerFailure::Lost));
    assert_eq!(kinds(&load.effects), ["cancel", "fail"]);
}

#[test]
fn a_sheet_that_scripts_needed_is_not_fetched_again() {
    let html =
        b"<link rel=stylesheet href=a.css><link rel=stylesheet href=b.css><script>1</script>";
    let mut load = Load::new(true, html, resources::page::INLINE);
    let sheet = "https://a.test/a.css";
    load.needs(&[(Subresource::Style, sheet)]);
    let css = |_: &str| {
        Ok(received(
            "https://a.test/s.css",
            MediaType::Css,
            b"p{color:red}",
        ))
    };
    assert_eq!(load.fetch(css), [(2, sheet.to_owned())]);
    let (_, request) = load.request();
    assert_eq!(request.files.len(), 1);
    load.run(Ok(ScriptReply::Unchanged));
    let [Effect::Scan { ticket, .. }] = load.effects[..] else {
        panic!("{:?}", kinds(&load.effects))
    };
    let names = vec!["a.css".to_owned(), "b.css".to_owned()];
    load.effects = load.tab.handle(Event::Scanned {
        ticket,
        result: Ok(protocol::References { names }),
    });
    // Only the one that the scripts never asked for is left.
    assert_eq!(load.fetch(css), [(3, "b.css".to_owned())]);
    let [Effect::Scan { packet, .. }] = &load.effects[..] else {
        panic!("{:?}", kinds(&load.effects))
    };
    let parts = packet.request().resources.len();
    assert_eq!(parts, 2);
}

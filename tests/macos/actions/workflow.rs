use super::{Receipt, field};
use browser::actions::{
    Actions, Capability, Decision, Document, Error, Progress, Prompt, Sample, Trigger,
};
use browser::profile::Mode;

const ADDRESS: &str = "fixture://reader/guide.html#part";

pub struct Fixture {
    shell: Actions,
    tabs: [Document; 2],
    current: Option<Prompt>,
    previous: Option<Prompt>,
    serial: u32,
}

impl Fixture {
    pub(super) fn paired_windows() -> Self {
        let mut shell = Actions::default();
        let normal = shell.open(Mode::Normal, ADDRESS).unwrap();
        let private = shell.open(Mode::Private, ADDRESS).unwrap();
        Self {
            shell,
            tabs: [normal, private],
            current: None,
            previous: None,
            serial: 0,
        }
    }

    fn ask(
        &mut self,
        index: usize,
        capability: Capability,
        trigger: Trigger,
    ) -> Result<Receipt, Error> {
        let prompt = self.shell.prompt(&self.tabs[index], capability, trigger)?;
        self.serial = self.serial.checked_add(1).expect("test request overflow");
        let reply = Receipt {
            request: self.serial,
            origin: field(&prompt.origin().to_string()),
            mode: field(&format!("{:?}", prompt.mode())),
            ..Receipt::ok(&format!("{:?}", prompt.capability()))
        };
        // Retain one displaced prompt to deliver late AppKit callbacks to
        // the actual Rust identity check. Older events fail closed here.
        self.previous = self.current.replace(prompt);
        Ok(reply)
    }

    pub(super) fn step(&mut self, private: bool, id: u32, event: &str) -> Result<Receipt, Error> {
        use Capability::*;
        use Trigger::*;
        let index = usize::from(private);
        let doc = &self.tabs[index];
        let shell = &mut self.shell;
        match event {
            "select" => shell.select(Some(doc))?,
            "blur" => shell.select(None)?,
            "stop" => shell.stop(doc)?,
            // The shell build sends only a closed fixture tag. Echo the
            // exact key so Swift detects drift from its committed snapshot.
            "home" | "guide" | "top" | "color" => {
                let address = match event {
                    "home" => "fixture://reader/index.html",
                    "guide" => "fixture://reader/guide.html",
                    "top" => "fixture://reader/index.html#top",
                    _ => "fixture://reader/color.html",
                };
                self.tabs[index] = shell.navigate(doc, address)?;
                return Ok(Receipt::ok(address));
            }
            "navigate" => self.tabs[index] = shell.navigate(doc, ADDRESS)?,
            "close" => shell.close(doc)?,
            "reopen" if private => self.tabs[index] = shell.open(Mode::Private, ADDRESS)?,
            "viewer" => return self.ask(index, MockViewerHandoff, UserGesture),
            "automatic" => return self.ask(index, MockViewerHandoff, Unsolicited),
            "popup" => return self.ask(index, Popup, UserGesture),
            "unknown" => return self.ask(index, Unsupported, UserGesture),
            "upload" => return self.ask(index, ChooseUpload, UserGesture),
            "download" => return self.ask(index, Download, UserGesture),
            "reveal" => {
                let item = shell.reveal(doc, "log.txt", UserGesture)?;
                return Ok(Receipt {
                    count: item.size().try_into().unwrap(),
                    ..Receipt::ok(item.name())
                });
            }
            _ => {
                let prompt = match self.serial.checked_sub(id) {
                    Some(0) => self.current.as_ref(),
                    Some(1) => self.previous.as_ref(),
                    _ => None,
                }
                .ok_or(Error::Stale)?;
                return respond(shell, doc, prompt, event);
            }
        }
        Ok(Receipt::ok(""))
    }
}

fn respond(
    shell: &mut Actions,
    doc: &Document,
    prompt: &Prompt,
    event: &str,
) -> Result<Receipt, Error> {
    match event {
        "allow" => shell.decide(doc, prompt, Decision::AllowOnce)?,
        "deny" => shell.decide(doc, prompt, Decision::Deny)?,
        "handoff" => shell.handoff(doc, prompt)?,
        "cancel" => shell.cancel(doc, prompt)?,
        "note" => shell.choose(doc, prompt, Some(Sample::Note))?,
        "list" => shell.choose(doc, prompt, Some(Sample::List))?,
        "dismiss" => shell.choose(doc, prompt, None)?,
        "take" => {
            let sample = shell.take_upload(doc, prompt)?;
            return Ok(Receipt {
                count: sample.bytes.len().try_into().unwrap(),
                ..Receipt::ok(sample.name)
            });
        }
        "save" | "duplicate" | "dismiss-save" => {
            let name = match event {
                "save" => Some("log.txt"),
                "duplicate" => Some("LOG.TXT"),
                _ => None,
            };
            return shell.start_download(doc, prompt, name, 6).map(progress);
        }
        "chunk" => return shell.append(doc, prompt, b"abc").map(progress),
        "finish" => shell.finish(doc, prompt)?,
        _ => return Err(Error::Unsupported),
    }
    Ok(Receipt::ok(""))
}

fn progress(value: Progress) -> Receipt {
    Receipt::ok(&format!("{} of {} bytes", value.received, value.total))
}

//! A closed sequence for the signed color-page fixture. Only the trusted
//! driver creates action numbers. No name is ever passed as a host path.
use protocol::{DocumentLoad, Operation, PendingFrame, Phase, RasterFrame, References};
use resources::{Delivery, MediaType, Subresource, Url};

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

pub struct Page {
    expected: i32,
    load: Option<DocumentLoad>,
    pending: Option<PendingFrame>,
    committed: Option<(Url, RasterFrame)>,
    pub packet: Vec<u8>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            expected: 1,
            load: None,
            pending: None,
            committed: None,
            packet: Vec::new(),
        }
    }
}

type Result<T> = std::result::Result<T, ()>;

impl Page {
    pub fn display(&self) -> Option<&(Url, RasterFrame)> {
        self.committed.as_ref()
    }

    pub fn retire(&mut self) {
        self.committed = None;
        self.packet.clear();
        self.expected = 0;
        self.load = None;
        self.pending = None;
    }

    pub fn advance(&mut self, action: i32, status: i32, url: &[u8], body: &[u8]) -> Result<i32> {
        // Consume before validation. Neither a repeated call nor a malformed
        // response may recover the ticket or reuse the previous packet.
        self.packet.clear();
        self.committed = None;
        let expected = std::mem::take(&mut self.expected);
        if expected == 0 || action != expected {
            return Err(());
        }
        let next = if action > 0 {
            self.broker(action, status, url, body)?
        } else {
            if status != 0 || !url.is_empty() {
                return Err(());
            }
            self.renderer(action, body)?
        };
        self.expected = next;
        Ok(next)
    }

    fn broker(&mut self, action: i32, status: i32, url: &[u8], body: &[u8]) -> Result<i32> {
        if url.len() > 64 || body.len() > 2048 {
            return Err(());
        }
        if action == 3 {
            if status != 404 || !url.is_empty() || !body.is_empty() {
                return Err(());
            }
            let load = self.load.as_mut().ok_or(())?;
            let (id, role) = load.expected().map_err(|_| ())?;
            load.missing(id, role).map_err(|_| ())?;
            return self.next(Phase::Images);
        }
        let (name, media) = match (action, status) {
            (1, 1) => ("color.html", MediaType::Html),
            (2, 2) => ("color.css", MediaType::Css),
            (9, 8) => ("pattern.png", MediaType::Png),
            (10, 9) => ("pattern.jpg", MediaType::Jpeg),
            (11, 10) => ("pattern.gif", MediaType::Gif),
            _ => return Err(()),
        };
        let final_url = Url::parse(&format!("https://fixture.test/{name}")).map_err(|_| ())?;
        if final_url.as_str().as_bytes() != url {
            return Err(());
        }
        // The Swift endpoint checks the service PID and tab, generation
        // and serial before dispatch. Keep the same sequence across the
        // six controlled exchanges, including the terminal missing image.
        let (sequence, role) = match action {
            1 => (1, None),
            2 => (2, Some(Subresource::Style)),
            9..=11 => ((action - 6) as u64, Some(Subresource::Image)),
            _ => return Err(()),
        };
        let delivery = Delivery {
            tab: 2,
            document: 1,
            sequence,
            role,
            final_url,
            media,
            body: body.to_vec(),
        };
        if action == 1 {
            let initial = Url::parse("https://fixture.test/old/start#sample").map_err(|_| ())?;
            self.load =
                Some(DocumentLoad::start(2, 1, &initial, 1024, 1800, delivery).map_err(|_| ())?);
            return self.scan(Phase::Sheets);
        }
        self.load
            .as_mut()
            .ok_or(())?
            .attach(delivery)
            .map_err(|_| ())?;
        self.next(if action == 2 {
            Phase::Sheets
        } else {
            Phase::Images
        })
    }

    fn scan(&mut self, phase: Phase) -> Result<i32> {
        let (op, request) = self.load.as_mut().ok_or(())?.begin(phase).map_err(|_| ())?;
        request.write(&mut self.packet, op).map_err(|_| ())?;
        Ok(-(phase as i32))
    }

    fn next(&mut self, phase: Phase) -> Result<i32> {
        // A discovered name can select only an approved action in the
        // correct phase. An unexpected name never triggers another fetch.
        match (phase, self.load.as_ref().ok_or(())?.next_name()) {
            (Phase::Sheets, Some("./color.css")) => Ok(2),
            (Phase::Images, Some("pattern.png")) => Ok(9),
            (Phase::Images, Some("pattern.jpg")) => Ok(10),
            (Phase::Images, Some("pattern.gif")) => Ok(11),
            (Phase::Images, Some("absent.png")) => Ok(3),
            (Phase::Sheets, None) => self.scan(Phase::Images),
            (Phase::Images, None) => {
                let (pending, request) = self.load.take().ok_or(())?.raster().map_err(|_| ())?;
                request
                    .write(&mut self.packet, pending.operation())
                    .map_err(|_| ())?;
                self.pending = Some(pending);
                Ok(-3)
            }
            _ => Err(()),
        }
    }

    fn renderer(&mut self, action: i32, body: &[u8]) -> Result<i32> {
        let id = Operation::new(2, 1, (-action) as u64).map_err(|_| ())?;
        if action == -3 {
            let ready = self.pending.take().ok_or(())?.read(body).map_err(|_| ())?;
            let (url, frame) = ready.commit(id).map_err(|_| ())?;
            if url.as_str() != "https://fixture.test/color.html"
                || !frame
                    .hits
                    .iter()
                    .any(|hit| hit.target.as_deref() == Some("index.html#navigation"))
            {
                return Err(());
            }
            self.committed = Some((url, frame));
            return Ok(0);
        }
        let phase = if action == -1 {
            Phase::Sheets
        } else {
            Phase::Images
        };
        let refs = References::read(body, id, phase).map_err(|_| ())?;
        // This fixed trial also rejects omissions and reordered names.
        // Only the known sequence of six exchanges is under review.
        let expected: &[&str] = match phase {
            Phase::Sheets => &["./color.css"],
            Phase::Images => &["pattern.png", "pattern.jpg", "pattern.gif", "absent.png"],
        };
        if refs.names != expected {
            return Err(());
        }
        self.load
            .as_mut()
            .ok_or(())?
            .accept(id, refs)
            .map_err(|_| ())?;
        self.next(phase)
    }
}

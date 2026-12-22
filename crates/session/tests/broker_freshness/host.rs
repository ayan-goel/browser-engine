use super::allocations;
use protocol::{Operation, PageFrame, PageScan, Phase, References, Window};
use session::ffi::*;

const PAGE: &[u8] = b"https://fixture.test/page";

pub struct Host {
    session: *mut Session,
    tab: u64,
}

impl Drop for Host {
    fn drop(&mut self) {
        // SAFETY: This owner frees its session exactly once.
        unsafe { session_free(self.session) };
    }
}

impl Host {
    pub fn new(tab: u64) -> Self {
        // Starting at zero deliberately overlaps scan and broker numbers.
        let launcher = session_launcher_new(0);
        // SAFETY: The session keeps its own reference to the live counter.
        unsafe {
            let session = session_new(tab, 1, 1, launcher);
            session_launcher_free(launcher);
            assert!(!session.is_null());
            Self { session, tab }
        }
    }

    pub fn navigate(&mut self) {
        // SAFETY: The address is static and this session has a single owner.
        unsafe {
            assert_eq!(
                session_navigate(self.session, PAGE.as_ptr(), PAGE.len()),
                ACCEPTED
            )
        }
    }

    pub fn command(&mut self, command: u32) {
        // SAFETY: This owner has exclusive access throughout the call.
        unsafe { assert_eq!(session_command(self.session, command, 0), ACCEPTED) }
    }

    pub fn take(&mut self, kind: u32) -> Record {
        let mut record = Record::default();
        // SAFETY: The output is a separate writable local.
        assert!(unsafe { session_next(self.session, &mut record) });
        assert_eq!(record.kind, kind);
        assert!(!record.can_go_back && !record.can_go_forward);
        record
    }

    pub fn empty(&mut self) {
        // SAFETY: The temporary output is exclusive for one call.
        assert!(!unsafe { session_next(self.session, &mut Record::default()) });
    }

    pub fn data(&self) -> Vec<u8> {
        let mut bytes = vec![0; 1024];
        // SAFETY: The output owns the advertised capacity outside the session.
        let length = unsafe { session_copy(self.session, 3, bytes.as_mut_ptr(), bytes.len()) };
        bytes.truncate(length);
        bytes
    }

    pub fn deliver(&mut self, document: u64, operation: u64, bits: u8) -> (i32, usize) {
        let (url, body, media): (&[u8], &[u8], _) = match operation {
            1 => (PAGE, b"<p>page", 1),
            _ => (b"https://fixture.test/a.css", b"p{}", 2),
        };
        let receipt = Receipt {
            document,
            operation,
            status: 0,
            http_status: 0,
            media,
            url: url.as_ptr(),
            url_length: url.len(),
            body: body.as_ptr(),
            body_length: body.len(),
            style_blocks: bits,
        };
        // SAFETY: The record and both exact static byte ranges outlive
        // the synchronous call on this exclusively owned session.
        allocations::measure(|| unsafe { session_broker(self.session, &receipt) })
    }

    pub fn current(&mut self, work: Record) {
        let (status, allocations) = self.deliver(work.document, work.operation, 0);
        assert_eq!(status, ACCEPTED);
        // Positive control for the counter on the same real receipt path.
        assert!(allocations > 0);
    }

    pub fn ignored(&mut self, document: u64, operation: u64) {
        assert_eq!(self.deliver(document, operation, 0), (ACCEPTED, 0));
        self.empty();
    }

    pub fn render(&mut self, work: Record) {
        let id = Operation::new(self.tab, work.document, work.operation).unwrap();
        let mut reply = vec![];
        match work.mode {
            1 | 2 => {
                let (phase, names) = if work.mode == 1 {
                    (Phase::Sheets, vec!["a.css".to_owned()])
                } else {
                    (Phase::Images, vec![])
                };
                PageScan::write_names(&References { names }, &mut reply, id, phase).unwrap();
            }
            3 => PageFrame {
                window: Window {
                    width: 1,
                    height: 1,
                    offset: 0,
                },
                content_height: 1,
                title: "Page".into(),
                hits: vec![],
                rgba: vec![1, 2, 3, 255],
            }
            .write(&mut reply, id)
            .unwrap(),
            _ => panic!("expected scan or raster"),
        }
        // SAFETY: The complete reply remains readable through the call.
        let status = unsafe {
            session_render(
                self.session,
                work.document,
                work.operation,
                0,
                reply.as_ptr(),
                reply.len(),
            )
        };
        assert_eq!(status, ACCEPTED);
    }
}

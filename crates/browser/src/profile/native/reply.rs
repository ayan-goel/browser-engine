use super::{Bytes, Error, Snapshot};

#[repr(C)]
pub struct Row {
    pub kind: u32,
    pub key: Bytes,
    pub label: Bytes,
    /// Thousandths of a visited page, or a negative number for none.
    pub position: i32,
}

impl Row {
    fn new(kind: u32, key: &str, label: &str) -> Self {
        Self {
            kind,
            key: key.into(),
            label: label.into(),
            position: -1,
        }
    }
}

#[repr(C)]
pub struct Reply {
    pub version: u32,
    pub status: u32,
    pub revision: u64,
    pub recording: bool,
    pub restoring: bool,
    pub rows: *const Row,
    pub count: usize,
}

// INVARIANT: Keep the C prefix first. Do not mutate the rows or names
// after borrowing their heap storage. Moving the owner preserves both.
#[repr(C)]
pub(super) struct Owned {
    reply: Reply,
    rows: Vec<Row>,
    snapshot: Snapshot,
}

impl Owned {
    pub fn success(snapshot: Snapshot, query: Option<&str>) -> Result<Self, Error> {
        let text = query.unwrap_or("");
        let mut rows = Vec::new();
        for key in snapshot.find_history(text)? {
            rows.push(Row {
                position: snapshot.position(key).map_or(-1, i32::from),
                ..Row::new(1, key, "")
            });
        }
        for item in snapshot.find_bookmarks(text)? {
            rows.push(Row::new(2, item.key(), item.label()));
        }
        if query.is_none() {
            for key in snapshot.tabs() {
                rows.push(Row::new(3, key, ""));
            }
        }
        Ok(Self::new(snapshot, rows, 0))
    }

    pub fn failure(error: Error) -> Self {
        let status = match error {
            Error::Private => 1,
            Error::Invalid => 2,
            Error::Limit => 3,
            Error::Disabled => 4,
            Error::Missing => 5,
            Error::Stale => 6,
            Error::Version => 7,
            Error::Damaged => 8,
            Error::Busy => 9,
            Error::UnsafePath => 10,
            Error::Io => 11,
            Error::DurabilityUnknown => 12,
        };
        Self::new(Snapshot::default(), Vec::new(), status)
    }

    fn new(snapshot: Snapshot, rows: Vec<Row>, status: u32) -> Self {
        let reply = Reply {
            version: 2,
            status,
            revision: snapshot.revision(),
            recording: snapshot.recording(),
            restoring: snapshot.restoring(),
            rows: rows.as_ptr(),
            count: rows.len(),
        };
        Self {
            reply,
            rows,
            snapshot,
        }
    }
}

//! Trusted prefix for the signed HTTPS page worker only. The ordinary
//! document protocol starts after this exact, independently bounded frame.
use super::{Budget, Error, Pipe, Worker};
use std::io::Write;

const MAGIC: &[u8; 4] = b"BSD\x01";
const MAX: usize = 29 << 20;

impl Worker {
    pub(in crate::ipc) fn install(
        &mut self,
        bytes: &[u8],
        budget: &mut Budget<'_>,
    ) -> Result<(), Error> {
        if !self.child.process.intact() {
            return Err(Error::Untrusted);
        }
        let out = Pipe {
            end: &mut self.child.input,
            received: false,
            budget,
        };
        write(out, bytes)?;
        if !self.child.process.intact() {
            return Err(Error::Untrusted);
        }
        budget.check()
    }
}

fn write(mut output: impl Write, bytes: &[u8]) -> Result<(), Error> {
    if !(1..=MAX).contains(&bytes.len()) {
        return Err(Error::Limit);
    }
    output.write_all(MAGIC)?;
    output.write_all(&(bytes.len() as u32).to_be_bytes())?;
    output.write_all(bytes)?;
    Ok(())
}

#[cfg(any(test, browser_seed))]
pub(crate) fn read(mut input: impl std::io::Read) -> Result<Vec<u8>, Error> {
    let mut header = [0; 8];
    input.read_exact(&mut header)?;
    if &header[..4] != MAGIC {
        return Err(Error::Malformed);
    }
    let size = u32::from_be_bytes(header[4..].try_into().map_err(|_| Error::Malformed)?) as usize;
    if !(1..=MAX).contains(&size) {
        return Err(Error::Limit);
    }
    let mut record = vec![0; size];
    input.read_exact(&mut record)?;
    Ok(record)
}

#[test]
fn record_never_consumes_the_next_page_message() {
    let mut bytes = vec![];
    write(&mut bytes, b"snapshot").unwrap();
    for end in 0..bytes.len() {
        assert!(read(&bytes[..end]).is_err());
    }
    bytes.extend(b"BR\x03");
    let mut input = bytes.as_slice();
    assert_eq!(read(&mut input).unwrap(), b"snapshot");
    assert_eq!(input, b"BR\x03");
    for n in [0, MAX + 1] {
        bytes[4..8].copy_from_slice(&(n as u32).to_be_bytes());
        assert_eq!(read(&bytes[..]), Err(Error::Limit));
    }
    assert_eq!(
        read(&b"BR\x03\x01\x00\x00\x00\x01"[..]),
        Err(Error::Malformed)
    );
}

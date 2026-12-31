use super::{BODY_LIMIT, DocumentBudget, HttpError};
use inflate::{Decoder, Invalid};

impl From<Invalid> for HttpError {
    fn from(_: Invalid) -> Self {
        Self::InvalidEncoding
    }
}

#[derive(Default)]
pub(super) enum Coding {
    #[default]
    Absent,
    Identity,
    Gzip,
    Deflate,
}

impl Coding {
    pub(super) fn declare(&mut self, value: &str) -> Result<(), HttpError> {
        // Preserve the framing API's repeated identity fields for the
        // static policy to reject. Never compose or guess a decoding order.
        *self = if value.eq_ignore_ascii_case("identity")
            && matches!(self, Self::Absent | Self::Identity)
        {
            Self::Identity
        } else if !matches!(self, Self::Absent) {
            return Err(HttpError::UnsupportedEncoding);
        } else if value.eq_ignore_ascii_case("gzip") {
            Self::Gzip
        } else if value.eq_ignore_ascii_case("deflate") {
            Self::Deflate
        } else {
            return Err(HttpError::UnsupportedEncoding);
        };
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Payload {
    encoded: usize,
    decoder: Option<Box<Decoder>>,
}

impl Payload {
    pub(super) fn new(coding: Coding) -> Self {
        // Identity responses do not need Huffman tables or history.
        let decoder = match coding {
            Coding::Absent | Coding::Identity => None,
            Coding::Gzip => Some(Box::new(Decoder::gzip())),
            Coding::Deflate => Some(Box::new(Decoder::zlib())),
        };
        Self {
            encoded: 0,
            decoder,
        }
    }

    pub(super) fn remaining(&self) -> usize {
        BODY_LIMIT - self.encoded
    }

    pub(super) fn push(
        &mut self,
        bytes: &[u8],
        body: &mut Vec<u8>,
        budget: &mut DocumentBudget,
    ) -> Result<(), HttpError> {
        // Both framing modes check the entire declaration against the wire
        // allowance. Compressed spans can produce more or fewer bytes.
        self.encoded += bytes.len();
        if let Some(decoder) = &mut self.decoder {
            decoder.push(bytes, |bytes| {
                // INVARIANT: Even output discarded after a bad trailer or
                // cancellation spends the document allowance immediately.
                budget.charge(body.len(), bytes.len())?;
                body.extend_from_slice(bytes);
                Ok::<_, HttpError>(())
            })
        } else {
            budget.charge(body.len(), bytes.len())?;
            body.extend_from_slice(bytes);
            Ok(())
        }
    }

    pub(super) fn finish(&mut self) -> Result<(), HttpError> {
        if let Some(decoder) = self.decoder.take() {
            decoder.finish()?;
        }
        Ok(())
    }
}

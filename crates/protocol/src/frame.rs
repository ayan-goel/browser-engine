use crate::Error;
use std::io::Write;

pub(crate) const MAX_FRAME: usize = 64 * 1024;

#[derive(Debug, PartialEq)]
pub struct Frame {
    pub height: f64,
    pub runs: Vec<TextRun>,
}

#[derive(Debug, PartialEq)]
pub struct TextRun {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub text: String,
}

// Negative origins allow margins. Extents must remain nonnegative and all
// coordinates finite so a worker cannot send NaNs or extreme drawing bounds.
fn geometry(value: f64, signed: bool) -> Result<f64, Error> {
    if !value.is_finite() || value.abs() > 1_048_576. || (!signed && value < 0.) {
        return Err(Error::Limit);
    }
    Ok(value)
}

fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], Error> {
    let (head, rest) = bytes.split_first_chunk().ok_or(Error::Malformed)?;
    *bytes = rest;
    Ok(*head)
}

fn scan(mut data: &[u8], mut out: Option<&mut Vec<TextRun>>) -> Result<f64, Error> {
    let height = geometry(f64::from_le_bytes(take(&mut data)?), false)?;
    while !data.is_empty() {
        let x = geometry(f64::from_le_bytes(take(&mut data)?), true)?;
        let y = geometry(f64::from_le_bytes(take(&mut data)?), true)?;
        let width = geometry(f64::from_le_bytes(take(&mut data)?), false)?;
        let height = geometry(f64::from_le_bytes(take(&mut data)?), false)?;
        let length = usize::from(u16::from_le_bytes(take(&mut data)?));
        let (text, rest) = data.split_at_checked(length).ok_or(Error::Malformed)?;
        let text = std::str::from_utf8(text).map_err(|_| Error::Malformed)?;
        if let Some(runs) = &mut out {
            runs.push(TextRun {
                x,
                y,
                width,
                height,
                text: text.into(),
            });
        }
        data = rest;
    }
    Ok(height)
}

impl Frame {
    pub(crate) fn decode(data: &[u8]) -> Result<Self, Error> {
        // Validate the complete frame before allocating runs. Each record takes
        // at least 34 bytes, so no independent count can amplify allocations.
        let height = scan(data, None)?;
        let mut runs = Vec::new();
        scan(data, Some(&mut runs))?;
        Ok(Self { height, runs })
    }

    pub(crate) fn encode(&self, output: &mut [u8; MAX_FRAME]) -> Result<usize, Error> {
        let mut remaining = &mut output[..];
        let mut append = |bytes: &[u8]| remaining.write_all(bytes).map_err(|_| Error::Limit);
        append(&geometry(self.height, false)?.to_le_bytes())?;
        for run in &self.runs {
            for value in [run.x, run.y] {
                append(&geometry(value, true)?.to_le_bytes())?;
            }
            for extent in [run.width, run.height] {
                append(&geometry(extent, false)?.to_le_bytes())?;
            }
            let length = u16::try_from(run.text.len()).map_err(|_| Error::Limit)?;
            append(&length.to_le_bytes())?;
            append(run.text.as_bytes())?;
        }
        Ok(MAX_FRAME - remaining.len())
    }
}

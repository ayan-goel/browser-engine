use super::entropy::{Component, Huffman};
use super::{Malformed, Result, Unsupported, byte, marker};

pub(super) struct Scan<'a> {
    pub width: u32,
    pub height: u32,
    pub horizontal: usize,
    pub vertical: usize,
    pub luma: Component<'a>,
    pub chroma: Option<[Component<'a>; 2]>,
    pub interval: usize,
}

#[derive(Default)]
struct Tables<'a> {
    quant: [Option<&'a [u8]>; 4],
    dc: [Option<Huffman<'a>>; 2],
    ac: [Option<Huffman<'a>>; 2],
}

impl<'a> Tables<'a> {
    fn quantizers(&mut self, mut data: &'a [u8]) -> Result<()> {
        loop {
            let id = byte(&mut data)?;
            if id >> 4 != 0 {
                return Err(Unsupported);
            }
            let table = data.split_off(..64).ok_or(Malformed)?;
            if table.contains(&0) {
                return Err(Malformed);
            }
            *self.quant.get_mut(id as usize).ok_or(Malformed)? = Some(table);
            if data.is_empty() {
                return Ok(());
            }
        }
    }

    fn codes(&mut self, mut data: &'a [u8]) -> Result<()> {
        loop {
            let id = byte(&mut data)?;
            let tables = match id >> 4 {
                0 => &mut self.dc,
                1 => &mut self.ac,
                _ => return Err(Malformed),
            };
            let slot = tables.get_mut((id & 15) as usize).ok_or(Malformed)?;
            *slot = Some(Huffman::parse(&mut data, id >> 4 == 1)?);
            if data.is_empty() {
                return Ok(());
            }
        }
    }

    fn component(&self, quant: u8, codes: u8) -> Result<Component<'a>> {
        fn lookup<T: Copy>(slots: &[Option<T>], id: u8) -> Result<T> {
            slots.get(id as usize).copied().flatten().ok_or(Malformed)
        }

        Ok(Component {
            quant: lookup(&self.quant, quant)?,
            dc: lookup(&self.dc, codes >> 4)?,
            ac: lookup(&self.ac, codes & 15)?,
        })
    }

    fn scan(&self, frame: &[u8], scan: &[u8], interval: usize) -> Result<Scan<'a>> {
        let [precision, h1, h2, w1, w2, count, ref components @ ..] = *frame else {
            return Err(Malformed);
        };
        let [channels, ref selectors @ .., 0, 63, 0] = *scan else {
            return Err(Malformed);
        };
        if precision != 8 || !matches!(count, 1 | 3) || count != channels {
            return Err(Unsupported);
        }
        if components.len() != 3 * count as usize || selectors.len() != 2 * count as usize {
            return Err(Malformed);
        }
        if components[0] != selectors[0] {
            return Err(Malformed);
        }

        // The color mapping is unambiguous for the supported JFIF order.
        // Reject other IDs and sampling layouts before indexing unit storage.
        let (horizontal, vertical, chroma) = if count == 3 {
            let [1, sampling, _, 2, 0x11, qb, 3, 0x11, qr] = *components else {
                return Err(Unsupported);
            };
            let [1, _, 2, cb, 3, cr] = *selectors else {
                return Err(Malformed);
            };
            if !matches!(sampling, 0x11 | 0x21 | 0x22) {
                return Err(Unsupported);
            }
            let channels = [self.component(qb, cb)?, self.component(qr, cr)?];
            (
                (sampling >> 4) as usize,
                (sampling & 15) as usize,
                Some(channels),
            )
        } else {
            if components[1] != 0x11 {
                return Err(Unsupported);
            }
            (1, 1, None)
        };

        Ok(Scan {
            width: u16::from_be_bytes([w1, w2]).into(),
            height: u16::from_be_bytes([h1, h2]).into(),
            horizontal,
            vertical,
            luma: self.component(components[2], selectors[1])?,
            chroma,
            interval,
        })
    }
}

pub(super) fn parse(bytes: &[u8]) -> Result<(Scan<'_>, &[u8])> {
    let mut data = bytes.strip_prefix(super::SIGNATURE).ok_or(Malformed)?;
    let mut frame = None;
    let mut tables = Tables::default();
    let mut interval = 0;
    loop {
        let tag = marker(&mut data)?;
        if matches!(tag, 0 | 1 | 0xd0..=0xd9) {
            return Err(Malformed);
        }
        let length = u16::from_be_bytes([byte(&mut data)?, byte(&mut data)?]);
        let size = length.checked_sub(2).ok_or(Malformed)?;
        let body = data.split_off(..size as usize).ok_or(Malformed)?;
        match tag {
            0xc0 if frame.is_none() => frame = Some(body),
            0xc0 => return Err(Malformed),
            0xc4 => tables.codes(body)?,
            0xdb => tables.quantizers(body)?,
            0xdd => interval = u16::from_be_bytes(body.try_into().map_err(|_| Malformed)?) as usize,
            0xda => return Ok((tables.scan(frame.ok_or(Malformed)?, body, interval)?, data)),
            // Adobe transform 0 can signal RGB despite numeric component IDs.
            0xee if body.starts_with(b"Adobe") && body.get(11) != Some(&1) => {
                return Err(Unsupported);
            }
            0xe0..=0xef | 0xfe => {}
            _ => return Err(Unsupported),
        }
    }
}

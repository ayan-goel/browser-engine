use super::entropy::{Component, Huffman};
use super::{Malformed, Result, Unsupported, byte, marker, segment};

pub(super) struct Frame<'a> {
    pub width: u32,
    pub height: u32,
    pub horizontal: usize,
    pub vertical: usize,
    pub progressive: bool,
    pub count: usize,
    pub first_id: u8,
    pub quant: [&'a [u8]; 3],
    pub interval: usize,
}

#[derive(Default)]
pub(super) struct Tables<'a> {
    progressive_codes: bool,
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

    pub(super) fn codes(&mut self, mut data: &'a [u8]) -> Result<()> {
        loop {
            let id = byte(&mut data)?;
            let tables = match id >> 4 {
                0 => &mut self.dc,
                1 => &mut self.ac,
                _ => return Err(Malformed),
            };
            let slot = tables.get_mut((id & 15) as usize).ok_or(Malformed)?;
            let ac = id >> 4 == 1;
            let table = Huffman::parse(&mut data, ac)?;
            // DHT can precede the frame. Remember even replaced AC tables
            // so a baseline frame still rejects every progressive-only code.
            self.progressive_codes |= ac && table.has_eob_runs();
            *slot = Some(table);
            if data.is_empty() {
                return Ok(());
            }
        }
    }

    pub(super) fn dc(&self, id: u8) -> Result<Huffman<'a>> {
        self.dc.get(id as usize).copied().flatten().ok_or(Malformed)
    }

    pub(super) fn ac(&self, id: u8) -> Result<Huffman<'a>> {
        self.ac.get(id as usize).copied().flatten().ok_or(Malformed)
    }

    pub(super) fn baseline(&self, frame: &Frame<'a>, scan: &[u8]) -> Result<[Component<'a>; 3]> {
        if self.progressive_codes {
            return Err(Malformed);
        }
        let [channels, ref selectors @ .., 0, 63, 0] = *scan else {
            return Err(Malformed);
        };
        if frame.count != channels as usize {
            return Err(Unsupported);
        }
        if selectors.len() != frame.count * 2 {
            return Err(Malformed);
        }
        let component = |i: usize| {
            if selectors[i * 2] != frame.first_id + i as u8 {
                return Err(Malformed);
            }
            let codes = selectors[i * 2 + 1];
            Ok(Component {
                quant: frame.quant[i],
                dc: self.dc(codes >> 4)?,
                ac: self.ac(codes & 15)?,
            })
        };
        let first = component(0)?;
        if frame.count == 1 {
            Ok([first, first, first])
        } else {
            Ok([first, component(1)?, component(2)?])
        }
    }

    fn frame(&self, body: &[u8], progressive: bool, interval: usize) -> Result<Frame<'a>> {
        let [precision, h1, h2, w1, w2, count, ref components @ ..] = *body else {
            return Err(Malformed);
        };
        if precision != 8 || !matches!(count, 1 | 3) {
            return Err(Unsupported);
        }
        if components.len() != 3 * count as usize {
            return Err(Malformed);
        }
        // Only JFIF component order has an unambiguous color mapping here.
        // Bound sampling before deriving unit size and indexing local blocks.
        let sampling = components[1];
        match *components {
            [_, 0x11, _] => {}
            [1, 0x11 | 0x22, _, 2, 0x11, _, 3, 0x11, _] => {}
            [1, 0x21, _, 2, 0x11, _, 3, 0x11, _] if !progressive => {}
            _ => return Err(Unsupported),
        }
        let mut quant = [&[][..]; 3];
        for (slot, component) in quant.iter_mut().zip(components.as_chunks::<3>().0) {
            *slot = self
                .quant
                .get(component[2] as usize)
                .copied()
                .flatten()
                .ok_or(Malformed)?;
        }
        Ok(Frame {
            width: u16::from_be_bytes([w1, w2]).into(),
            height: u16::from_be_bytes([h1, h2]).into(),
            horizontal: (sampling >> 4) as usize,
            vertical: (sampling & 15) as usize,
            progressive,
            count: count as usize,
            first_id: components[0],
            quant,
            interval,
        })
    }
}

pub(super) fn parse(bytes: &[u8]) -> Result<(Frame<'_>, Tables<'_>, &[u8])> {
    let mut data = bytes.strip_prefix(super::SIGNATURE).ok_or(Malformed)?;
    let mut frame = None;
    let mut tables = Tables::default();
    let mut interval = 0;
    let mut progressive = false;
    loop {
        let tag = marker(&mut data)?;
        if matches!(tag, 0 | 1 | 0xd0..=0xd9) {
            return Err(Malformed);
        }
        if tag == 0xda {
            return Ok((
                tables.frame(frame.ok_or(Malformed)?, progressive, interval)?,
                tables,
                data,
            ));
        }
        let body = segment(&mut data)?;
        match tag {
            0xc0 | 0xc2 if frame.is_none() => {
                frame = Some(body);
                progressive = tag == 0xc2;
            }
            0xc0 | 0xc2 => return Err(Malformed),
            0xc4 => tables.codes(body)?,
            0xdb => tables.quantizers(body)?,
            0xdd => interval = u16::from_be_bytes(body.try_into().map_err(|_| Malformed)?) as usize,
            // Adobe transform 0 can signal RGB despite numeric component IDs.
            0xee if body.starts_with(b"Adobe") && body.get(11) != Some(&1) => {
                return Err(Unsupported);
            }
            0xe0..=0xef | 0xfe => {}
            _ => return Err(Unsupported),
        }
    }
}

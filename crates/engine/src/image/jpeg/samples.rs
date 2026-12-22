fn segment(out: &mut Vec<u8>, tag: u8, body: &[u8]) {
    out.extend([0xff, tag]);
    out.extend((body.len() as u16 + 2).to_be_bytes());
    out.extend(body);
}

// All tables are hand-coded. Two-bit codes 00/01/10 select DC categories
// 0/4/11 or AC end-of-block/size 4/skip 16. Thus 0x60 adds 8 to DC then ends.
pub(super) fn scan(
    width: u16,
    height: u16,
    sampling: Option<u8>,
    restart: u16,
    data: &[u8],
) -> Vec<u8> {
    let mut out = vec![0xff, 0xd8];
    let mut quant = [1; 65];
    quant[0] = 0;
    quant[2] = 8;
    segment(&mut out, 0xdb, &quant);
    let mut tables = Vec::new();
    for (id, symbols) in [(0, [0, 4, 11]), (16, [0, 4, 0xf0])] {
        tables.extend([id, 0, 3]);
        tables.extend([0; 14]);
        tables.extend(symbols);
    }
    segment(&mut out, 0xc4, &tables);
    let count = if sampling.is_some() { 3 } else { 1 };
    let mut frame = vec![8];
    frame.extend(height.to_be_bytes());
    frame.extend(width.to_be_bytes());
    frame.extend([count, 1, sampling.unwrap_or(0x11), 0]);
    let mut selectors = vec![count, 1, 0];
    if count == 3 {
        frame.extend([2, 0x11, 0, 3, 0x11, 0]);
        selectors.extend([2, 0, 3, 0]);
    }
    segment(&mut out, 0xc0, &frame);
    segment(&mut out, 0xdd, &restart.to_be_bytes());
    selectors.extend([0, 63, 0]);
    segment(&mut out, 0xda, &selectors);
    out.extend(data);
    out.extend([0xff, 0xd9]);
    out
}

pub(super) fn replace(bytes: &mut [u8], tag: u8, offset: usize, replacement: u8) {
    let start = bytes.windows(2).position(|m| m == [255, tag]).unwrap();
    bytes[start + offset] = replacement;
}

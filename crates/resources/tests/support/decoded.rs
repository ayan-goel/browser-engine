pub const DECODED: usize = 16 << 20;

pub fn zeros(size: usize) -> Vec<u8> {
    // Python zlib level 6, raw DEFLATE of 1 MiB minus one zero byte,
    // Z_SYNC_FLUSH. The aligned prefix can repeat without external history.
    let mut block = vec![236, 193, 49, 1, 0, 0, 0, 194, 160, 245, 79, 109, 8, 95, 160];
    block.extend([0; 1016]);
    block.extend([46, 3, 0, 0, 255, 255]);
    let mut bytes = vec![120, 156];
    bytes.extend(block.repeat(16));
    // Vary the final stored block to straddle the real decoded ceiling.
    let tail = u16::try_from(size - (DECODED - 16)).unwrap();
    bytes.push(1);
    bytes.extend(tail.to_le_bytes());
    bytes.extend((!tail).to_le_bytes());
    bytes.resize(bytes.len() + usize::from(tail), 0);
    let adler = ((size as u32 % 65521) << 16) | 1;
    bytes.extend(adler.to_be_bytes());
    bytes
}

// The two one-dimensional passes use the same basis. Entries are
// round(2^14 * sqrt(2) * cos((2x + 1)u*pi/16)), with unit DC gain.
const BASIS: [[i64; 8]; 8] = [
    [16384, 22725, 21407, 19266, 16384, 12873, 8867, 4520],
    [16384, 19266, 8867, -4520, -16384, -22725, -21407, -12873],
    [16384, 12873, -8867, -22725, -16384, 4520, 21407, 19266],
    [16384, 4520, -21407, -12873, 16384, 19266, -8867, -22725],
    [16384, -4520, -21407, 12873, 16384, -19266, -8867, 22725],
    [16384, -12873, -8867, 22725, -16384, -4520, 21407, -19266],
    [16384, -19266, 8867, 4520, -16384, 22725, -21407, 12873],
    [16384, -22725, 21407, -19266, 16384, -12873, 8867, -4520],
];

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

pub(super) fn inverse(values: [i32; 64]) -> [u8; 64] {
    // Flat blocks need just the DC term. Testing the AC tail adds a
    // short scan but avoids both matrix passes on solid regions.
    if values[1..].iter().all(|&v| v == 0) {
        return [(((values[0] + 4) >> 3) + 128).clamp(0, 255) as u8; 64];
    }

    // Each sum is bounded by 64 * 1024 * 255 * 22725^2, within i64.
    // Keep both 14-bit scales until final rounding and division by 8.
    let mut rows = [[0; 8]; 8];
    for (index, value) in ZIGZAG.into_iter().zip(values) {
        if value != 0 {
            for (row, basis) in rows.iter_mut().zip(BASIS.iter()) {
                row[index / 8] += basis[index % 8] * i64::from(value);
            }
        }
    }
    let mut output = [0; 64];
    for (line, basis) in output.as_chunks_mut::<8>().0.iter_mut().zip(BASIS.iter()) {
        for (sample, row) in line.iter_mut().zip(rows.iter()) {
            let sum: i64 = row.iter().zip(basis).map(|(a, b)| a * b).sum();
            *sample = (((sum + (1 << 30)) >> 31) + 128).clamp(0, 255) as u8;
        }
    }
    output
}

pub(super) fn rgb(y: u8, cb: u8, cr: u8) -> [u8; 4] {
    // Full-range JFIF coefficients scaled by 2^16 with one rounding per channel.
    let cb = i32::from(cb) - 128;
    let cr = i32::from(cr) - 128;
    let channel = |v: i32| (i32::from(y) + ((v + 32768) >> 16)).clamp(0, 255) as u8;
    [
        channel(91881 * cr),
        channel(-22554 * cb - 46802 * cr),
        channel(116130 * cb),
        255,
    ]
}

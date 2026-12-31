use super::{Malformed, Result, bits::Bits};

pub(super) fn match_length(bits: &mut Bits, symbol: usize) -> Result<usize> {
    const BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    let extra = match symbol {
        265..=284 => 1 + (symbol - 265) / 4,
        _ => 0,
    };
    Ok(BASE[symbol - 257] + bits.read(extra)?)
}

pub(super) fn match_distance(bits: &mut Bits, symbol: usize) -> Result<usize> {
    match symbol {
        0..=3 => Ok(symbol + 1),
        4..=29 => {
            let extra = symbol / 2 - 1;
            let base = ((2 + symbol % 2) << extra) + 1;
            Ok(base + bits.read(extra)?)
        }
        _ => Err(Malformed),
    }
}
